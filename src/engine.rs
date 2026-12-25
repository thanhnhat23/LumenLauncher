use crate::{library::*, offline::Profile};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use std::{
    fs,
    io::Read,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("LumenLauncher")
}
pub fn settings(i: &Instance) -> PathBuf {
    i.game.parent().unwrap_or(&i.game).join("lumen.json")
}
pub fn prefs(i: &Instance) -> Value {
    serde_json::from_str(&read(&settings(i))).unwrap_or(json!({}))
}
fn valid(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 180
        && !s.contains("..")
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_.-+".contains(c))
}
fn hex(s: &str) -> bool {
    s.len() == 40 && s.chars().all(|c| c.is_ascii_hexdigit())
}
pub(crate) fn fetch(url: &str, path: &Path, hash: &str) -> R<()> {
    if path.is_file() {
        return Ok(());
    }
    if ![
        "https://meta.prismlauncher.org/v1/",
        "https://libraries.minecraft.net/",
        "https://piston-data.mojang.com/",
        "https://piston-meta.mojang.com/",
        "https://resources.download.minecraft.net/",
        "https://maven.fabricmc.net/",
        "https://maven.quiltmc.org/",
        "https://files.prismlauncher.org/maven/",
        "https://maven.minecraftforge.net/",
        "https://maven.neoforged.net/",
        "https://maven.parchmentmc.org/",
        "https://repo.spongepowered.org/",
        "https://repo1.maven.org/maven2/",
        "https://launcher.mojang.com/",
        "https://meta.fabricmc.net/",
    ]
    .iter()
    .any(|x| url.starts_with(x))
    {
        return Err(crate::i18n::render(
            "missing_unsupported_source",
            &[&(name(path))],
        ));
    }
    let r = ureq::get(url)
        .timeout(Duration::from_secs(70))
        .call()
        .map_err(|_| crate::i18n::render("cannot_download", &[&(name(path))]))?;
    let mut buf = vec![];
    r.into_reader()
        .take(128 * 1024 * 1024)
        .read_to_end(&mut buf)
        .map_err(err)?;
    if buf.is_empty() || (!hash.is_empty() && format!("{:x}", Sha1::digest(&buf)) != hash) {
        return Err(format!("Sai checksum {}", name(path)));
    }
    fs::create_dir_all(path.parent().ok_or(crate::i18n::text("invalid_path"))?).map_err(err)?;
    let tmp = path.with_extension(format!("{}.part", uuid::Uuid::new_v4()));
    fs::write(&tmp, &buf).map_err(err)?;
    fs::rename(tmp, path).map_err(err)
}
pub(crate) fn meta(r: &Path, uid: &str, v: &str) -> R<Value> {
    if !valid(uid) || !valid(v) {
        return Err(crate::i18n::text("invalid_version").into());
    }
    let part = format!("{uid}/{v}.json");
    let p = r.join("meta").join(&part);
    fetch(&format!("https://meta.prismlauncher.org/v1/{part}"), &p, "")?;
    serde_json::from_str(&read(&p)).map_err(err)
}
fn allowed(v: &Value) -> bool {
    let Some(rules) = v["rules"].as_array() else {
        return true;
    };
    let mut ok = false;
    for rule in rules {
        if matches!(
            rule["os"]["name"].as_str(),
            None | Some("windows") | Some("windows-x64")
        ) && matches!(
            rule["os"]["arch"].as_str(),
            None | Some("x86_64") | Some("amd64")
        ) {
            ok = rule["action"] == "allow";
        }
    }
    ok
}
fn maven(s: &str) -> R<String> {
    if let Some((coord, ext)) = s.split_once('@') {
        if !matches!(ext, "jar" | "zip" | "txt" | "lzma" | "tsrg") {
            return Err(crate::i18n::text("unsupported_maven_format").into());
        }
        let path = maven(coord)?;
        return Ok(format!("{}.{}", path.trim_end_matches(".jar"), ext));
    }
    let a: Vec<_> = s.split(':').collect();
    if !(3..=4).contains(&a.len()) || !a.iter().all(|s| valid(s)) {
        return Err(crate::i18n::render("invalid_maven_coordinate_s", &[&(s)]));
    }
    Ok(format!(
        "{}/{}/{}/{}-{}{}.jar",
        a[0].replace('.', "/"),
        a[1],
        a[2],
        a[1],
        a[2],
        a.get(3).map(|s| format!("-{s}")).unwrap_or_default()
    ))
}
fn library(base: &Path, v: &Value) -> R<PathBuf> {
    let n = v["name"]
        .as_str()
        .ok_or(crate::i18n::text("missing_library_name"))?;
    let rel = maven(n)?;
    let p = base.join("libraries").join(&rel);
    let artifact = &v["downloads"]["artifact"];
    let url = artifact["url"]
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| {
            format!(
                "{}/{}",
                v["url"]
                    .as_str()
                    .unwrap_or("https://libraries.minecraft.net")
                    .trim_end_matches('/'),
                rel
            )
        });
    fetch(&url, &p, artifact["sha1"].as_str().unwrap_or(""))?;
    if let Some(size) = artifact["size"].as_u64() {
        if p.metadata().map_err(err)?.len() != size {
            return Err(crate::i18n::render("check_size_of_n", &[&(n)]));
        }
    }
    Ok(p)
}
fn assets(root: &Path, doc: &Value) -> R<String> {
    let a = &doc["assetIndex"];
    let id = a["id"]
        .as_str()
        .filter(|s| valid(s))
        .ok_or(crate::i18n::text("missing_asset_index"))?;
    let file = root.join("indexes").join(format!("{id}.json"));
    fetch(
        a["url"].as_str().unwrap_or(""),
        &file,
        a["sha1"].as_str().unwrap_or(""),
    )?;
    let d: Value = serde_json::from_str(&read(&file)).map_err(err)?;
    let mut pending = std::collections::BTreeSet::new();
    for v in d["objects"]
        .as_object()
        .ok_or(crate::i18n::text("invalid_asset_index"))?
        .values()
    {
        let h = v["hash"]
            .as_str()
            .filter(|s| hex(s))
            .ok_or(crate::i18n::text("invalid_asset_hash"))?;
        let part = format!("{}/{h}", &h[..2]);
        let file = root.join("objects").join(&part);
        if !file.is_file() {
            pending.insert((part, file, h.to_string()));
        }
    }
    if !pending.is_empty() {
        let jobs: Vec<_> = pending.into_iter().collect();
        std::thread::scope(|sc| {
            let lang = crate::i18n::current();
            let mut threads = vec![];
            for group in jobs.chunks(jobs.len().div_ceil(6)) {
                threads.push(sc.spawn(move || -> R<()> {
                    crate::i18n::set(lang);
                    for (part, dst, h) in group {
                        fetch(
                            &format!("https://resources.download.minecraft.net/{part}"),
                            dst,
                            h,
                        )?
                    }
                    Ok(())
                }))
            }
            for t in threads {
                t.join()
                    .map_err(|_| crate::i18n::text("asset_worker_failed"))??
            }
            Ok::<(), String>(())
        })?;
    }
    Ok(id.into())
}
pub fn java(i: &Instance) -> String {
    let prefs = prefs(i);
    if let Some(x) = prefs["java"].as_str().filter(|x| !x.is_empty()) {
        return x.into();
    }
    let cfg = read(&i.game.parent().unwrap().join("instance.cfg"));
    if key(&cfg, "OverrideJavaLocation") == "true" && Path::new(key(&cfg, "JavaPath")).is_file() {
        return key(&cfg, "JavaPath").into();
    }
    let g = read(&root().join("prismlauncher.cfg"));
    if Path::new(key(&g, "JavaPath")).is_file() {
        return key(&g, "JavaPath").into();
    }
    let j = root().join("java/java-runtime-epsilon/bin/javaw.exe");
    if j.exists() {
        return j.display().to_string();
    }
    std::env::var("JAVA_HOME")
        .map(|x| format!("{x}/bin/javaw.exe"))
        .unwrap_or_default()
}
pub fn memory(i: &Instance) -> u64 {
    prefs(i)["ram"]
        .as_u64()
        .or_else(|| i.memory.parse().ok())
        .unwrap_or(4096)
        .clamp(1024, 32768)
}
pub fn run(
    i: &Instance,
    session: Option<&Profile>,
    server: &str,
    mode: &str,
    access: Option<&str>,
) -> R<String> {
    let base = root();
    let doc = meta(&base, "net.minecraft", &i.ver)?;
    let java = crate::runtime::resolve(i, &doc)?;
    if !java.is_file()
        || !matches!(
            name(&java).to_ascii_lowercase().as_str(),
            "java.exe" | "javaw.exe"
        )
    {
        return Err(crate::i18n::text("select_javaw_exe_in_settings").into());
    }
    let mut libs = Vec::new();
    let pack: Value = serde_json::from_str(&read(&i.game.parent().unwrap().join("mmc-pack.json")))
        .map_err(err)?;
    let comps = pack["components"]
        .as_array()
        .ok_or(crate::i18n::text("missing_game_version"))?;
    let version = |id: &str| {
        comps
            .iter()
            .find(|x| x["uid"] == id)
            .and_then(|x| x["version"].as_str().or(x["cachedVersion"].as_str()))
    };
    let dep = doc["requires"]
        .as_array()
        .and_then(|arr| {
            arr.iter()
                .find(|x| matches!(x["uid"].as_str(), Some("org.lwjgl" | "org.lwjgl3")))
        })
        .ok_or(crate::i18n::text("missing_lwjgl_metadata"))?;
    let component = dep["uid"].as_str().unwrap();
    let lwjgl = version(component)
        .or_else(|| dep["suggests"].as_str())
        .ok_or(crate::i18n::text("missing_lwjgl"))?;
    let mut docs = vec![meta(&base, component, lwjgl)?, doc.clone()];
    let mut entry = "net.minecraft.client.main.Main";
    if doc["mainClass"] != entry {
        return Err(crate::i18n::text("minecraft_applets_are_unsupported").into());
    }
    let mut extra = vec![];
    let mut installer = None;
    let mut count = 0;
    for c in comps {
        let uid = c["uid"].as_str().unwrap_or("");
        if matches!(
            uid,
            "net.minecraft" | "org.lwjgl" | "org.lwjgl3" | "net.fabricmc.intermediary"
        ) {
            continue;
        }
        if !crate::catalog::LOADERS.iter().any(|v| v.1 == uid) {
            return Err(crate::i18n::render("unsupported_component_uid", &[&(uid)]));
        }
        count += 1;
        if count > 1 {
            return Err(crate::i18n::text("multiple_mod_loaders_in_instance").into());
        }
        let build = version(uid).ok_or(crate::i18n::text("loader_version_missing"))?;
        let d = meta(&base, uid, build)?;
        if d["requires"].as_array().into_iter().flatten().any(|v| {
            v["uid"] == "net.minecraft" && v["equals"].as_str().is_some_and(|s| s != i.ver)
        }) {
            return Err(crate::i18n::text("loader_does_not_match_minecraft").into());
        }
        if matches!(
            uid,
            "net.fabricmc.fabric-loader" | "org.quiltmc.quilt-loader"
        ) {
            docs.push(meta(&base, "net.fabricmc.intermediary", &i.ver)?);
            entry = if uid.starts_with("org.quiltmc") {
                "org.quiltmc.loader.impl.launch.knot.KnotClient"
            } else {
                "net.fabricmc.loader.impl.launch.knot.KnotClient"
            };
        } else {
            entry = match d["mainClass"].as_str() {
                Some("io.github.zekerzhayard.forgewrapper.installer.Main") => {
                    "io.github.zekerzhayard.forgewrapper.installer.Main"
                }
                Some("net.minecraft.launchwrapper.Launch") => "net.minecraft.launchwrapper.Launch",
                _ => return Err(crate::i18n::text("unsupported_loader").into()),
            };
            extra = fml_args(&d)?;
            for v in d["mavenFiles"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|x| allowed(x))
            {
                let file = library(&base, v)?;
                if v["name"]
                    .as_str()
                    .is_some_and(|n| n.ends_with(":installer"))
                {
                    installer = Some(file)
                }
            }
            if entry.starts_with("io.github") && installer.is_none() {
                return Err(crate::i18n::text("missing_forge_installer").into());
            }
        }
        docs.push(d)
    }
    let natives = home().join("natives").join(&i.ver);
    let mut has_natives = false;
    let mut seen = std::collections::HashSet::new();
    for d in docs.iter().rev() {
        for v in d["libraries"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|x| allowed(x))
        {
            if v["natives"].is_object() {
                if let Some(win) = v["natives"]["windows"].as_str() {
                    let cls = win.replace("${arch}", "64");
                    let coordinate = v["name"]
                        .as_str()
                        .ok_or(crate::i18n::text("missing_native_library"))?;
                    let jar = library(
                        &base,
                        &json!({"name":format!("{coordinate}:{cls}"),"downloads":{"artifact":v["downloads"]["classifiers"][&cls]},"url":v["url"]}),
                    )?;
                    extract_dlls(&jar, &natives)?;
                    has_natives = true;
                }
                if !v["downloads"]["artifact"].is_object() {
                    continue;
                }
            }
            let coord = v["name"].as_str().unwrap_or("");
            let a: Vec<_> = coord.split(':').collect();
            if a.len() < 3 {
                return Err(crate::i18n::text("missing_maven_coordinates").into());
            }
            if !seen.insert((a[0], a[1], a.get(3).copied())) {
                continue;
            }
            let path = library(&base, v)?;
            libs.push(path);
        }
    }
    let client = library(&base, &doc["mainJar"])?;
    libs.push(client.clone());
    let assetdir = base.join("assets");
    let index = assets(&assetdir, &doc)?;
    let demo = session.is_none();
    let game = if mode == "smoke" {
        home().join("smoke").join(&i.id)
    } else if demo {
        home().join("demo").join(&i.id)
    } else {
        i.game.clone()
    };
    fs::create_dir_all(&game).map_err(err)?;
    let mut cmd = Command::new(&java);
    cmd.env_remove("LUMEN_CURSEFORGE_API_KEY");
    cmd.current_dir(&game).creation_flags(0x08000000).args([
        "-Xms512M",
        "-Dfile.encoding=UTF-8",
        "-Dminecraft.launcher.brand=Lumen",
        concat!("-Dminecraft.launcher.version=", env!("CARGO_PKG_VERSION")),
    ]);
    crate::jvm::configure(
        &mut cmd,
        i,
        &java,
        if demo || mode == "smoke" {
            2048
        } else {
            memory(i)
        },
        mode != "check" && mode != "smoke" && !demo,
    )?;
    if doc["compatibleJavaMajors"]
        .as_array()
        .is_some_and(|v| v.iter().any(|x| x.as_i64().unwrap_or(0) >= 24))
    {
        cmd.arg("--enable-native-access=ALL-UNNAMED");
    }
    for arg in doc["+jvmArgs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str())
    {
        if matches!(
            arg,
            "-XX:+UnlockDiagnosticVMOptions" | "-XX:-UseBASE64Intrinsics"
        ) {
            cmd.arg(arg);
        }
    }
    if has_natives {
        cmd.arg(format!("-Djava.library.path={}", natives.display()));
    }
    if let Some(path) = installer {
        cmd.arg(format!(
            "-Dforgewrapper.librariesDir={}",
            base.join("libraries").display()
        ))
        .arg(format!("-Dforgewrapper.installer={}", path.display()))
        .arg(format!("-Dforgewrapper.minecraft={}", client.display()));
    }
    cmd.arg("-cp")
        .arg(std::env::join_paths(&libs).map_err(err)?);
    if mode == "check" {
        let result = cmd.arg("-version").output().map_err(err)?;
        if !result.status.success() {
            return Err(crate::i18n::text("java_failed_to_start").into());
        }
        return Ok(format!(
            "{} • {entry} • {} JAR • assets {index} • {}",
            i.ver,
            libs.len(),
            String::from_utf8_lossy(&result.stderr)
                .lines()
                .next()
                .unwrap_or("")
        ));
    }

    let prefs = prefs(i);
    cmd.args([
        entry,
        "--username",
        session.map(|s| s.name.as_str()).unwrap_or("Demo"),
        "--version",
        &i.ver,
        "--gameDir",
    ])
    .arg(&game)
    .arg("--assetsDir")
    .arg(&assetdir)
    .args([
        "--assetIndex",
        &index,
        "--uuid",
        session
            .map(|s| s.uuid.as_str())
            .unwrap_or("00000000000000000000000000000000"),
        "--accessToken",
        access.unwrap_or("0"),
        "--userType",
        if access.is_some() { "msa" } else { "legacy" },
        "--versionType",
        "release",
        "--width",
        &prefs["width"].as_u64().unwrap_or(1280).to_string(),
        "--height",
        &prefs["height"].as_u64().unwrap_or(720).to_string(),
    ]);
    cmd.args(extra);
    if demo {
        cmd.arg("--demo");
    } else if mode == "world" {
        cmd.args(["--quickPlaySingleplayer", server]);
    } else if !server.trim().is_empty() {
        cmd.args(["--quickPlayMultiplayer", server.trim()]);
    }
    if mode != "smoke" && !demo {
        idle()?;
    }
    let logs = home().join("logs");
    fs::create_dir_all(&logs).map_err(err)?;
    let log = fs::File::create(logs.join(format!("{}.log", i.id))).map_err(err)?;
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(log.try_clone().map_err(err)?)
        .stderr(log)
        .spawn()
        .map_err(err)?;

    let pid = child.id();
    std::thread::sleep(Duration::from_millis(1250));
    if let Some(exit) = child.try_wait().map_err(err)? {
        return Err(crate::i18n::render(
            "game_exited_with_exit_check_lumen",
            &[&(exit)],
        ));
    }
    crate::workspace::track(&i.id, child);
    Ok(crate::i18n::render(
        "launched_pid_pid",
        &[
            &(i.ver),
            &(pid),
            &(if demo {
                crate::i18n::text("separate_demo")
            } else if access.is_some() {
                "Microsoft"
            } else {
                "Offline"
            }),
        ],
    ))
}
#[test]
fn coordinates() {
    assert_eq!(
        maven("com.mojang:minecraft:26.2:client").unwrap(),
        "com/mojang/minecraft/26.2/minecraft-26.2-client.jar"
    );
    assert!(maven("a:../x:1").is_err());
    assert!(!allowed(
        &json!({"rules":[{"action":"allow","os":{"name":"linux"}}]})
    ))
}
fn fml_args(d: &Value) -> R<Vec<String>> {
    let mut args = vec![];
    let mut words = d["minecraftArguments"]
        .as_str()
        .unwrap_or("")
        .split_whitespace();
    while let Some(k) = words.next() {
        if k == "--launchTarget" || k == "--tweakClass" || k.starts_with("--fml.") {
            let value = words
                .next()
                .filter(|v| valid(v))
                .ok_or(crate::i18n::text("invalid_loader_argument"))?;
            args.extend([k.to_owned(), value.to_owned()])
        }
    }
    for v in d["+tweakers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|s| valid(s))
    {
        args.extend(["--tweakClass".into(), v.to_owned()])
    }
    Ok(args)
}
fn extract_dlls(jar: &Path, dir: &Path) -> R<()> {
    let mut zip = zip::ZipArchive::new(fs::File::open(jar).map_err(err)?).map_err(err)?;
    fs::create_dir_all(dir).map_err(err)?;
    for n in 0..zip.len() {
        let mut file = zip.by_index(n).map_err(err)?;
        let filename = file.name().to_owned();
        if !valid(&filename) || !filename.to_lowercase().ends_with(".dll") {
            continue;
        }
        if file.size() > 67108864 {
            return Err(crate::i18n::text("native_library_too_large").into());
        }
        let dest = dir.join(&filename);
        if dest.is_file() && dest.metadata().map_err(err)?.len() == file.size() {
            continue;
        }
        let tmp = dest.with_extension("part");
        let mut f = fs::File::create(&tmp).map_err(err)?;
        std::io::copy(&mut file, &mut f).map_err(err)?;
        drop(f);
        fs::rename(tmp, dest).map_err(err)?
    }
    Ok(())
}
#[test]
fn launch_arguments() {
    let d = json!({"minecraftArguments":"--username ignored --fml.neoForgeVersion 26.2.0.95 --fml.mcVersion 26.2 --launchTarget forge_client"});
    assert_eq!(
        fml_args(&d).unwrap(),
        [
            "--fml.neoForgeVersion",
            "26.2.0.95",
            "--fml.mcVersion",
            "26.2",
            "--launchTarget",
            "forge_client"
        ]
    );
}

#[test]
#[ignore]
fn check_loader_installations() {
    let mut errors = vec![];
    for (label, build) in [
        ("Forge", "65.1.10"),
        ("NeoForge", "26.2.0.95"),
        ("Fabric", "0.20.1"),
        ("Quilt", "0.31.0-beta.9"),
        ("Vanilla", ""),
    ] {
        let path = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir_all(&path).unwrap();
        let parts = crate::catalog::parts("26.2", label, build).unwrap();
        fs::write(
            path.join("mmc-pack.json"),
            json!({"components":parts}).to_string(),
        )
        .unwrap();
        let i = Instance {
            game: path.join("minecraft"),
            ver: "26.2".into(),
            loader: format!("{label} {build}"),
            ..Default::default()
        };
        let r = run(&i, None, "", "check", None);
        println!("{label}: {r:?}");
        if let Err(e) = r {
            errors.push((label, e))
        }
        fs::remove_dir_all(path).unwrap();
    }
    assert!(errors.is_empty(), "{errors:?}")
}
