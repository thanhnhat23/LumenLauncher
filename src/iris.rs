use crate::library::*;
use serde_json::{Value, json};
use std::{fs, path::Path};
fn value<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let mut it = s
        .lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(k, _)| *k == key);
    let v = it.next()?.1;
    if it.next().is_none() { Some(v) } else { None }
}
pub fn status(game: &Path) -> Value {
    let s = read(&game.join("config/iris.properties"));
    json!({"pack":value(&s,"shaderPack"),"active":value(&s,"enableShaders").and_then(|v|v.parse::<bool>().ok())})
}
fn changed(s: &str, enabled: bool) -> R<String> {
    let old = value(s, "enableShaders")
        .filter(|x| matches!(*x, "true" | "false"))
        .ok_or(crate::i18n::text("cannot_read_iris_status"))?;
    if old == enabled.to_string() {
        return Err(crate::i18n::text("iris_status_changed_refresh").into());
    }
    Ok(s.split_inclusive('\n')
        .map(|line| {
            if line.starts_with("enableShaders=") {
                line.replacen(old, &enabled.to_string(), 1)
            } else {
                line.to_owned()
            }
        })
        .collect())
}
pub fn toggle(game: &Path, enabled: bool) -> R<String> {
    idle()?;
    let path = game.join("config/iris.properties");
    let err = |e: std::io::Error| e.to_string();
    let s = fs::read_to_string(&path).map_err(err)?;
    let next = changed(&s, enabled)?;
    let folder = game.join("lumen-backups");
    fs::create_dir_all(&folder).map_err(err)?;
    let tmp = folder.join(format!("iris-{}.tmp", uuid::Uuid::new_v4()));
    fs::write(&tmp, next).map_err(err)?;
    fs::write(folder.join("iris.properties.bak"), s).map_err(err)?;
    fs::rename(tmp, path).map_err(err)?;
    Ok(if enabled {
        crate::i18n::text("iris_shaders_enabled")
    } else {
        crate::i18n::text("iris_shaders_disabled")
    }
    .into())
}
#[test]
fn iris_preserves_selected_pack() {
    let a = "shaderPack=test.zip\r\nenableShaders=true\r\nother=true";
    let b = changed(a, false).unwrap();
    assert!(b.contains("enableShaders=false"));
    assert_eq!(changed(&b, true).unwrap(), a);
    assert!(changed(&(a.to_owned() + "\nenableShaders=true"), false).is_err())
}
