use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{Read, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
pub type R<T> = Result<T, String>;
pub fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default()
}
pub fn key<'a>(s: &'a str, k: &str) -> &'a str {
    s.lines()
        .find_map(|l| l.split_once('=').filter(|(a, _)| *a == k).map(|(_, v)| v))
        .unwrap_or("")
}
fn choose_root(roaming: &Path) -> PathBuf {
    let own = roaming.join("LumenLauncher");
    let old = roaming.join("PrismLauncher");
    if own.exists() {
        return own;
    }
    let cfg = read(&old.join("prismlauncher.cfg"));
    let path = match key(&cfg, "InstanceDir") {
        "" => old.join("instances"),
        v => old.join(v),
    };
    if entries(&path)
        .iter()
        .any(|d| d.join("instance.cfg").is_file())
    {
        old
    } else {
        own
    }
}
pub fn root() -> PathBuf {
    static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        env::var_os("LUMEN_ROOT")
            .or_else(|| env::var_os("LUMEN_PRISM_ROOT"))
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                choose_root(&PathBuf::from(env::var_os("APPDATA").unwrap_or_default()))
            })
    })
    .clone()
}
#[test]
fn independent_data() {
    let tmp = env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let own = tmp.join("LumenLauncher");
    assert_eq!(choose_root(&tmp), own);
    let ext = tmp.join("PrismLauncher/instances/old");
    fs::create_dir_all(&ext).unwrap();
    fs::write(ext.join("instance.cfg"), "name=Demo").unwrap();
    assert_eq!(choose_root(&tmp), tmp.join("PrismLauncher"));
    fs::create_dir(&own).unwrap();
    assert_eq!(choose_root(&tmp), own);
    fs::remove_dir_all(tmp).unwrap();
}
pub fn open(p: &Path) -> R<String> {
    if !p.is_dir() {
        return Err(crate::i18n::text("folder_does_not_exist").into());
    }
    Command::new("explorer.exe")
        .arg(p)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(crate::i18n::text("folder_opened").into())
}
pub fn entries(p: &Path) -> Vec<PathBuf> {
    let mut v: Vec<_> = fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    v.sort();
    v
}
pub fn name(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
#[derive(Default, Clone)]
pub struct Instance {
    pub id: String,
    pub title: String,
    pub game: PathBuf,
    pub ver: String,
    pub loader: String,
    pub time: u64,
    pub last: u64,
    pub memory: String,
}
pub fn library_dir() -> PathBuf {
    let r = root();
    let cfg = read(&r.join("prismlauncher.cfg"));
    match key(&cfg, "InstanceDir") {
        "" => r.join("instances"),
        v => r.join(v),
    }
}
pub fn discover(r: &Path) -> Vec<Instance> {
    let global = read(&r.join("prismlauncher.cfg"));
    let base = match key(&global, "InstanceDir") {
        "" => r.join("instances"),
        v => r.join(v),
    };
    let mut v = vec![];
    for d in entries(&base) {
        let cfg = read(&d.join("instance.cfg"));
        if cfg.is_empty() {
            continue;
        }
        let game = if d.join("minecraft").is_dir() {
            d.join("minecraft")
        } else {
            d.join(".minecraft")
        };
        let mut i = Instance {
            id: name(&d),
            title: key(&cfg, "name").into(),
            game,
            ver: "?".into(),
            loader: "Vanilla".into(),
            time: key(&cfg, "totalTimePlayed").parse().unwrap_or(0),
            last: key(&cfg, "lastLaunchTime").parse().unwrap_or(0),
            memory: key(
                if key(&cfg, "OverrideMemory") == "true" {
                    &cfg
                } else {
                    &global
                },
                "MaxMemAlloc",
            )
            .into(),
        };
        if let Some(label) = crate::engine::prefs(&i)["name"].as_str() {
            i.title = label.into()
        }
        if i.title.is_empty() {
            i.title = i.id.clone()
        }
        if let Ok(pack) = serde_json::from_str::<Value>(&read(&d.join("mmc-pack.json"))) {
            for c in pack["components"].as_array().into_iter().flatten() {
                let ver = c["version"]
                    .as_str()
                    .or(c["cachedVersion"].as_str())
                    .unwrap_or("?");
                let label = match c["uid"].as_str().unwrap_or("") {
                    "net.minecraft" => {
                        i.ver = ver.into();
                        continue;
                    }
                    "net.fabricmc.fabric-loader" => "Fabric",
                    "net.minecraftforge" => "Forge",
                    "com.mumfrey.liteloader" => "LiteLoader",
                    "net.neoforged" => "NeoForge",
                    "org.quiltmc.quilt-loader" => "Quilt",
                    _ => continue,
                };
                i.loader = format!("{label} {ver}");
            }
        }
        v.push(i)
    }
    v.sort_by_key(|i| std::cmp::Reverse(i.last));
    v
}
#[derive(Clone)]
pub struct Mod {
    pub icon: Option<String>,
    pub file: PathBuf,
    pub title: String,
    pub id: String,
    pub ver: String,
    pub active: bool,
    pub warning: String,
    pub deps: Vec<String>,
}
fn metadata(reader: impl Read) -> Result<Value, serde_json::Error> {
    let mut buf = String::new();
    if reader.take(1024 * 1024).read_to_string(&mut buf).is_err() {
        return serde_json::from_str("");
    }
    let mut quoted = false;
    let mut escaped = false;
    let cleaned: String = buf
        .chars()
        .map(|c| {
            if escaped {
                escaped = false
            } else if quoted && c == '\\' {
                escaped = true
            } else if c == '"' {
                quoted = !quoted
            }
            if quoted && c.is_control() { ' ' } else { c }
        })
        .collect();
    serde_json::from_str(cleaned.trim_start_matches('\u{feff}'))
}
pub fn scan(game: &Path) -> Vec<Mod> {
    let mut mods = vec![];
    for file in entries(&game.join("mods")) {
        let n = name(&file);
        let active = n.ends_with(".jar");
        if !active && !n.ends_with(".jar.disabled") {
            continue;
        }
        let mut m = Mod {
            icon: None,
            file: file.clone(),
            title: n.clone(),
            id: String::new(),
            ver: String::new(),
            active,
            warning: String::new(),
            deps: vec![],
        };
        if let Some(mut z) = fs::File::open(&file)
            .ok()
            .and_then(|f| zip::ZipArchive::new(f).ok())
        {
            let mut icon = String::new();
            if let Ok(f) = z.by_name("fabric.mod.json") {
                let parsed = metadata(f);
                if let Ok(doc) = parsed {
                    icon = doc["icon"].as_str().unwrap_or("").to_string();
                    m.id = doc["id"].as_str().unwrap_or("").into();
                    m.title = doc["name"].as_str().unwrap_or(&n).into();
                    m.ver = doc["version"].as_str().unwrap_or("").into();
                    if let Some(d) = doc["depends"].as_object() {
                        m.deps = d.keys().cloned().collect()
                    }
                } else {
                    m.warning = parsed.unwrap_err().to_string()
                }
            }
            if m.id.is_empty() {
                for manifest in [
                    "quilt.mod.json",
                    "META-INF/neoforge.mods.toml",
                    "META-INF/mods.toml",
                    "mcmod.info",
                ] {
                    if let Some(meta) = mod_info(&mut z, manifest) {
                        m.id = meta.0;
                        m.title = meta.1;
                        m.ver = meta.2;
                        icon = meta.3;
                        break;
                    }
                }
            }
            if !icon.is_empty() {
                if let Ok(f) = z.by_name(&icon) {
                    let mut bytes = vec![];
                    if f.take(1024 * 1024).read_to_end(&mut bytes).is_ok() {
                        let mut reader = image::ImageReader::with_format(
                            std::io::Cursor::new(bytes),
                            image::ImageFormat::Png,
                        );
                        let mut lim = image::Limits::default();
                        lim.max_image_width = Some(1536);
                        lim.max_image_height = Some(1536);
                        lim.max_alloc = Some(16000000);
                        reader.limits(lim);
                        if let Ok(img) = reader.decode() {
                            let im = img.thumbnail(48, 48).to_rgba8();
                            m.icon = crate::png(&im);
                        }
                    }
                }
            }
        } else {
            m.warning = crate::i18n::text("cannot_read_jar").into()
        }
        mods.push(m)
    }
    let mut ids = std::collections::HashMap::new();
    for m in &mods {
        if m.active && !m.id.is_empty() {
            *ids.entry(m.id.clone()).or_insert(0) += 1
        }
    }
    for m in &mut mods {
        if m.active && ids.get(&m.id).copied().unwrap_or(0) > 1 {
            m.warning = crate::i18n::text("duplicate_id").into()
        }
    }
    mods.sort_by_key(|m| (m.warning.is_empty(), m.title.to_lowercase()));
    mods
}
pub fn idle() -> R<()> {
    let out = Command::new("tasklist.exe")
        .args(["/FO", "CSV", "/NH"])
        .creation_flags(0x08000000)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(crate::i18n::text("cannot_check_java_status").into());
    }
    if String::from_utf8_lossy(&out.stdout)
        .to_ascii_lowercase()
        .lines()
        .any(|l| l.starts_with("\"javaw.exe\"") || l.starts_with("\"java.exe\""))
    {
        return Err(crate::i18n::text("close_minecraft_and_java_before_editing").into());
    }
    Ok(())
}
pub fn toggle(m: &Mod) -> R<String> {
    idle()?;
    if !m.active && !m.id.is_empty() {
        if let Some(game) = m.file.parent().and_then(Path::parent) {
            if scan(game)
                .iter()
                .any(|other| other.active && other.id == m.id)
            {
                return Err(crate::i18n::render(
                    "mod_already_enabled_disable_it_first",
                    &[&(m.id)],
                ));
            }
        }
    }
    let n = name(&m.file);
    let dest = m.file.with_file_name(if m.active {
        format!("{n}.disabled")
    } else {
        n.trim_end_matches(".disabled").to_string()
    });
    if dest.exists() {
        return Err(crate::i18n::text("destination_exists_nothing_overwritten").into());
    }
    fs::rename(&m.file, dest).map_err(|e| e.to_string())?;
    Ok(crate::i18n::render(
        "switched",
        &[
            &(if m.active {
                crate::i18n::text("off")
            } else {
                crate::i18n::text("on")
            }),
            &(m.title),
        ],
    ))
}
pub const KEYS: [&str; 5] = [
    "renderDistance",
    "simulationDistance",
    "entityDistanceScaling",
    "entityShadows",
    "particles",
];
pub const PROFILES: [[&str; 5]; 2] = [
    ["12", "8", "0.85", "true", "1"],
    ["8", "5", "0.65", "false", "2"],
];
pub fn values(s: &str) -> Vec<String> {
    KEYS.iter()
        .map(|k| {
            s.lines()
                .find_map(|l| {
                    l.split_once(':')
                        .filter(|(a, _)| a == k)
                        .map(|(_, v)| v.to_string())
                })
                .unwrap_or_default()
        })
        .collect()
}
pub fn replace(s: &str, vals: &[String]) -> R<String> {
    if vals.len() != KEYS.len()
        || vals
            .iter()
            .any(|x| x.is_empty() || x.contains(['\r', '\n']))
    {
        return Err(crate::i18n::text("missing_compatible_settings").into());
    }
    let mut seen = [0; 5];
    let mut out = String::new();
    for l in s.split_inclusive('\n') {
        if let Some(i) = l
            .split_once(':')
            .and_then(|(a, _)| KEYS.iter().position(|k| *k == a))
        {
            seen[i] += 1;
            out += KEYS[i];
            out += ":";
            out += &vals[i];
            out += &l[l.trim_end_matches(['\r', '\n']).len()..];
        } else {
            out += l
        }
    }
    if seen != [1; 5] {
        return Err(crate::i18n::text("missing_or_duplicate_options_txt_keys").into());
    }
    Ok(out)
}
pub fn optimize(game: &Path, profile: usize) -> R<String> {
    idle()?;
    let file = game.join("options.txt");
    let dir = game.join("lumen-backups");
    let original = read(&file);
    let backup = entries(&dir)
        .into_iter()
        .rev()
        .find(|p| name(p).starts_with("options-") && name(p).ends_with(".txt"));
    let vals = if profile == 2 {
        values(&read(&backup.ok_or(crate::i18n::text("no_backup_yet"))?))
    } else {
        PROFILES[profile].iter().map(|x| x.to_string()).collect()
    };
    let next = replace(&original, &vals)?;
    if next == original {
        return Ok(crate::i18n::text("already_using_these_values").into());
    }
    let save = || -> std::io::Result<()> {
        fs::create_dir_all(&dir)?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let mut f = fs::File::create_new(dir.join(format!("options-{stamp}.txt")))?;
        f.write_all(original.as_bytes())?;
        f.sync_all()?;
        let tmp = dir.join(format!("apply-{stamp}.tmp"));
        let mut t = fs::File::create_new(&tmp)?;
        t.write_all(next.as_bytes())?;
        t.sync_all()?;
        drop(t);
        if fs::read_to_string(&file)? != original {
            return Err(std::io::Error::other(crate::i18n::text("settings_changed")));
        }
        fs::rename(tmp, file)
    };
    save().map_err(|e| e.to_string())?;
    Ok(crate::i18n::text("updated_five_settings_and_saved_a").into())
}
pub fn digest(path: &Path) -> R<String> {
    let mut f = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    std::io::copy(&mut f, &mut h).map_err(|e| e.to_string())?;
    Ok(format!("{:x}", h.finalize()))
}
pub fn alerts(game: &Path) -> Vec<String> {
    use std::io::{Seek, SeekFrom};
    let Ok(mut f) = fs::File::open(game.join("logs/latest.log")) else {
        return vec![];
    };
    let _ = f.seek(SeekFrom::Start(
        f.metadata()
            .map(|x| x.len().saturating_sub(1024 * 1024))
            .unwrap_or(0),
    ));
    let mut bytes = vec![];
    let _ = f.take(1024 * 1024).read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes)
        .lines()
        .rev()
        .filter(|l| {
            l.contains("/ERROR]")
                || l.contains("Caused by:")
                || l.contains("InvalidInjectionException")
        })
        .filter(|l| {
            ![
                "token",
                "session",
                "authorization",
                "http",
                "uuid",
                "account",
            ]
            .iter()
            .any(|x| l.to_lowercase().contains(x))
        })
        .take(20)
        .map(|s| s.chars().take(260).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn options_roundtrip() {
        let data = "abc:1\r\nrenderDistance:16\r\nsimulationDistance:12\r\nentityDistanceScaling:1.0\r\nentityShadows:true\r\nparticles:0\r\nunrelated:C:\\abc";
        let tuned = replace(data, &PROFILES[1].map(String::from)).unwrap();
        assert!(tuned.contains("renderDistance:8\r\n"));
        assert_eq!(replace(&tuned, &values(data)).unwrap(), data);
        assert!(replace(&format!("{data}\nparticles:1"), &values(data)).is_err());
        assert!(replace("particles:0", &values(data)).is_err());
    }
    #[test]
    fn multiline() {
        assert_eq!(
            metadata(&b"{\"desc\":\"line1\nline2\",\"id\":\"x\"}"[..]).unwrap()["id"],
            "x"
        );
    }
    #[test]
    fn prism_paths() {
        let d = env::temp_dir().join(format!("lumen-test-{}", std::process::id()));
        let inst = d.join("instances/Test space");
        fs::create_dir_all(inst.join(".minecraft")).unwrap();
        fs::write(
            inst.join("instance.cfg"),
            "name=Demo\nOverrideMemory=true\nMaxMemAlloc=8192",
        )
        .unwrap();
        fs::write(
            inst.join("mmc-pack.json"),
            r#"{"components":[{"uid":"net.minecraft","version":"26.2"}]}"#,
        )
        .unwrap();
        let list = discover(&d);
        assert_eq!(list[0].id, "Test space");
        assert_eq!(list[0].memory, "8192");
        assert_eq!(list[0].ver, "26.2");
        assert!(list[0].game.ends_with(".minecraft"));
        fs::remove_file(inst.join("instance.cfg")).unwrap();
        fs::remove_file(inst.join("mmc-pack.json")).unwrap();
        for p in [inst.join(".minecraft"), inst, d.join("instances"), d] {
            fs::remove_dir(p).unwrap()
        }
    }
}

pub fn install_meter(i: &Instance) -> R<String> {
    if i.ver != "26.2" || !i.loader.starts_with("Fabric ") {
        return Err(crate::i18n::text("requires_minecraft_26_2_fabric").into());
    }
    idle()?;
    let src = env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("LumenFrames-26.2.jar");
    let dir = i.game.join("mods");
    if !dir.is_dir()
        || entries(&dir)
            .iter()
            .any(|p| name(p).to_lowercase().starts_with("lumenframes"))
        || scan(&i.game).iter().any(|m| m.id == "lumen_frames")
    {
        return Err(crate::i18n::text("check_mods_folder_and_existing_lumenframes").into());
    }
    let mut input = fs::File::open(src).map_err(|e| e.to_string())?;
    let dest = dir.join("LumenFrames-26.2.jar");
    let tmp = dir.join("LumenFrames-26.2.installing");
    let mut t = fs::File::create_new(&tmp).map_err(|e| e.to_string())?;
    std::io::copy(&mut input, &mut t).map_err(|e| e.to_string())?;
    t.sync_all().map_err(|e| e.to_string())?;
    drop(t);
    fs::rename(tmp, dest).map_err(|e| e.to_string())?;
    Ok(crate::i18n::text("lumenframes_installed_disable_in_manage_mods").into())
}
fn mod_info(
    z: &mut zip::ZipArchive<fs::File>,
    file: &str,
) -> Option<(String, String, String, String)> {
    let mut data = String::new();
    z.by_name(file)
        .ok()?
        .take(1048576)
        .read_to_string(&mut data)
        .ok()?;
    let mut doc: Value = if file.ends_with(".toml") {
        let t: toml::Value = toml::from_str(&data).ok()?;
        serde_json::to_value(t).ok()?
    } else {
        metadata(data.as_bytes()).ok()?
    };
    if file == "quilt.mod.json" {
        doc = doc["quilt_loader"].take();
        doc["name"] = doc["metadata"]["name"].clone();
        doc["icon"] = doc["metadata"]["icon"].clone()
    }
    if file == "mcmod.info" {
        doc = if doc.is_array() {
            doc[0].take()
        } else {
            doc["modList"][0].take()
        }
    }
    if file.ends_with(".toml") {
        doc = doc["mods"][0].take()
    }
    let get = |keys: &[&str]| keys.iter().find_map(|k| doc[*k].as_str());
    let id = get(&["id", "modId", "modid"]).filter(|x| !x.is_empty())?;
    Some((
        id.into(),
        get(&["displayName", "name"]).unwrap_or(id).into(),
        get(&["version"])
            .filter(|x| !x.starts_with("$"))
            .unwrap_or("")
            .into(),
        get(&["logoFile", "icon"]).unwrap_or("").into(),
    ))
}
pub fn compatible_mod(file: &Path, loader: &str) -> R<String> {
    let mut z =
        zip::ZipArchive::new(fs::File::open(file).map_err(crate::err)?).map_err(crate::err)?;
    let files: &[&str] = match loader.split_whitespace().next() {
        Some("Fabric") => &["fabric.mod.json"],
        Some("Quilt") => &["quilt.mod.json", "fabric.mod.json"],
        Some("NeoForge") => &["META-INF/neoforge.mods.toml", "META-INF/mods.toml"],
        Some("Forge") => &["META-INF/mods.toml", "mcmod.info"],
        _ => return Err(crate::i18n::text("a_compatible_mod_loader_is_required").into()),
    };
    files
        .iter()
        .find_map(|f| mod_info(&mut z, f).map(|m| m.0))
        .ok_or_else(|| crate::i18n::render("no_matching_mod_metadata_for_loader", &[&(loader)]))
}
#[test]
fn loader_metadata() {
    for (loader, path, body) in [
        (
            "NeoForge",
            "META-INF/neoforge.mods.toml",
            "[[mods]]\nmodId='sample'",
        ),
        ("Forge", "META-INF/mods.toml", "[[mods]]\nmodId='sample'"),
        (
            "Quilt",
            "quilt.mod.json",
            r#"{"quilt_loader":{"id":"sample"}}"#,
        ),
    ] {
        let file = env::temp_dir().join(format!("{}.jar", uuid::Uuid::new_v4()));
        let mut z = zip::ZipWriter::new(fs::File::create_new(&file).unwrap());
        z.start_file(path, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(body.as_bytes()).unwrap();
        drop(z.finish().unwrap());
        assert_eq!(compatible_mod(&file, loader).unwrap(), "sample");
        assert!(compatible_mod(&file, "Fabric").is_err());
        fs::remove_file(file).unwrap()
    }
}
