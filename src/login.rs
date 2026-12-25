use crate::{library::R, offline::Profile};
use serde_json::{Value, json};
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

struct Device {
    id: String,
    code: String,
    until: Instant,
    next: Instant,
    delay: u64,
}
struct Session {
    profile: Profile,
    token: String,
    until: Instant,
}
static DEVICE: Mutex<Option<Device>> = Mutex::new(None);
static MS: Mutex<Option<Session>> = Mutex::new(None);
fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(25))
        .build()
}
fn response(r: Result<ureq::Response, ureq::Error>, stage: &str) -> R<Value> {
    r.map_err(|e| match e {
        ureq::Error::Status(n, _) => {
            crate::i18n::render("stage_http_n_check_app_permissions", &[&(stage), &(n)])
        }
        _ => crate::i18n::render("stage_connection_failed", &[&(stage)]),
    })?
    .into_json()
    .map_err(|_| crate::i18n::render("stage_invalid_response", &[&(stage)]))
}
fn field<'a>(v: &'a Value, key: &str) -> R<&'a str> {
    v[key]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| crate::i18n::render("missing_field_key", &[&(key)]))
}
pub fn begin(client: &str) -> R<Value> {
    if client.len() != 36
        || !client.bytes().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    {
        return Err(crate::i18n::text("enter_a_valid_microsoft_application_id").into());
    }
    let v = response(
        agent()
            .post("https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode")
            .send_form(&[("client_id", client), ("scope", "XboxLive.signin")]),
        "Microsoft",
    )?;
    let delay = v["interval"].as_u64().unwrap_or(5).clamp(5, 60);
    *DEVICE.lock().unwrap() = Some(Device {
        id: client.into(),
        code: field(&v, "device_code")?.into(),
        until: Instant::now()
            + Duration::from_secs(v["expires_in"].as_u64().unwrap_or(900).min(1800)),
        next: Instant::now() + Duration::from_secs(delay),
        delay,
    });
    Ok(json!({"code":field(&v,"user_code")?}))
}
pub fn poll() -> R<Value> {
    let mut lock = DEVICE
        .try_lock()
        .map_err(|_| crate::i18n::text("signing_in"))?;
    let d = lock
        .as_mut()
        .ok_or(crate::i18n::text("request_a_new_code"))?;
    if Instant::now() >= d.until {
        return Err(crate::i18n::text("code_expired").into());
    }
    if Instant::now() < d.next {
        return Ok(Value::Null);
    }
    let a = agent();
    let token = match a
        .post("https://login.microsoftonline.com/consumers/oauth2/v2.0/token")
        .send_form(&[
            ("client_id", &d.id),
            ("device_code", &d.code),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ]) {
        Err(ureq::Error::Status(400, r)) => {
            let v: Value = r.into_json().unwrap_or_default();
            match v["error"].as_str() {
                Some("authorization_pending") => {}
                Some("slow_down") => d.delay += 5,
                _ => return Err(crate::i18n::text("sign_in_denied_or_code_expired").into()),
            }
            d.next = Instant::now() + Duration::from_secs(d.delay);
            return Ok(Value::Null);
        }
        r => response(r, "Microsoft")?,
    };
    *lock = None;
    let xbox=response(a.post("https://user.auth.xboxlive.com/user/authenticate").send_json(json!({"Properties":{"AuthMethod":"RPS","SiteName":"user.auth.xboxlive.com","RpsTicket":format!("d={}",field(&token,"access_token")?)},"RelyingParty":"http://auth.xboxlive.com","TokenType":"JWT"})),"Xbox")?;
    let x=response(a.post("https://xsts.auth.xboxlive.com/xsts/authorize").send_json(json!({"Properties":{"SandboxId":"RETAIL","UserTokens":[field(&xbox,"Token")?]},"RelyingParty":"rp://api.minecraftservices.com/","TokenType":"JWT"})),"XSTS")?;
    let mc=response(a.post("https://api.minecraftservices.com/authentication/login_with_xbox").send_json(json!({"identityToken":format!("XBL3.0 x={};{}",field(&x["DisplayClaims"]["xui"][0],"uhs")?,field(&x,"Token")?)})),"Minecraft Services")?;
    let access = field(&mc, "access_token")?;
    let get = |path: &str| {
        response(
            a.get(&format!("https://api.minecraftservices.com/{path}"))
                .set("Authorization", &format!("Bearer {access}"))
                .call(),
            "Minecraft Java",
        )
    };
    let ent = get("entitlements/mcstore")?;
    if !ent["items"].as_array().is_some_and(|items| {
        items.iter().any(|v| {
            matches!(
                v["name"].as_str(),
                Some("game_minecraft" | "product_minecraft")
            )
        })
    }) {
        return Err(crate::i18n::text("cannot_verify_minecraft_java_ownership").into());
    }
    let p = get("minecraft/profile")?;
    let name = field(&p, "name")?.to_owned();
    *MS.lock().unwrap() = Some(Session {
        profile: Profile {
            name: name.clone(),
            uuid: field(&p, "id")?.into(),
        },
        token: access.into(),
        until: Instant::now()
            + Duration::from_secs(
                mc["expires_in"]
                    .as_u64()
                    .unwrap_or(3600)
                    .min(86400)
                    .saturating_sub(60),
            ),
    });
    Ok(json!(name))
}
pub fn logout() {
    *DEVICE.lock().unwrap() = None;
    *MS.lock().unwrap() = None
}
pub fn current() -> R<(Profile, String)> {
    let mut m = MS.lock().unwrap();
    if let Some(v) = m.as_ref().filter(|v| v.until > Instant::now()) {
        return Ok((v.profile.clone(), v.token.clone()));
    }
    *m = None;
    Err(crate::i18n::text("sign_in_to_microsoft_again").into())
}
