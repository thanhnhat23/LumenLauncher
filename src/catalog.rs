use crate::{
    content::{agent, read_json},
    engine::home,
    library::*,
};
use serde_json::{Value, json};
use std::{fs, sync::Mutex};
pub const LOADERS: [(&str, &str, &str); 5] = [
    ("Fabric", "net.fabricmc.fabric-loader", "fabric-loader"),
    ("Quilt", "org.quiltmc.quilt-loader", "quilt-loader"),
    ("Forge", "net.minecraftforge", "forge"),
    ("NeoForge", "net.neoforged", "neoforge"),
    ("LiteLoader", "com.mumfrey.liteloader", "liteloader"),
];
const MC: &str = "net.minecraft";
const INTER: &str = "net.fabricmc.intermediary";
fn index(uid: &str, force: bool) -> R<(Value, bool)> {
    static LOCK: Mutex<()> = Mutex::new(());
    let _hold = LOCK.lock().map_err(|_| crate::i18n::text("catalog_busy"))?;
    let dir = home().join("catalog");
    let path = dir.join(format!("{uid}.json"));
    let cached = || serde_json::from_str::<Value>(&read(&path)).ok();
    if !force
        && path
            .metadata()
            .and_then(|v| v.modified())
            .is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() < 3600))
    {
        if let Some(v) = cached() {
            return Ok((v, false));
        }
    }
    let response = read_json(agent().get(&format!(
        "https://meta.prismlauncher.org/v1/{uid}/index.json"
    )));
    if let Ok(v) = response.as_ref() {
        if v["versions"].as_array().is_some_and(|a| !a.is_empty()) {
            fs::create_dir_all(&dir).map_err(crate::err)?;
            let tmp = path.with_extension("tmp");
            fs::write(&tmp, v.to_string()).map_err(crate::err)?;
            fs::rename(tmp, path).map_err(crate::err)?;
            return Ok((response.unwrap(), false));
        }
    }
    cached()
        .or_else(|| {
            serde_json::from_str(&read(&root().join("meta").join(uid).join("index.json"))).ok()
        })
        .map(|v| (v, true))
        .ok_or_else(|| crate::i18n::render("cannot_load_uid_check_your_connection", &[&(uid)]))
}
fn rows(v: &Value) -> Vec<&Value> {
    let mut list: Vec<_> = v["versions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|x| x["version"].as_str().is_some_and(|s| !s.is_empty()))
        .collect();
    list.sort_by(|a, b| b["releaseTime"].as_str().cmp(&a["releaseTime"].as_str()));
    let mut seen = std::collections::HashSet::new();
    list.retain(|x| seen.insert(x["version"].as_str().unwrap()));
    list
}
pub fn games(force: bool) -> R<Value> {
    let (doc, offline) = index(MC, force)?;
    let mut dates = json!({});
    let mut groups =
        json!({"release":[],"snapshot":[],"experiment":[],"old_beta":[],"old_alpha":[]});
    for row in rows(&doc) {
        let kind = match row["type"].as_str() {
            Some("old_snapshot") => "snapshot",
            Some(t) => t,
            None => continue,
        };
        if let Some(group) = groups[kind].as_array_mut() {
            if let (Some(k), Some(day)) = (
                row["version"].as_str(),
                row["releaseTime"].as_str().and_then(|v| v.get(..10)),
            ) {
                dates[k] = json!(day)
            }
            group.push(row["version"].clone())
        }
    }
    Ok(json!({"groups":groups,"offline":offline,"dates":dates}))
}
fn matches_mc(row: &Value, mc: &str) -> bool {
    row["requires"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|dep| dep["uid"] == MC && dep["equals"] == mc)
}
fn choices(doc: &Value, mc: &str, mapped: bool) -> Vec<Value> {
    let mut found:Vec<_>=rows(doc).into_iter().filter(|v|mapped||matches_mc(v,mc)).map(|v|json!({"version":v["version"],"recommended":v["recommended"]==true,"kind":v["type"]})).collect();
    found.sort_by_key(|v| {
        (
            v["recommended"] != true,
            matches!(v["kind"].as_str(), Some("beta" | "alpha")),
        )
    });
    found
}
pub fn loaders(label: &str, mc: &str, force: bool) -> R<Value> {
    let (_, uid, _) = LOADERS
        .iter()
        .find(|x| x.0 == label)
        .ok_or(crate::i18n::text("invalid_loader"))?;
    let mapped = matches!(label, "Fabric" | "Quilt");
    let mut stale = false;
    if mapped {
        let (map, off) = index(INTER, force)?;
        stale = off;
        if !rows(&map)
            .iter()
            .any(|r| r["version"] == mc && matches_mc(r, mc))
        {
            return Ok(json!({"items":[],"offline":off}));
        }
    }
    let (doc, offline) = index(uid, force)?;
    Ok(json!({"items":choices(&doc,mc,mapped),"offline":offline||stale}))
}
pub fn parts(mc: &str, label: &str, version: &str) -> R<Vec<Value>> {
    let mut parts = vec![json!({"uid":MC,"version":mc,"important":true})];
    if label != "Vanilla" {
        let (_, uid, _) = LOADERS
            .iter()
            .find(|x| x.0 == label)
            .ok_or(crate::i18n::text("invalid_loader"))?;
        if !loaders(label, mc, false)?["items"]
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v["version"] == version))
        {
            return Err(crate::i18n::render(
                "label_version_does_not_match_minecraft",
                &[&(label), &(version), &(mc)],
            ));
        }
        parts.push(json!({"uid":uid,"version":version}))
    }
    Ok(parts)
}
#[test]
fn filter_by_game() {
    let doc = json!({"versions":[{"version":"a","requires":[{"uid":MC,"equals":"1.21.1"}]},{"version":"b","requires":[{"uid":MC,"equals":"26.2"}]}]});
    let v = choices(&doc, "26.2", false);
    assert_eq!(v.len(), 1);
    assert_eq!(v[0]["version"], "b");
    assert!(parts("26.2", "Unknown", "bad").is_err());
}
#[test]
#[ignore]
fn prism_online() {
    let v = games(true).unwrap();
    for t in ["release", "snapshot", "experiment", "old_beta", "old_alpha"] {
        assert!(!v["groups"][t].as_array().unwrap().is_empty())
    }
    for (label, _, _) in LOADERS {
        let mc = if label == "LiteLoader" {
            "1.12.2"
        } else {
            "26.2"
        };
        let l = loaders(label, mc, true).unwrap();
        let ver = l["items"][0]["version"].as_str().expect(label);
        assert_eq!(parts(mc, label, ver).unwrap()[1]["version"], ver)
    }
}
