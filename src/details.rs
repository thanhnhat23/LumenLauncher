use crate::{
    actions,
    content::{agent, read_json},
    library::R,
};
use serde_json::{Value, json};
use std::path::Path;
pub fn identify(path: &Path) -> R<Value> {
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !path.is_file()
        || !matches!(
            name.trim_end_matches(".disabled").rsplit('.').next(),
            Some("jar" | "zip" | "mrpack")
        )
    {
        return Err(crate::i18n::text("look_up_jar_zip_or_mrpack").into());
    }
    let hash = actions::sha512(path)?;
    let d = actions::api(
        &format!("version_file/{hash}"),
        &[("algorithm", "sha512".into())],
    )
    .map_err(|_| crate::i18n::text("no_modrinth_match_check_network_or"))?;
    Ok(d["project_id"].clone())
}
pub fn project(source: &str, id: &str) -> R<Value> {
    if id.is_empty() || id.len() > 90 || !id.bytes().all(|v| v.is_ascii_alphanumeric()) {
        return Err(crate::i18n::text("invalid_project_id").into());
    }
    if source == "curse" {
        let id = id.parse::<u64>().map_err(crate::err)?;
        let key = std::env::var("LUMEN_CURSEFORGE_API_KEY")
            .map_err(|_| crate::i18n::text("missing_curseforge_key"))?;
        let fetch = |path: &str| {
            read_json(
                agent()
                    .get(&format!("https://api.curseforge.com/v1/mods/{id}{path}"))
                    .set("x-api-key", &key),
            )
        };
        let d = &fetch("")?["data"];
        let body = fetch("/description").unwrap_or_default();
        let gallery:Vec<_>=d["screenshots"].as_array().into_iter().flatten().take(60).map(|x|json!({"url":x["url"],"thumb":x["thumbnailUrl"],"title":x["title"],"caption":x["description"]})).collect();
        let names = |k: &str| {
            d[k].as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| x["name"].as_str())
                .collect::<Vec<_>>()
        };
        let mut games = Vec::new();
        for v in d["latestFilesIndexes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x["gameVersion"].as_str())
        {
            if !games.contains(&v) {
                games.push(v)
            }
        }
        return Ok(
            json!({"id":id.to_string(),"title":d["name"],"summary":d["summary"],"body":body["data"],"icon":d["logo"]["url"],"downloads":d["downloadCount"],"authors":names("authors"),"categories":names("categories"),"games":games,"gallery":gallery,"created":d["dateCreated"],"updated":d["dateModified"],"license":d["license"]["name"].as_str().or(d["license"].as_str())}),
        );
    }
    if source != "modrinth" {
        return Err(crate::i18n::text("invalid_source").into());
    }
    let d = actions::api(&format!("project/{id}"), &[])?;
    let team = actions::api(&format!("project/{id}/members"), &[]).unwrap_or_default();
    let authors: Vec<_> = team
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x["user"]["username"].as_str())
        .take(40)
        .collect();
    let gallery:Vec<_>=d["gallery"].as_array().into_iter().flatten().take(60).map(|x|json!({"url":x["url"],"thumb":x["url"],"title":x["title"],"caption":x["description"]})).collect();
    Ok(
        json!({"id":d["id"],"title":d["title"],"summary":d["description"],"body":d["body"],"icon":d["icon_url"],"downloads":d["downloads"],"authors":authors,"categories":d["categories"],"games":d["game_versions"],"loaders":d["loaders"],"gallery":gallery,"created":d["published"],"updated":d["updated"],"license":d["license"]["name"],"licenseId":d["license"]["id"],"licenseUrl":d["license"]["url"],"client":d["client_side"],"server":d["server_side"],"followers":d["followers"]}),
    )
}
#[test]
#[ignore]
fn public_details() {
    for id in ["AANobbMI", "YL57xq9U"] {
        let d = project("modrinth", id).unwrap();
        assert_eq!(d["id"], id);
        assert!(d["body"].is_string());
        assert!(d["authors"].as_array().is_some_and(|a| !a.is_empty()));
        assert!(d["licenseId"].is_string());
    }
    assert!(project("modrinth", "../a").is_err());
}
