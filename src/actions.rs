use crate::library::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha512};
use std::{
    fs,
    io::Write,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
fn stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
pub fn vault() -> PathBuf {
    root().join("Lumen").join("exports")
}
fn safe(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 180
        && !s.starts_with(['.', '-'])
        && !s.ends_with(['.', ' '])
        && !s.contains(['\\', '/', ':', '<', '>', '|', '"', '?', '*', '='])
        && !s.chars().any(char::is_control)
}
fn io<T>(x: std::io::Result<T>) -> R<T> {
    x.map_err(|e| e.to_string())
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
type Archive = zip::ZipWriter<fs::File>;
fn archive() -> R<(Archive, PathBuf)> {
    io(fs::create_dir_all(vault()))?;
    let dest = vault().join(format!("Lumen-{}.zip", stamp()));
    Ok((Archive::new(io(fs::File::create_new(&dest))?), dest))
}
fn start(z: &mut Archive, n: &str) -> R<()> {
    z.start_file(
        n,
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
    )
    .map_err(err)
}
fn pack(z: &mut Archive, src: &Path, prefix: &str) -> R<()> {
    use std::os::windows::fs::MetadataExt;
    let meta = io(fs::symlink_metadata(src))?;
    if meta.file_attributes() & 0x400 != 0 {
        return Err(crate::i18n::text("folder_link_detected_backup_stopped").into());
    }
    if meta.is_dir() {
        for f in io(fs::read_dir(src))? {
            let path = io(f)?.path();
            pack(z, &path, &format!("{prefix}/{}", name(&path)))?
        }
    } else {
        start(z, prefix)?;
        io(std::io::copy(&mut io(fs::File::open(src))?, z))?;
    }
    Ok(())
}
pub fn create(title: &str, ver: &str, label: &str, build: &str) -> R<String> {
    if !safe(title) || !safe(ver) || (!build.is_empty() && !safe(build)) {
        return Err(crate::i18n::text("check_name_and_version").into());
    }
    let parts = crate::catalog::parts(ver, label, build)?;
    let (mut z, d) = archive()?;
    start(&mut z, "instance.cfg")?;
    io(write!(
        z,
        "[General]\nInstanceType=OneSix\nname={title}\niconKey=default\n"
    ))?;
    start(&mut z, "mmc-pack.json")?;
    io(z.write_all(
        json!({"formatVersion":1,"components":parts})
            .to_string()
            .as_bytes(),
    ))?;
    z.finish().map_err(err)?;
    import(&d.to_string_lossy())
}
pub fn export(i: &Instance, duplicate: bool, template: bool) -> R<String> {
    idle()?;
    let base = i.game.parent().ok_or(crate::i18n::text("missing_folder"))?;
    let (mut z, d) = archive()?;
    for n in [
        "instance.cfg",
        "mmc-pack.json",
        "patches",
        "libraries",
        "jarmods",
    ] {
        let path = base.join(n);
        if path.exists() {
            pack(&mut z, &path, n)?
        }
    }
    for n in [
        "mods",
        "config",
        "options.txt",
        "resourcepacks",
        "shaderpacks",
        "saves",
        "screenshots",
        "kubejs",
        "defaultconfigs",
        "scripts",
    ] {
        if template && matches!(n, "saves" | "screenshots") {
            continue;
        }
        let p = i.game.join(n);
        if p.exists() {
            pack(&mut z, &p, &format!("minecraft/{n}"))?
        }
    }
    z.finish().map_err(err)?;
    if duplicate {
        let result = import(&d.to_string_lossy());
        if template && d.parent() == Some(vault().as_path()) {
            let _ = fs::remove_file(d);
        }
        result.map(|id| crate::i18n::render("added", &[&(id)]))
    } else {
        Ok(crate::i18n::render("exported", &[&(d.display())]))
    }
}
pub fn backup_world(path: &Path) -> R<String> {
    idle()?;
    let (mut z, d) = archive()?;
    pack(&mut z, path, &name(path))?;
    z.finish().map_err(err)?;
    Ok(crate::i18n::render("backed_up", &[&(d.display())]))
}
pub fn view(p: &Path) -> R<String> {
    if !p.is_file() {
        return Err(crate::i18n::text("file_not_found").into());
    }
    Command::new("explorer.exe")
        .arg("/select,")
        .arg(p)
        .spawn()
        .map_err(err)?;
    Ok(crate::i18n::text("file_selected").into())
}
fn curl() -> Command {
    let mut cmd = Command::new("C:/Windows/System32/curl.exe");
    cmd.creation_flags(0x08000000).args([
        "-q",
        "-g",
        "-fsS",
        "--proto",
        "=https",
        "--max-time",
        "45",
        "-A",
        "LumenLauncher/0.5 (Windows; local personal client)",
    ]);
    cmd
}
pub(crate) fn api(route: &str, params: &[(&str, String)]) -> R<Value> {
    let mut cmd = curl();
    cmd.args(["--max-filesize", "16777216", "--get"]);
    for (k, v) in params {
        cmd.arg("--data-urlencode").arg(format!("{k}={v}"));
    }
    let res = io(cmd
        .arg(format!("https://api.modrinth.com/v2/{route}"))
        .output())?;
    if !res.status.success() {
        return Err(format!(
            "Modrinth • {}",
            String::from_utf8_lossy(&res.stderr)
        ));
    }
    serde_json::from_slice(&res.stdout).map_err(err)
}
pub const TYPES: [&str; 4] = ["mod", "modpack", "resourcepack", "shader"];
pub fn search(i: &Instance, kind: usize, query: &str) -> R<Vec<Value>> {
    let mut facets = json!([
        [format!("project_type:{}", TYPES[kind])],
        [format!("versions:{}", i.ver)]
    ]);
    if kind <= 1 && i.loader != "Vanilla" {
        facets
            .as_array_mut()
            .unwrap()
            .push(json!([format!("categories:{}", loader(i))]))
    }
    let a = api(
        "search",
        &[
            ("query", query.trim().into()),
            (
                "index",
                if query.trim().is_empty() {
                    "downloads"
                } else {
                    "relevance"
                }
                .into(),
            ),
            ("facets", facets.to_string()),
            ("limit", "25".into()),
        ],
    )?;
    a["hits"]
        .as_array()
        .cloned()
        .ok_or(crate::i18n::text("cannot_read_result").into())
}
fn loader(i: &Instance) -> String {
    i.loader
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_lowercase()
}
pub fn releases(i: &Instance, kind: usize, id: &str) -> R<Vec<Value>> {
    if !id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(crate::i18n::text("invalid_project_id").into());
    }
    let mut params = vec![("game_versions", json!([i.ver]).to_string())];
    if kind <= 1 && i.loader != "Vanilla" {
        params.push(("loaders", json!([loader(i)]).to_string()))
    }
    let a = api(&format!("project/{id}/version"), &params)?;
    let mut out = vec![];
    for v in a
        .as_array()
        .into_iter()
        .flatten()
        .filter(|v| v["project_id"] == id)
        .take(12)
    {
        if let Some(files) = v["files"].as_array() {
            if let Some(f) = files
                .iter()
                .find(|f| f["primary"] == true)
                .or(files.first())
            {
                let mut row = f.clone();
                row["version"] = v["version_number"].clone();
                row["type"] = v["version_type"].clone();
                row["deps"] = json!(
                    v["dependencies"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|d| d["dependency_type"] == "required")
                        .filter_map(|d| d["project_id"].as_str())
                        .collect::<Vec<_>>()
                );
                out.push(row)
            }
        }
    }
    Ok(out)
}
pub fn install(i: &Instance, kind: usize, f: &Value) -> R<String> {
    let n = f["filename"].as_str().unwrap_or("");
    let url = f["url"].as_str().unwrap_or("");
    let ext = [".jar", ".mrpack", ".zip", ".zip"][kind];
    if !safe(n)
        || !n.ends_with(ext)
        || !(url.starts_with("https://cdn.modrinth.com/data/") || crate::content::cf_url(url))
    {
        return Err(crate::i18n::text("invalid_filename_or_cdn").into());
    }
    if kind != 1 {
        idle()?;
    }
    let dest = if kind == 1 {
        vault()
    } else {
        i.game
            .join(["mods", "", "resourcepacks", "shaderpacks"][kind])
    };
    io(fs::create_dir_all(&dest))?;
    let path = dest.join(n);
    if path.exists() {
        return Err(crate::i18n::text("file_already_exists").into());
    }
    let tmp = dest.join(format!(".lumen-{}.part", stamp()));
    let file = io(fs::File::create_new(&tmp))?;
    let result = (|| {
        let run = io(io(curl()
            .args(["--max-filesize", "536870912", url])
            .stdout(file)
            .stderr(std::process::Stdio::piped())
            .spawn())?
        .wait_with_output());
        if !run?.status.success() {
            return Err(crate::i18n::text("download_failed").into());
        }
        if crate::content::cf_url(url) {
            let mut hash = sha1::Sha1::new();
            io(std::io::copy(&mut io(fs::File::open(&tmp))?, &mut hash))?;
            if f["hashes"]["sha1"] != format!("{:x}", hash.finalize()) {
                return Err(crate::i18n::text("curseforge_sha_1_mismatch").into());
            }
        } else {
            let mut hash = Sha512::new();
            io(std::io::copy(&mut io(fs::File::open(&tmp))?, &mut hash))?;
            if f["hashes"]["sha512"] != format!("{:x}", hash.finalize()) {
                return Err(crate::i18n::text("sha_512_mismatch").into());
            }
        }
        if kind == 0 {
            let incoming = compatible_mod(&tmp, &i.loader)?;
            if !incoming.is_empty() && scan(&i.game).iter().any(|m| m.active && m.id == incoming) {
                return Err(crate::i18n::render(
                    "incoming_already_exists_disable_the_old",
                    &[&(incoming)],
                ));
            }
        }
        io(fs::hard_link(&tmp, &path))?;
        if kind == 1 {
            import(&path.to_string_lossy()).map(|id| crate::i18n::render("added", &[&(id)]))
        } else {
            Ok(crate::i18n::render("installed_n_hash_verified", &[&(n)]))
        }
    })();
    let _ = fs::remove_file(tmp);
    result
}
#[test]
fn names() {
    assert!(!safe("../a.jar"));
    assert!(!safe("a:b"));
    assert!(safe("Test 26.2"))
}

pub(crate) fn sha512(p: &Path) -> R<String> {
    let mut h = Sha512::new();
    io(std::io::copy(&mut io(fs::File::open(p))?, &mut h))?;
    Ok(format!("{:x}", h.finalize()))
}
pub fn updates(i: &Instance, mods: &[Mod]) -> R<Vec<Value>> {
    let mut hashes = std::collections::BTreeMap::new();
    for m in mods.iter().filter(|m| m.active) {
        hashes.insert(sha512(&m.file)?, m);
    }
    let mut list = vec![];
    for chunk in hashes.keys().collect::<Vec<_>>().chunks(120) {
        let req = json!({"hashes":chunk,"algorithm":"sha512","loaders":[loader(i)],"game_versions":[i.ver],"version_types":["release"]});
        let mut sub = io(curl()
            .args([
                "--max-filesize",
                "16777216",
                "-H",
                "Content-Type: application/json",
                "--data-binary",
                "@-",
                "https://api.modrinth.com/v2/version_files/update",
            ])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn())?;
        io(sub
            .stdin
            .take()
            .ok_or("stdin")?
            .write_all(req.to_string().as_bytes()))?;
        let res = io(sub.wait_with_output())?;
        if !res.status.success() {
            return Err(crate::i18n::text("modrinth_did_not_respond_try_later").into());
        }
        let data: Value = serde_json::from_slice(&res.stdout).map_err(err)?;
        for (k, v) in data
            .as_object()
            .ok_or(crate::i18n::text("invalid_version_data"))?
        {
            let Some(m) = hashes.get(k) else { continue };
            let Some(files) = v["files"].as_array() else {
                continue;
            };
            if files.iter().any(|f| f["hashes"]["sha512"] == k.as_str()) {
                continue;
            }
            if let Some(f) = files
                .iter()
                .find(|x| x["primary"] == true)
                .or(files.first())
            {
                let mut row = f.clone();
                row["old"] = json!(name(&m.file));
                row["old_hash"] = json!(k);
                row["title"] = json!(m.title);
                row["version"] = v["version_number"].clone();
                row["deps"] = json!(
                    v["dependencies"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|d| d["dependency_type"] == "required")
                        .filter_map(|d| d["project_id"].as_str())
                        .collect::<Vec<_>>()
                );
                list.push(row)
            }
        }
    }
    Ok(list)
}
pub fn upgrade(i: &Instance, f: &Value) -> R<String> {
    idle()?;
    let n = f["old"]
        .as_str()
        .ok_or(crate::i18n::text("original_mod_missing"))?;
    if !safe(n) || !n.ends_with(".jar") {
        return Err(crate::i18n::text("invalid_name").into());
    }
    let old = i.game.join("mods").join(n);
    let disabled = old.with_file_name(format!("{n}.disabled"));
    if sha512(&old)? != f["old_hash"] || disabled.exists() {
        return Err(crate::i18n::text("file_changed_or_backup_exists").into());
    }
    io(fs::rename(&old, &disabled))?;
    let r = install(i, 0, f);
    if r.is_err() {
        io(fs::rename(disabled, old))?
    }
    r
}
#[test]
#[ignore]
fn live_catalog() {
    let i = Instance {
        ver: "26.2".into(),
        loader: "Fabric 0.20.1".into(),
        ..Default::default()
    };
    let hits = search(&i, 0, "Sodium").unwrap();
    assert!(hits.iter().any(|x| x["project_id"] == "AANobbMI"));
    let v = releases(&i, 0, "AANobbMI").unwrap();
    assert!(
        v[0]["url"]
            .as_str()
            .unwrap()
            .starts_with("https://cdn.modrinth.com/")
    );
}
#[test]
fn zip_roundtrip() {
    let dir = std::env::temp_dir().join(format!("lumen-zip-{}", stamp()));
    fs::create_dir(&dir).unwrap();
    let p = dir.join("example.txt");
    fs::write(&p, "example").unwrap();
    let z = dir.join("example.zip");
    let mut out = Archive::new(fs::File::create_new(&z).unwrap());
    pack(&mut out, &p, "example.txt").unwrap();
    out.finish().unwrap();
    {
        let mut a = zip::ZipArchive::new(fs::File::open(&z).unwrap()).unwrap();
        assert_eq!(a.by_name("example.txt").unwrap().size(), 7);
    }
    for file in [p, z] {
        fs::remove_file(file).unwrap()
    }
    fs::remove_dir(dir).unwrap()
}

pub(crate) fn destination(label: &str) -> R<PathBuf> {
    if !safe(label) {
        return Err(crate::i18n::text("invalid_instance_name").into());
    }
    let root = library_dir();
    io(fs::create_dir_all(&root))?;
    for k in 0..1000 {
        let path = root.join(if k == 0 {
            label.to_owned()
        } else {
            format!("{label} ({k})")
        });
        if !path.exists() {
            return Ok(path);
        }
    }
    Err(crate::i18n::text("duplicate_instance_name").into())
}
fn relative(s: &str) -> R<PathBuf> {
    if s.contains('\\')
        || s.starts_with('/')
        || s.split('/').any(|c| {
            !safe(c)
                || matches!(
                    c.to_uppercase().split('.').next(),
                    Some("AUX" | "NUL" | "CON" | "PRN")
                )
        })
    {
        return Err(crate::i18n::text("unsafe_pack_path").into());
    }
    Ok(PathBuf::from(s))
}
fn write_file(dir: &Path, s: &str, reader: impl std::io::Read) -> R<()> {
    let path = dir.join(relative(s)?);
    io(fs::create_dir_all(path.parent().unwrap()))?;
    let mut dst = io(fs::File::create_new(path))?;
    io(std::io::copy(&mut reader.take(2_147_483_649), &mut dst))?;
    Ok(())
}
fn unpack(z: &mut zip::ZipArchive<fs::File>, dir: &Path) -> R<String> {
    use std::io::Read;
    if z.len() > 150000 {
        return Err(crate::i18n::text("pack_too_large").into());
    }
    let mr = z.file_names().any(|x| x == "modrinth.index.json");
    let prefix = if mr {
        String::new()
    } else {
        z.file_names()
            .find_map(|s| {
                s.strip_suffix("instance.cfg")
                    .filter(|v| v.is_empty() || v.ends_with('/'))
                    .map(str::to_owned)
            })
            .ok_or(crate::i18n::text("prism_zip_or_mrpack_required"))?
    };
    let game = dir.join("minecraft");
    io(fs::create_dir(&game))?;
    let title;
    if mr {
        let d: Value = serde_json::from_reader(
            z.by_name("modrinth.index.json")
                .map_err(err)?
                .take(8 * 1024 * 1024),
        )
        .map_err(err)?;
        title = d["name"].as_str().unwrap_or("Modpack").to_owned();
        let deps = &d["dependencies"];
        let ver = deps["minecraft"]
            .as_str()
            .ok_or(crate::i18n::text("missing_minecraft"))?;
        let mut label = "Vanilla";
        let mut build = "";
        for (key, v) in deps
            .as_object()
            .ok_or(crate::i18n::text("missing_dependencies"))?
        {
            if key == "minecraft" {
                continue;
            }
            if label != "Vanilla" {
                return Err(crate::i18n::text("multiple_loaders_in_pack").into());
            }
            let found = crate::catalog::LOADERS
                .iter()
                .find(|x| x.2 == key)
                .ok_or(crate::i18n::text("pack_needs_an_unsupported_loader"))?;
            label = found.0;
            build = v
                .as_str()
                .ok_or(crate::i18n::text("missing_loader_version"))?;
        }
        let parts = crate::catalog::parts(ver, label, build)?;
        io(fs::write(
            dir.join("mmc-pack.json"),
            json!({"formatVersion":1,"components":parts}).to_string(),
        ))?;
        let mut total = 0u64;
        for item in d["files"]
            .as_array()
            .ok_or(crate::i18n::text("missing_file_list"))?
        {
            if item["env"]["client"] == "unsupported" || item["env"]["client"] == "optional" {
                continue;
            }
            let path = item["path"]
                .as_str()
                .ok_or(crate::i18n::text("empty_path"))?;
            relative(path)?;
            let url = item["downloads"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .find(|s| s.starts_with("https://cdn.modrinth.com/data/"))
                .ok_or(crate::i18n::text("source_outside_modrinth_cdn"))?;
            let out = io(curl().args(["--max-filesize", "536870912", url]).output())?;
            total += out.stdout.len() as u64;
            if total > 12_000_000_000
                || !out.status.success()
                || item["hashes"]["sha512"] != format!("{:x}", Sha512::digest(&out.stdout))
            {
                return Err(crate::i18n::render("cannot_verify_path", &[&(path)]));
            }
            write_file(&game, path, out.stdout.as_slice())?;
        }
    } else {
        let mut cfg = String::new();
        io(z.by_name(&format!("{prefix}instance.cfg"))
            .map_err(err)?
            .take(256 * 1024)
            .read_to_string(&mut cfg))?;
        title = key(&cfg, "name").to_owned();
        let pack: Value = serde_json::from_reader(
            z.by_name(&format!("{prefix}mmc-pack.json"))
                .map_err(err)?
                .take(1024 * 1024),
        )
        .map_err(err)?;
        if !pack["components"]
            .as_array()
            .is_some_and(|a| a.iter().any(|c| c["uid"] == "net.minecraft"))
        {
            return Err(crate::i18n::text("missing_minecraft_version").into());
        }
        io(fs::write(dir.join("mmc-pack.json"), pack.to_string()))?;
    }
    if !safe(&title) {
        return Err(crate::i18n::text("check_pack_name").into());
    }
    let mut total = 0u64;
    for j in 0..z.len() {
        let entry = z.by_index(j).map_err(err)?;
        if entry.is_dir() {
            continue;
        }
        let Some(n) = entry.name().strip_prefix(&prefix) else {
            continue;
        };
        let path = if mr {
            n.strip_prefix("overrides/")
                .or_else(|| n.strip_prefix("client-overrides/"))
        } else {
            n.strip_prefix("minecraft/")
                .or_else(|| n.strip_prefix(".minecraft/"))
        };
        if let Some(file) = path.map(str::to_string) {
            total = total.saturating_add(entry.size());
            if total > 20_000_000_000 || entry.size() > 2_147_483_648 {
                return Err(crate::i18n::text("extraction_limit_exceeded").into());
            }
            write_file(&game, &file, entry)?;
        }
    }
    Ok(title)
}
pub fn import(s: &str) -> R<String> {
    let input = Path::new(s);
    if !input.is_file() {
        return Err(crate::i18n::text("choose_a_local_zip_or_mrpack").into());
    }
    let mut z = zip::ZipArchive::new(io(fs::File::open(input))?).map_err(err)?;
    let base = library_dir();
    io(fs::create_dir_all(&base))?;
    let tmp = base.join(format!(".lumen-import-{}", stamp()));
    io(fs::create_dir(&tmp))?;
    let task = (|| {
        let title = unpack(&mut z, &tmp)?;
        let dst = destination(&title)?;
        io(fs::write(
            tmp.join("instance.cfg"),
            format!(
                "[General]\nname={}\nInstanceType=OneSix\niconKey=default\n",
                name(&dst)
            ),
        ))?;
        io(fs::rename(&tmp, &dst))?;
        Ok(name(&dst))
    })();
    if task.is_err()
        && tmp.parent() == Some(base.as_path())
        && name(&tmp).starts_with(".lumen-import-")
    {
        let _ = fs::remove_dir_all(&tmp);
    }
    task
}
#[test]
fn reject_traversal() {
    for s in [
        "../file",
        "x/../../data",
        "C:/foo",
        "/abs",
        "mods\\test",
        "foo/con.txt",
    ] {
        assert!(relative(s).is_err())
    }
    assert!(relative("mods/fabric.jar").is_ok());
}

pub fn archived() -> PathBuf {
    root().join("Lumen/archived")
}
pub fn move_instance(p: &Path, restore: bool) -> R<String> {
    idle()?;
    let (from, to) = if restore {
        (archived(), library_dir())
    } else {
        (library_dir(), archived())
    };
    if p.parent() != Some(from.as_path()) || !p.join("instance.cfg").is_file() || !safe(&name(p)) {
        return Err(crate::i18n::text("invalid_instance_directory").into());
    }
    let dst = to.join(name(p));
    if dst.exists() {
        return Err(crate::i18n::text("duplicate_instance_name_no_changes_made").into());
    }
    io(fs::create_dir_all(to))?;
    io(fs::rename(p, dst))?;
    Ok(if restore {
        crate::i18n::text("restored")
    } else {
        crate::i18n::text("archived_restore_from_library")
    }
    .into())
}
#[test]
fn local_archive() {
    let d = std::env::temp_dir().join(format!("lumen-import-{}", stamp()));
    fs::create_dir(&d).unwrap();
    let p = d.join("test.zip");
    let mut z = Archive::new(fs::File::create_new(&p).unwrap());
    for (n, b) in [
        (
            "pack/instance.cfg",
            "name=Example\nPreLaunchCommand=ignored",
        ),
        (
            "pack/mmc-pack.json",
            r#"{"components":[{"uid":"net.minecraft","version":"26.2"}]}"#,
        ),
        ("pack/.minecraft/mods/fixture.txt", "abc"),
    ] {
        start(&mut z, n).unwrap();
        z.write_all(b.as_bytes()).unwrap()
    }
    drop(z.finish().unwrap());
    let mut z = zip::ZipArchive::new(fs::File::open(&p).unwrap()).unwrap();
    assert_eq!(unpack(&mut z, &d).unwrap(), "Example");
    drop(z);
    assert_eq!(read(&d.join("minecraft/mods/fixture.txt")), "abc");
    assert!(!d.join("instance.cfg").exists());
    for n in ["minecraft/mods/fixture.txt", "mmc-pack.json", "test.zip"] {
        fs::remove_file(d.join(n)).unwrap()
    }
    for n in ["minecraft/mods", "minecraft", ""] {
        fs::remove_dir(d.join(n)).unwrap()
    }
}
#[test]
#[ignore]
fn automatic_discovery() {
    let instance = Instance {
        ver: "26.2".into(),
        loader: "Fabric 0.20.1".into(),
        ..Default::default()
    };
    for k in 0..=3 {
        let hits = search(&instance, k, "").unwrap();
        let illustrations = hits
            .iter()
            .filter(|x| {
                x["icon_url"]
                    .as_str()
                    .is_some_and(|url| url.starts_with("https://cdn.modrinth.com/"))
                    && x["description"].as_str().is_some_and(|s| !s.is_empty())
            })
            .count();
        println!(
            "{}: {illustrations}/{} projects with icon and summary",
            TYPES[k],
            hits.len()
        );
        assert!(illustrations > 0);
    }
}
