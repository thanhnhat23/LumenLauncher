use crate::{actions, catalog, err, library::*};
use serde_json::{Value as V, json};
use sha2::Digest;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
    },
    time::Duration,
};
const ATL: &str = "https://api.atlauncher.com/v1";
const CDN: &str = "https://download.nodecdn.net/containers/atl";
const FTB: &str = "https://api.feed-the-beast.com/v1/modpacks/public/modpack";
const TECH: &str = "https://api.technicpack.net";
fn agent() -> &'static ureq::Agent {
    static A: OnceLock<ureq::Agent> = OnceLock::new();
    A.get_or_init(|| {
        ureq::AgentBuilder::new()
            .redirects(0)
            .timeout_connect(Duration::from_secs(12))
            .timeout_read(Duration::from_secs(30))
            .user_agent("LumenLauncher/0.8")
            .build()
    })
}
fn checked(raw: &str) -> R<url::Url> {
    let u = url::Url::parse(raw).map_err(err)?;
    let h = u.host_str().unwrap_or_default();
    if u.scheme() != "https"
        || u.port().is_some()
        || !u.username().is_empty()
        || u.password().is_some()
        || !(matches!(
            h,
            "download.nodecdn.net"
                | "api.atlauncher.com"
                | "api.technicpack.net"
                | "api.feed-the-beast.com"
                | "cdn.modrinth.com"
                | "github.com"
                | "release-assets.githubusercontent.com"
                | "www.dropbox.com"
                | "dl.dropboxusercontent.com"
                | "dist.modpacks.ch"
        ) || [
            ".technicpack.net",
            ".forgecdn.net",
            ".feed-the-beast.com",
            ".atlauncher.com",
            ".dropboxusercontent.com",
        ]
        .iter()
        .any(|d| h.ends_with(d)))
    {
        return Err(crate::i18n::render("unsupported_download_host_h", &[&(h)]));
    }
    Ok(u)
}
fn response(raw: &str) -> R<ureq::Response> {
    let mut u = checked(raw)?;
    for _ in 0..6 {
        let r = agent().get(u.as_str()).call().map_err(|e| match e {
            ureq::Error::Status(n, _) => format!("HTTP {n} · {}", u.host_str().unwrap_or("")),
            ureq::Error::Transport(t) => format!("{} · {}", u.host_str().unwrap_or(""), t.kind()),
        })?;
        if r.status() == 200 {
            return Ok(r);
        }
        if !(300..400).contains(&r.status()) {
            break;
        }
        u = checked(
            u.join(
                r.header("Location")
                    .ok_or(crate::i18n::text("missing_redirect_address"))?,
            )
            .map_err(err)?
            .as_str(),
        )?;
    }
    Err(crate::i18n::text("invalid_pack_redirect").into())
}
fn get(raw: &str) -> R<V> {
    let r = response(raw)?;
    let d: V = serde_json::from_reader(r.into_reader().take(48 << 20)).map_err(err)?;
    if d["error"] == true || d["status"] == "error" {
        return Err(crate::i18n::text("pack_not_found_in_catalog").into());
    }
    Ok(d)
}
fn arr<'a>(d: &'a V, k: &str) -> R<&'a Vec<V>> {
    d[k].as_array()
        .ok_or_else(|| crate::i18n::render("missing_data_k", &[&(k)]))
}
fn s<'a>(d: &'a V, k: &str) -> &'a str {
    d[k].as_str().unwrap_or("")
}
fn valid(x: &str) -> R<&str> {
    if x.is_empty()
        || x.len() > 120
        || x.starts_with('.')
        || !x
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-+ ".contains(&b))
    {
        Err(crate::i18n::text("invalid_pack_id_or_version").into())
    } else {
        Ok(x)
    }
}
fn tech(id: &str) -> R<V> {
    get(&format!("{TECH}/modpack/{}?build=999", valid(id)?))
}
fn solder(d: &V, id: &str) -> R<String> {
    let base = s(d, "solder").trim_end_matches('/');
    if !checked(base)?
        .host_str()
        .unwrap_or("")
        .ends_with(".technicpack.net")
    {
        return Err(crate::i18n::text("external_technic_solder_servers_unsupported").into());
    }
    Ok(format!("{base}/modpack/{id}"))
}
fn ftb(id: &str) -> R<V> {
    get(&format!("{FTB}/{}", valid(id)?))
}
pub fn search(site: &str, q: &str) -> R<V> {
    let query: String = url::form_urlencoded::byte_serialize(q.trim().as_bytes()).collect();
    let list: Vec<V> = match site {
        "ATLauncher" => {
            let d = get(&format!("{ATL}/packs/simple"))?;
            let key = q.trim().to_lowercase().replace(' ', "");
            arr(&d,"data")?.iter().rev().filter(|p|p["type"]=="public"&&(s(p,"safeName").to_lowercase().contains(&key)||s(p,"name").to_lowercase().contains(&key))).map(|p|json!({"id":p["safeName"],"name":p["name"],"image":format!("{CDN}/launcher/images/{}.png",s(p,"safeName").to_ascii_lowercase())})).collect()
        }
        "FTB" => {
            let url = if query.is_empty() {
                format!("{FTB}/popular/installs/12")
            } else {
                format!("{FTB}/search/24?term={query}")
            };
            let d = get(&url)?;
            let ids = arr(&d, "packs")?;
            let mut rows = vec![];
            for batch in ids.chunks(6) {
                std::thread::scope(|scope| {
                    let lang = crate::i18n::current();
                    let handles: Vec<_> = batch
                        .iter()
                        .map(|k| {
                            scope.spawn(move || {
                                crate::i18n::set(lang);
                                ftb(&k.to_string())
                            })
                        })
                        .collect();
                    for h in handles {
                        if let Ok(Ok(p)) = h.join() {
                            rows.push(json!({"id":p["id"].to_string(),"name":p["name"],"image":p["art"][0]["url"],"summary":p["synopsis"]}))
                        }
                    }
                })
            }
            if rows.is_empty() && !ids.is_empty() {
                return Err(crate::i18n::text("cannot_fetch_ftb_details").into());
            }
            rows
        }
        "Technic" => {
            let u = if query.is_empty() {
                format!("{TECH}/trending?build=999")
            } else {
                format!("{TECH}/search?build=999&q={query}")
            };
            arr(&get(&u)?, "modpacks")?
                .iter()
                .map(|p| json!({"id":p["slug"],"name":p["name"],"image":p["iconUrl"]}))
                .collect()
        }
        _ => return Err(crate::i18n::text("invalid_catalog").into()),
    };
    Ok(json!(list))
}
pub fn versions(site: &str, id: &str) -> R<V> {
    valid(id)?;
    let mut rows = Vec::new();
    let summary = match site {
        "ATLauncher" => {
            let p = &get(&format!("{ATL}/pack/{id}"))?["data"];
            for v in arr(p, "versions")? {
                rows.push(json!({"key":v["version"],"name":v["version"],"mc":v["minecraft"]}))
            }
            p["description"].clone()
        }
        "FTB" => {
            let p = ftb(id)?;
            for v in arr(&p, "versions")?
                .iter()
                .rev()
                .filter(|v| v["private"] != true)
            {
                rows.push(json!({"key":v["id"].to_string(),"name":v["name"],"mc":v["targets"][0]["version"],"kind":v["type"],"ram":v["specs"]["recommended"]}))
            }
            p["synopsis"].clone()
        }
        "Technic" => {
            let p = tech(id)?;
            if !s(&p, "solder").is_empty() {
                let d = get(&solder(&p, id)?)?;
                for v in arr(&d, "builds")?.iter().rev() {
                    rows.push(
                        json!({"key":v,"name":v,"kind":if v==&d["recommended"]{crate::i18n::text("recommended")}else{""}}),
                    )
                }
            } else {
                checked(s(&p, "url"))?;
                rows.push(json!({"key":p["version"],"name":p["version"],"mc":p["minecraft"]}))
            }
            p["description"].clone()
        }
        _ => return Err(crate::i18n::text("invalid_catalog").into()),
    };
    Ok(json!({"summary":summary,"rows":rows}))
}
struct File {
    url: String,
    path: String,
    hash: String,
    size: u64,
}
#[derive(Default)]
struct Plan {
    mc: String,
    label: String,
    build: String,
    files: Vec<File>,
    single: bool,
}
impl Plan {
    fn loader(&mut self, label: &str, b: &str) -> R<()> {
        self.label = match label.to_lowercase().trim_end_matches("-loader") {
            "forge" => "Forge",
            "fabric" => "Fabric",
            "neoforge" => "NeoForge",
            "quilt" => "Quilt",
            "vanilla" | "" => "Vanilla",
            _ => return Err(crate::i18n::render("unsupported_loader_label", &[&(label)])),
        }
        .into();
        self.build = b.trim_start_matches(&format!("{}-", self.mc)).into();
        Ok(())
    }
    fn add(&mut self, d: &V, url: String, path: String) -> R<()> {
        checked(&url)?;
        if !path.is_empty() {
            relative(&path)?;
        }
        let hash = ["sha256", "sha1", "md5"]
            .iter()
            .map(|k| s(d, k))
            .find(|v| !v.is_empty())
            .unwrap_or_default()
            .to_string();
        let size = d["size"].as_u64().or(d["filesize"].as_u64()).unwrap_or(0);
        if size > 2 << 30 || self.files.len() > 30000 {
            return Err(crate::i18n::text("pack_too_large").into());
        }
        self.files.push(File {
            url,
            path,
            hash,
            size,
        });
        Ok(())
    }
}
fn plan(site: &str, id: &str, v: &str) -> R<Plan> {
    valid(id)?;
    valid(v)?;
    let mut p = Plan::default();
    p.loader("", "")?;
    match site {
        "ATLauncher" => {
            let base = format!("{CDN}/packs/{id}/versions/{v}");
            let d = get(&format!("{base}/Configs.json"))?;
            p.mc = s(&d, "minecraft").into();
            let l = &d["loader"];
            let m = &l["metadata"];
            p.loader(
                s(l, "type"),
                m["loader"].as_str().unwrap_or(s(m, "version")),
            )?;
            for f in arr(&d, "mods")? {
                if f["client"] == false || (f["optional"] == true && f["selected"] != true) {
                    continue;
                }
                let url = match s(f, "download") {
                    "server" => format!("{CDN}/{}", s(f, "url").trim_start_matches('/')),
                    "direct" => s(f, "url").into(),
                    _ => {
                        return Err(crate::i18n::render(
                            "direct_download_not_allowed_for",
                            &[&(s(f, "name"))],
                        ));
                    }
                };
                let dir = match s(f, "type") {
                    "mods" | "mod" => "mods",
                    "resourcepack" | "resourcepacks" => "resourcepacks",
                    "shaderpack" | "shaderpacks" => "shaderpacks",
                    "ic2lib" => "mods/ic2",
                    "extract" if f["extractTo"] == "root" => "",
                    x => {
                        return Err(crate::i18n::render(
                            "unsupported_atlauncher_component_x",
                            &[&(x)],
                        ));
                    }
                };
                p.add(
                    f,
                    url,
                    if dir.is_empty() {
                        String::new()
                    } else {
                        format!("{dir}/{}", s(f, "file"))
                    },
                )?;
            }
            if d["noConfigs"] != true {
                p.add(&d["configs"], format!("{base}/Configs.zip"), String::new())?
            }
        }
        "FTB" => {
            let d = get(&format!("{FTB}/{id}/{v}"))?;
            for t in arr(&d, "targets")? {
                match s(t, "type") {
                    "game" => p.mc = s(t, "version").into(),
                    "modloader" => p.loader(s(t, "name"), s(t, "version"))?,
                    _ => (),
                }
            }
            for f in arr(&d, "files")? {
                if f["serveronly"] == true || f["optional"] == true {
                    continue;
                }
                let dir = s(f, "path").trim_start_matches("./").trim_end_matches('/');
                let file = s(f, "name");
                let path = if dir == "" || dir == "." {
                    file.into()
                } else {
                    format!("{dir}/{file}")
                };
                p.add(f, s(f, "url").into(), path)
                    .map_err(|e| format!("{file} · {e}"))?;
            }
        }
        "Technic" => {
            let d = tech(id)?;
            if s(&d, "solder").is_empty() {
                if d["version"] != v {
                    return Err(crate::i18n::text("version_changed_reopen_the_pack").into());
                }
                p.single = true;
                p.mc = s(&d, "minecraft").into();
                p.add(&d, s(&d, "url").into(), String::new())?
            } else {
                let r = get(&format!("{}/{v}", solder(&d, id)?))?;
                p.mc = s(&r, "minecraft").into();
                if !s(&r, "forge").is_empty() {
                    p.loader("forge", s(&r, "forge"))?
                }
                for f in arr(&r, "mods")? {
                    let k = s(f, "name");
                    if matches!(
                        k,
                        "forge" | "fabric" | "fabric-loader" | "neoforge" | "quilt"
                    ) {
                        p.loader(k, s(f, "version"))?;
                        continue;
                    }
                    p.add(f, s(f, "url").into(), String::new())?
                }
            }
        }
        _ => return Err(crate::i18n::text("invalid_catalog").into()),
    }
    valid(&p.mc)?;
    if p.files.is_empty() {
        return Err(crate::i18n::text("pack_has_no_files").into());
    }
    Ok(p)
}

static STOP: AtomicBool = AtomicBool::new(false);
static DONE: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);
static GENERATION: AtomicUsize = AtomicUsize::new(0);
static PREVIEW: Mutex<Option<(String, Plan)>> = Mutex::new(None);
pub fn preview(site: &str, id: &str, v: &str) -> R<V> {
    let generation = GENERATION.fetch_add(1, Relaxed) + 1;
    let p = plan(site, id, v)?;
    let key = format!("{site}/{id}/{v}");
    let size: u64 = p.files.iter().map(|f| f.size).sum();
    let d = json!({"count":p.files.len(),"size":size,"mc":p.mc,"loader":if p.single{"Theo ZIP"}else{&p.label},"build":p.build});
    let mut preview = PREVIEW.lock().map_err(err)?;
    if generation == GENERATION.load(Relaxed) {
        *preview = Some((key, p))
    }
    Ok(d)
}
pub fn progress(cancel: bool) -> V {
    if cancel {
        STOP.store(true, Relaxed)
    }
    json!({"done":DONE.load(Relaxed),"total":COUNT.load(Relaxed)})
}
fn active() -> R<()> {
    if STOP.load(Relaxed) {
        Err(crate::i18n::text("pack_installation_canceled").into())
    } else {
        Ok(())
    }
}
pub(crate) fn relative(raw: &str) -> R<std::path::PathBuf> {
    if raw.is_empty()
        || raw.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
        || raw.chars().any(char::is_control)
        || raw.split('/').any(|c| {
            let n = c
                .split('.')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_uppercase();
            c.is_empty()
                || c.ends_with(['.', ' '])
                || matches!(
                    n.as_str(),
                    "CON" | "NUL" | "AUX" | "PRN" | "CONIN$" | "CONOUT$"
                )
                || ((n.starts_with("COM") || n.starts_with("LPT")) && n.len() == 4)
        })
    {
        return Err(crate::i18n::render("path_denied_raw", &[&(raw)]));
    }
    Ok(raw.into())
}
fn verify<D: Digest + Default>(path: &Path, hash: &str) -> R<()> {
    let mut f = fs::File::open(path).map_err(err)?;
    let mut h = D::default();
    let mut buf = [0; 65536];
    loop {
        let n = f.read(&mut buf).map_err(err)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    if h.finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
        .eq_ignore_ascii_case(hash)
    {
        Ok(())
    } else {
        Err(crate::i18n::text("file_checksum_mismatch").into())
    }
}
fn fetch(f: &File, path: &Path) -> R<()> {
    let mut r = response(&f.url)?.into_reader();
    let mut dst = fs::File::create(path).map_err(err)?;
    let mut buf = [0; 65536];
    let mut bytes = 0u64;
    loop {
        active()?;
        let n = r.read(&mut buf).map_err(err)?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        if bytes > 2 << 30 || (f.size > 0 && bytes > f.size) {
            return Err(crate::i18n::text("download_limit_exceeded").into());
        }
        dst.write_all(&buf[..n]).map_err(err)?
    }
    drop(dst);
    if f.size > 0 && bytes != f.size {
        return Err(crate::i18n::text("size_mismatch").into());
    }
    match f.hash.len() {
        0 => Ok(()),
        32 => verify::<md5::Md5>(path, &f.hash),
        40 => verify::<sha1::Sha1>(path, &f.hash),
        64 => verify::<sha2::Sha256>(path, &f.hash),
        _ => Err(crate::i18n::text("unknown_checksum_format").into()),
    }
}
fn extract(path: &Path, game: &Path, budget: &mut u64) -> R<()> {
    let mut zip = zip::ZipArchive::new(fs::File::open(path).map_err(err)?).map_err(err)?;
    if zip.len() > 100000 {
        return Err(crate::i18n::text("too_many_files").into());
    }
    for n in 0..zip.len() {
        active()?;
        let mut item = zip.by_index(n).map_err(err)?;
        if item.is_dir() {
            continue;
        }
        let to = game.join(relative(item.name().trim_start_matches("./"))?);
        if item.is_symlink() || item.size() > 2 << 30 || item.size() > *budget {
            return Err(crate::i18n::text("unsafe_or_oversized_zip").into());
        }
        let size = item.size();
        *budget -= size;
        fs::create_dir_all(to.parent().unwrap()).map_err(err)?;
        let mut dst = fs::File::create(to).map_err(err)?;
        if std::io::copy(&mut (&mut item).take(size + 1), &mut dst).map_err(err)? != size {
            return Err(crate::i18n::text("incomplete_zip_download").into());
        }
    }
    Ok(())
}
fn detect(p: &mut Plan, game: &Path) -> R<()> {
    let path = game.join("bin/modpack.jar");
    if !path.exists() {
        if p.single && game.join("mods").exists() {
            return Err(crate::i18n::text("cannot_detect_loader_in_technic_zip").into());
        }
        return Ok(());
    }
    let mut zip = zip::ZipArchive::new(fs::File::open(&path).map_err(err)?).map_err(err)?;
    for key in ["version.json", "install_profile.json"] {
        if let Ok(file) = zip.by_name(key) {
            let d: V = serde_json::from_reader(file.take(2 << 20)).map_err(err)?;
            let d = if d["versionInfo"].is_object() {
                &d["versionInfo"]
            } else {
                &d
            };
            for x in arr(d, "libraries")? {
                let n = s(x, "name");
                for (prefix, k) in [
                    ("net.minecraftforge:forge:", "forge"),
                    ("net.fabricmc:fabric-loader:", "fabric"),
                    ("net.neoforged:neoforge:", "neoforge"),
                    ("org.quiltmc:quilt-loader:", "quilt"),
                ] {
                    if let Some(v) = n.strip_prefix(prefix) {
                        return p.loader(k, v.split(':').next().unwrap());
                    }
                }
            }
        }
    }
    Err(crate::i18n::text("custom_modpack_jar_unsupported").into())
}
fn materialize(mut p: Plan, tmp: &Path) -> R<()> {
    let game = tmp.join("minecraft");
    fs::create_dir(&game).map_err(err)?;
    let parts = if p.single {
        None
    } else {
        Some(catalog::parts(&p.mc, &p.label, &p.build)?)
    };
    COUNT.store(p.files.len(), Relaxed);
    let next = AtomicUsize::new(0);
    let failure = Mutex::new(None);
    std::thread::scope(|scope| {
        let lang = crate::i18n::current();
        for _ in 0..6 {
            scope.spawn(|| {
                crate::i18n::set(lang);
                loop {
                    if STOP.load(Relaxed) || failure.lock().unwrap().is_some() {
                        break;
                    }
                    let n = next.fetch_add(1, Relaxed);
                    let Some(f) = p.files.get(n) else { break };
                    let dest = tmp.join(n.to_string());
                    let mut result = fetch(f, &dest);
                    if result.is_err() && !STOP.load(Relaxed) {
                        std::thread::sleep(Duration::from_millis(450));
                        result = fetch(f, &dest)
                    }
                    if let Err(e) = result {
                        *failure.lock().unwrap() =
                            Some(crate::i18n::render("file_e", &[&(n + 1), &(f.path), &(e)]));
                        break;
                    }
                    DONE.fetch_add(1, Relaxed);
                }
            });
        }
    });
    active()?;
    if let Some(e) = failure.into_inner().map_err(err)? {
        return Err(e);
    }
    let mut room = 12u64 << 30;
    for (n, f) in p.files.iter().enumerate() {
        active()?;
        let path = tmp.join(n.to_string());
        if f.path.is_empty() {
            extract(&path, &game, &mut room)?;
            fs::remove_file(path).map_err(err)?
        } else {
            let to = game.join(relative(&f.path)?);
            fs::create_dir_all(to.parent().unwrap()).map_err(err)?;
            fs::rename(path, to).map_err(err)?
        }
    }
    let components = match parts {
        Some(c) => c,
        None => {
            detect(&mut p, &game)?;
            catalog::parts(&p.mc, &p.label, &p.build)?
        }
    };
    fs::write(
        tmp.join("mmc-pack.json"),
        json!({"formatVersion":1,"components":components}).to_string(),
    )
    .map_err(err)
}
struct Stage(std::path::PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        if self
            .0
            .file_name()
            .is_some_and(|v| v.to_string_lossy().starts_with(".lumen-stage-"))
        {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}
fn stage(base: &Path) -> R<Stage> {
    let path = base.join(format!(".lumen-stage-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(base).map_err(err)?;
    fs::create_dir(&path).map_err(err)?;
    Ok(Stage(path))
}
pub fn install(site: &str, id: &str, v: &str, title: &str) -> R<String> {
    let dst = actions::destination(title)?;
    let key = format!("{site}/{id}/{v}");
    let (_, p) = PREVIEW
        .lock()
        .map_err(err)?
        .take()
        .filter(|x| x.0 == key)
        .ok_or(crate::i18n::text("reselect_the_version_to_verify_its"))?;
    STOP.store(false, Relaxed);
    DONE.store(0, Relaxed);
    COUNT.store(0, Relaxed);
    let tmp = stage(&library_dir())?;
    materialize(p, &tmp.0)?;
    fs::write(
        tmp.0.join("instance.cfg"),
        format!(
            "[General]\nname={}\nInstanceType=OneSix\niconKey=default\n",
            name(&dst)
        ),
    )
    .map_err(err)?;
    fs::write(
        tmp.0.join("lumen-source.json"),
        json!({"site":site,"pack":id,"release":v}).to_string(),
    )
    .map_err(err)?;
    active()?;
    fs::rename(&tmp.0, &dst).map_err(err)?;
    Ok(name(&dst))
}
#[test]
fn guard_paths() {
    for s in [
        "../abc",
        "/foo",
        "a\\b",
        "a/./b",
        "a/COM1.txt",
        "c:foo",
        "a/.. /b",
    ] {
        assert!(relative(s).is_err())
    }
    assert!(relative("mods/foo-1.jar").is_ok());
    assert!(checked("https://cdn.modrinth.com.example.org/test").is_err());
    assert!(checked("http://localhost").is_err());
}
#[test]
#[ignore]
fn providers_live() {
    for (site, id, v, q) in [
        ("ATLauncher", "AllTheFabric5", "v5.11.0", "fabric"),
        ("FTB", "100", "100638", "stone"),
        ("Technic", "tekkit-2", "1.2.6", "tekkit"),
    ] {
        println!("{site}");
        assert!(!search(site, q).unwrap().as_array().unwrap().is_empty());
        assert!(
            versions(site, id).unwrap()["rows"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["key"] == v)
        );
        let mut p = plan(site, id, v).unwrap();
        println!("{} {} {} {}", p.mc, p.label, p.build, p.files.len());
        if std::env::var("LUMEN_FULL_PACK").as_deref() != Ok(site)
            && std::env::var("LUMEN_FULL_PACK").as_deref() != Ok("all")
        {
            p.files.sort_by_key(|f| f.size);
            p.files.truncate(2)
        }
        let tmp = stage(&std::env::temp_dir()).unwrap();
        materialize(p, &tmp.0).unwrap();
        assert!(tmp.0.join("mmc-pack.json").is_file());
    }
}

pub fn origin(i: &Instance) -> V {
    let Some(root) = i.game.parent() else {
        return V::Null;
    };
    let d: V = serde_json::from_str(&read(&root.join("lumen-source.json"))).unwrap_or_default();
    if matches!(s(&d, "site"), "ATLauncher" | "FTB" | "Technic")
        && valid(s(&d, "pack")).is_ok()
        && valid(s(&d, "release")).is_ok()
    {
        d
    } else {
        V::Null
    }
}
