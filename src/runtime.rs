use crate::{
    content::{agent, read_json},
    engine, err,
    library::*,
};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};
pub(crate) fn major(java: &Path) -> Option<u64> {
    let txt = read(&java.parent()?.parent()?.join("release"));
    let s = txt
        .lines()
        .find_map(|s| s.strip_prefix("JAVA_VERSION="))?
        .trim_matches('"');
    s.strip_prefix("1.")
        .unwrap_or(s)
        .split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}
fn download(target: &Path, v: u64) -> R<PathBuf> {
    if !matches!(v, 8 | 16 | 17 | 21 | 25) {
        return Err(crate::i18n::render("select_java_v_in_settings", &[&(v)]));
    }
    let meta = read_json(agent().get(&format!(
        "https://meta.prismlauncher.org/v1/net.minecraft.java/java{v}.json"
    )))?;
    let rt = meta["runtimes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|r| {
            r["runtimeOS"] == "windows-x64"
                && r["vendor"] == "mojang"
                && r["version"]["major"] == v
                && r["checksum"]["type"] == "sha1"
        })
        .ok_or(crate::i18n::render(
            "missing_java_v_for_windows_x64",
            &[&(v)],
        ))?;
    fs::create_dir_all(target).map_err(err)?;
    let dir = target.join(format!("java{v}"));
    let stage = target.join(format!(".lumen-jre-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&stage).map_err(err)?;
    let result = (|| {
        let url = rt["url"].as_str().unwrap_or("");
        let h = rt["checksum"]["hash"].as_str().unwrap_or("");
        if !url.starts_with("https://piston-meta.mojang.com/") || h.len() != 40 {
            return Err(crate::i18n::text("invalid_java_source").into());
        }
        let path = stage.join("runtime.json");
        engine::fetch(url, &path, h)?;
        let manifest: Value = serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)?;
        let mut files = vec![];
        for (key, f) in manifest["files"]
            .as_object()
            .ok_or(crate::i18n::text("missing_java_catalog"))?
        {
            let out = stage.join(crate::packs::relative(key)?);
            if f["type"] == "directory" {
                fs::create_dir_all(out).map_err(err)?;
                continue;
            }
            let raw = &f["downloads"]["raw"];
            let u = raw["url"].as_str().unwrap_or("");
            let hash = raw["sha1"].as_str().unwrap_or("");
            if !u.starts_with("https://piston-data.mojang.com/")
                || hash.len() != 40
                || !hash.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Err(crate::i18n::render(
                    "cannot_verify_java_file_key",
                    &[&(key)],
                ));
            }
            if raw["size"] == 0 && hash == "da39a3ee5e6b4b0d3255bfef95601890afd80709" {
                fs::create_dir_all(out.parent().unwrap()).map_err(err)?;
                fs::write(out, []).map_err(err)?;
                continue;
            }
            files.push((out, u, hash));
        }
        let n = AtomicUsize::new(0);
        std::thread::scope(|scope| -> R<()> {
            let lang = crate::i18n::current();
            let workers: Vec<_> = (0..5)
                .map(|_| {
                    scope.spawn(|| -> R<()> {
                        crate::i18n::set(lang);
                        while let Some((to, url, hash)) = files.get(n.fetch_add(1, Relaxed)) {
                            engine::fetch(url, to, hash)
                                .or_else(|_| engine::fetch(url, to, hash))?;
                        }
                        Ok(())
                    })
                })
                .collect();
            for t in workers {
                t.join()
                    .map_err(|_| crate::i18n::text("java_download_failed"))??
            }
            Ok(())
        })?;
        let bin = stage.join("bin/javaw.exe");
        if !bin.is_file() || major(&bin) != Some(v) {
            return Err(crate::i18n::render("cannot_verify_java_v", &[&(v)]));
        }
        fs::rename(&stage, &dir).map_err(err)?;
        Ok(dir.join("bin/javaw.exe"))
    })();
    if result.is_err() && stage.parent() == Some(target) && name(&stage).starts_with(".lumen-jre-")
    {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}
pub fn resolve(i: &Instance, doc: &Value) -> R<PathBuf> {
    let java = PathBuf::from(engine::java(i));
    let majors: Vec<_> = doc["compatibleJavaMajors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .collect();
    let Some(&v) = majors.first() else {
        return Ok(java);
    };
    if java.is_file() && major(&java).is_some_and(|x| majors.contains(&x)) {
        return Ok(java);
    }
    if engine::prefs(i)["java"]
        .as_str()
        .is_some_and(|x| !x.is_empty())
    {
        if major(&java).is_some() {
            return Err(crate::i18n::render(
                "minecraft_requires_java_v_clear_the",
                &[&(i.ver), &(v)],
            ));
        }
        return Ok(java);
    }
    let base = engine::home().join("runtimes");
    for dir in entries(&base)
        .into_iter()
        .chain(entries(&root().join("java")))
    {
        let path = dir.join("bin/javaw.exe");
        if !name(&dir).starts_with('.')
            && path.is_file()
            && major(&path).is_some_and(|x| majors.contains(&x))
        {
            return Ok(path);
        }
    }
    download(&base, v)
}
#[test]
#[ignore]
fn java_live() {
    let root = std::env::temp_dir().join(format!("lumen-java-test-{}", uuid::Uuid::new_v4()));
    for v in [8, 17] {
        let out = download(&root, v);
        if let Err(e) = out {
            let _ = fs::remove_dir_all(&root);
            panic!("{v}: {e}")
        }
        assert_eq!(major(&out.unwrap()), Some(v))
    }
    fs::remove_dir_all(root).unwrap();
}
