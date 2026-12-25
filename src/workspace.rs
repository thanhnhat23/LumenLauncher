use crate::{child, engine::home, err, library::*, thumbnail};
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::Mutex,
    time::UNIX_EPOCH,
};
static GAME: Mutex<Option<(String, Child)>> = Mutex::new(None);
pub fn track(id: &str, child: Child) {
    *GAME.lock().unwrap() = Some((id.into(), child));
}
pub fn running(stop: Option<&str>) -> R<Value> {
    let mut lock = GAME.lock().map_err(err)?;
    if let Some((id, c)) = lock.as_mut() {
        if c.try_wait().map_err(err)?.is_none() {
            if stop == Some(id.as_str()) {
                c.kill().map_err(err)?;
                let _ = c.wait();
                *lock = None;
                return Ok(json!(crate::i18n::text("minecraft_stopped")));
            }
            return Ok(json!(id));
        }
        *lock = None
    }
    Ok(Value::Null)
}
fn database(i: &Instance) -> PathBuf {
    home().join("workspace").join(format!("{}.json", i.id))
}
pub fn load(i: &Instance) -> Value {
    serde_json::from_str(&read(&database(i))).unwrap_or(json!({}))
}
pub fn save(i: &Instance, key: &str, value: &Value) -> R<Value> {
    match key {
        "notes" | "group"
            if value
                .as_str()
                .is_some_and(|s| s.len() <= if key == "group" { 180 } else { 65536 }) => {}
        "alias"
            if value
                .as_str()
                .is_some_and(|v| v.chars().count() <= 60 && !v.chars().any(char::is_control)) =>
        {
            let path = crate::engine::settings(i);
            let mut cfg = crate::engine::prefs(i);
            if !cfg.is_object() {
                return Err(crate::i18n::text("invalid_configuration").into());
            }
            if value == "" {
                cfg.as_object_mut().unwrap().remove("name");
            } else {
                cfg["name"] = value.clone();
            }
            let tmp = path.with_extension("json.part");
            fs::write(&tmp, cfg.to_string()).map_err(err)?;
            fs::rename(tmp, path).map_err(err)?;
            return Ok(Value::Null);
        }
        "pin" if value.is_boolean() => {}
        "servers"
            if value.as_array().is_some_and(|a| {
                a.len() <= 200
                    && a.iter().all(|v| {
                        v["name"].as_str().is_some_and(|s| s.len() <= 120)
                            && v["ip"].as_str().is_some_and(|s| {
                                !s.is_empty()
                                    && s.len() <= 255
                                    && !s.starts_with('-')
                                    && !s.chars().any(char::is_whitespace)
                            })
                    })
            }) => {}
        _ => return Err(crate::i18n::text("invalid_data_or_limit_exceeded").into()),
    }
    let path = database(i);
    let mut doc = load(i);
    doc[key] = value.clone();
    fs::create_dir_all(path.parent().unwrap()).map_err(err)?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, doc.to_string()).map_err(err)?;
    fs::rename(tmp, path).map_err(err)?;
    Ok(Value::Null)
}
#[derive(serde::Deserialize, serde::Serialize)]
struct Server {
    name: String,
    ip: String,
}
#[derive(serde::Deserialize, serde::Serialize)]
struct Servers {
    servers: Vec<Server>,
}
pub fn servers(i: &Instance) -> R<Value> {
    let path = i.game.join("servers.dat");
    if !path.is_file() {
        return Ok(json!([]));
    }
    if path.metadata().map_err(err)?.len() > 16777216 {
        return Err(crate::i18n::text("servers_dat_too_large").into());
    }
    let data = fs::read(path).map_err(err)?;
    let v: Servers =
        fastnbt::from_bytes(&data).map_err(|_| crate::i18n::text("cannot_read_servers_dat"))?;
    Ok(json!(v.servers))
}
fn modified(p: &Path) -> u64 {
    p.metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
pub fn dashboard(i: &Instance) -> Value {
    let mut worlds: Vec<_> = entries(&i.game.join("saves"))
        .into_iter()
        .filter(|p| p.join("level.dat").is_file())
        .collect();
    worlds.sort_by_cached_key(|p| std::cmp::Reverse(modified(&p.join("level.dat"))));
    let count = |dir: &str| {
        entries(&i.game.join(dir))
            .iter()
            .filter(|f| {
                !name(f).starts_with('.')
                    && !name(f).ends_with(".disabled")
                    && !name(f).ends_with(".part")
                    && (f.is_dir() || name(f).ends_with(".zip") || name(f).ends_with(".png"))
            })
            .count()
    };
    let pack: Value = serde_json::from_str(&read(&i.game.parent().unwrap().join("mmc-pack.json")))
        .unwrap_or_default();
    json!({"count":worlds.len(),"packs":count("resourcepacks"),"shaders":count("shaderpacks"),"shots":count("screenshots"),"iris":crate::iris::status(&i.game),"components":pack["components"].as_array().into_iter().flatten().map(|x|json!({"id":x["uid"],"version":x["version"].as_str().or(x["cachedVersion"].as_str())})).collect::<Vec<_>>(),"worlds":worlds.iter().take(4).map(|p|json!({"name":name(p),"date":modified(&p.join("level.dat")),"icon":thumbnail(&p.join("icon.png"))})).collect::<Vec<_>>()})
}
fn valid_log(s: &str) -> bool {
    s.ends_with(".log") || s.ends_with(".log.gz") || s.ends_with(".txt")
}
pub fn logs(i: &Instance) -> Value {
    let mut out = vec![];
    for folder in ["logs", "crash-reports"] {
        let mut files = entries(&i.game.join(folder));
        files.sort_by_cached_key(|f| std::cmp::Reverse(modified(f)));
        for p in files
            .iter()
            .filter(|p| p.is_file() && valid_log(&name(p)))
            .take(120)
        {
            out.push(format!("{folder}/{}", name(p)))
        }
    }
    json!(out)
}
pub fn tail(i: &Instance, key: &str) -> R<Value> {
    let p = if key == "Lumen" {
        home().join("logs").join(format!("{}.log", i.id))
    } else {
        let (dir, f) = key
            .split_once('/')
            .ok_or(crate::i18n::text("invalid_log"))?;
        if !matches!(dir, "logs" | "crash-reports") || !valid_log(f) {
            return Err(crate::i18n::text("unsupported_log").into());
        }
        child(&i.game.join(dir), f)?
    };
    if !p.is_file() {
        return Ok(json!(""));
    }
    let mut f = fs::File::open(&p).map_err(err)?;
    let mut buf = vec![];
    if key.ends_with(".gz") {
        flate2::read::GzDecoder::new(f)
            .take(16777216)
            .read_to_end(&mut buf)
            .map_err(err)?;
    } else {
        f.seek(SeekFrom::Start(
            f.metadata().map_err(err)?.len().saturating_sub(262144),
        ))
        .map_err(err)?;
        f.take(262144).read_to_end(&mut buf).map_err(err)?;
    }
    let text = String::from_utf8_lossy(&buf[buf.len().saturating_sub(262144)..]);
    let safe: Vec<_> = text
        .lines()
        .filter(|s| {
            let row = s.to_ascii_lowercase();
            ![
                "accesstoken",
                "authorization",
                "password",
                "bearer ",
                "refresh_token",
                "session id",
                "x-api-key",
            ]
            .iter()
            .any(|key| row.contains(key))
        })
        .collect();
    Ok(json!(safe.join("\n")))
}
pub fn shortcut(i: &Instance) -> R<Value> {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("Windows shortcut", &["lnk"])
        .set_file_name(format!("Lumen - {}.lnk", i.id))
        .save_file()
    else {
        return Ok(Value::Null);
    };
    if path.exists() || path.extension().and_then(|s| s.to_str()) != Some("lnk") {
        return Err(crate::i18n::text("choose_a_new_lnk_name_to").into());
    }
    let script = r#"$ErrorActionPreference='Stop'; $w=New-Object -ComObject WScript.Shell; $l=$w.CreateShortcut($env:LUMEN_SHORTCUT); $l.TargetPath=$env:LUMEN_EXECUTABLE; $l.WorkingDirectory=Split-Path $env:LUMEN_EXECUTABLE; $l.Arguments='--play "'+$env:LUMEN_ID+'"'; $l.Save()"#;
    let ok = Command::new("C:/Windows/System32/WindowsPowerShell/v1.0/powershell.exe")
        .creation_flags(0x08000000)
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("LUMEN_EXECUTABLE", std::env::current_exe().map_err(err)?)
        .env("LUMEN_SHORTCUT", &path)
        .env("LUMEN_ID", &i.id)
        .status()
        .map_err(err)?;
    if !ok.success() || !path.exists() {
        return Err(crate::i18n::text("cannot_create_shortcut").into());
    }
    Ok(json!(crate::i18n::text(
        "shortcut_created_for_the_default_offline"
    )))
}
#[test]
fn workspace_reads() {
    let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    fs::create_dir_all(root.join("logs")).unwrap();
    let i = Instance {
        game: root.clone(),
        ..Default::default()
    };
    fs::write(root.join("logs/latest.log"), "ok\naccessToken test\nline2").unwrap();
    assert_eq!(tail(&i, "logs/latest.log").unwrap(), "ok\nline2");
    assert!(tail(&i, "logs/../latest.log").is_err());
    let sample = Servers {
        servers: vec![Server {
            name: "test".into(),
            ip: "localhost".into(),
        }],
    };
    fs::write(
        root.join("servers.dat"),
        fastnbt::to_bytes(&sample).unwrap(),
    )
    .unwrap();
    assert_eq!(servers(&i).unwrap()[0]["ip"], "localhost");
    fs::remove_dir_all(root).unwrap()
}
pub fn share(body: &str) -> R<Value> {
    if body.trim().is_empty() || body.len() > 524288 {
        return Err(crate::i18n::text("select_up_to_512_kib_of").into());
    }
    let response = crate::content::agent()
        .post("https://api.mclo.gs/1/log")
        .send_json(json!({"content":body,"source":"Lumen Launcher"}))
        .map_err(|_| crate::i18n::text("cannot_send_log"))?;
    let reply: Value = response.into_json().map_err(err)?;
    let id = reply["id"]
        .as_str()
        .filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric()))
        .ok_or(crate::i18n::text("invalid_mclo_gs_response"))?;
    Ok(json!(format!("https://mclo.gs/{id}")))
}
pub fn replace_version(
    i: &Instance,
    mc: &str,
    loader: &str,
    build: &str,
    restore: bool,
) -> R<Value> {
    idle()?;
    let root = i
        .game
        .parent()
        .ok_or(crate::i18n::text("instance_directory_missing"))?;
    let pack = root.join("mmc-pack.json");
    let backup = root.join("lumen-pack.previous.json");
    let original = fs::read(&pack).map_err(err)?;
    let mut doc: Value = serde_json::from_slice(&original).map_err(err)?;
    let new = if restore {
        let saved =
            fs::read(&backup).map_err(|_| crate::i18n::text("no_previous_version_backup"))?;
        let value: Value = serde_json::from_slice(&saved).map_err(err)?;
        if !value["components"].is_array() {
            return Err(crate::i18n::text("invalid_copy").into());
        }
        saved
    } else {
        let groups = crate::catalog::games(false)?;
        if !groups["groups"].as_object().is_some_and(|g| {
            g.values().any(|a| {
                a.as_array()
                    .is_some_and(|list| list.iter().any(|v| v == mc))
            })
        }) {
            return Err(crate::i18n::text("invalid_minecraft_version").into());
        }
        if doc["components"]
            .as_array()
            .ok_or(crate::i18n::text("cannot_read_components"))?
            .iter()
            .any(|c| {
                let id = c["uid"].as_str().unwrap_or("");
                !matches!(
                    id,
                    "net.minecraft" | "net.fabricmc.intermediary" | "org.lwjgl" | "org.lwjgl3"
                ) && !crate::catalog::LOADERS.iter().any(|x| x.1 == id)
            })
        {
            return Err(crate::i18n::text("custom_components_detected_create_a_new").into());
        }
        doc["components"] = json!(crate::catalog::parts(mc, loader, build)?);
        serde_json::to_vec_pretty(&doc).map_err(err)?
    };
    let stage = root.join(format!(".lumen-{}.tmp", uuid::Uuid::new_v4()));
    fs::write(&stage, &original).map_err(err)?;
    fs::rename(&stage, &backup).map_err(err)?;
    fs::write(&stage, new).map_err(err)?;
    fs::rename(stage, pack).map_err(err)?;
    Ok(json!(crate::i18n::text(
        "version_changed_check_java_and_mods"
    )))
}
