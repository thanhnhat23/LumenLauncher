use crate::{engine::home, library::*};
use serde_json::{Value, json};
#[derive(Clone)]
pub struct Profile {
    pub name: String,
    pub uuid: String,
}
fn parse(input: &str) -> Vec<Profile> {
    let mut out = vec![];
    let doc: Value = serde_json::from_str(input).unwrap_or_default();
    for row in doc["accounts"].as_array().into_iter().flatten() {
        if row["type"] != "Offline" {
            continue;
        }
        let p = &row["profile"];
        let n = p["name"].as_str().unwrap_or("");
        let id = p["id"].as_str().unwrap_or("").replace('-', "");
        if !n.is_empty()
            && n.len() <= 32
            && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && id.len() == 32
            && id.chars().all(|c| c.is_ascii_hexdigit())
        {
            let profile = Profile {
                name: n.into(),
                uuid: id,
            };
            if row["active"] == true {
                out.insert(0, profile)
            } else {
                out.push(profile)
            }
        }
    }
    out
}
pub fn load() -> Vec<Profile> {
    let mut out = parse(&read(&home().join("profiles.json")));
    if !out.is_empty() {
        return out;
    }
    for p in parse(&read(&root().join("accounts.json"))) {
        if !out.iter().any(|q| q.uuid == p.uuid) {
            out.push(p)
        }
    }
    out
}
pub fn save(p: &Profile) -> R<String> {
    let mut profiles = load();
    if !profiles.iter().any(|x| x.uuid == p.uuid) {
        profiles.push(p.clone());
    }
    profiles.sort_by_key(|q| q.uuid != p.uuid);
    let rows:Vec<_>=profiles.iter().map(|q|json!({"type":"Offline","active":q.uuid==p.uuid,"profile":{"name":q.name,"id":q.uuid}})).collect();
    std::fs::create_dir_all(home()).map_err(|e| e.to_string())?;
    std::fs::write(
        home().join("profiles.json"),
        json!({"accounts":rows}).to_string(),
    )
    .map_err(|e| e.to_string())?;
    Ok(crate::i18n::text("saved_offline_name_and_uuid_to").into())
}
#[test]
fn just_offline() {
    let d = parse(
        r#"{"accounts":[{"type":"MSA","profile":{"name":"Online","id":"1234567890abcdef1234567890abcdef"}},{"type":"Offline","profile":{"name":"Player","id":"1234567890abcdef1234567890abcdef"}}]}"#,
    );
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].name, "Player")
}
pub fn create(name: &str) -> R<String> {
    if !(3..=16).contains(&name.len())
        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(crate::i18n::text("use_3_16_letters_a_z").into());
    }
    if load().iter().any(|p| p.name.eq_ignore_ascii_case(name)) {
        return Err(crate::i18n::text("name_already_exists").into());
    }
    save(&Profile {
        name: name.into(),
        uuid: uuid::Uuid::new_v4().simple().to_string(),
    })
}
