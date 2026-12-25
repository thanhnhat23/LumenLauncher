#[cfg(test)]
use crate::actions;
use crate::library::*;
use serde_json::{Value, json};
use std::{fs, io::Read, path::Path, time::Duration};
pub(crate) fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(15))
        .user_agent("LumenLauncher/0.6")
        .build()
}
pub(crate) fn read_json(req: ureq::Request) -> R<Value> {
    let r = req.call().map_err(|e| match e {
        ureq::Error::Status(n, _) => crate::i18n::render("http_n_check_api_permissions", &[&(n)]),
        _ => crate::i18n::text("cannot_connect_to_server").into(),
    })?;
    serde_json::from_reader(r.into_reader().take(16777216)).map_err(err)
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub fn curse(i: &Instance, kind: usize, q: &str, id: &str) -> R<Vec<Value>> {
    if kind == 1 && !id.is_empty() {
        return Err(crate::i18n::text("download_modpacks_from_curseforge").into());
    }
    let key = std::env::var("LUMEN_CURSEFORGE_API_KEY")
        .map_err(|_| crate::i18n::text("no_api_key_open_curseforge_and"))?;
    let class = ["6", "4471", "12", "6552"][kind];
    let route = if id.is_empty() {
        "mods/search".to_owned()
    } else {
        format!("mods/{}/files", id.parse::<u64>().map_err(err)?)
    };
    let mut req = agent()
        .get(&format!("https://api.curseforge.com/v1/{route}"))
        .set("x-api-key", &key)
        .query("gameVersion", &i.ver)
        .query("pageSize", "30");
    if kind == 0 {
        if let Some(code) = match i.loader.split_whitespace().next() {
            Some("Forge") => Some("1"),
            Some("LiteLoader") => Some("3"),
            Some("Fabric") => Some("4"),
            Some("Quilt") => Some("5"),
            Some("NeoForge") => Some("6"),
            _ => None,
        } {
            req = req.query("modLoaderType", code)
        }
    }
    if id.is_empty() {
        req = req
            .query("gameId", "432")
            .query("classId", class)
            .query("sortField", "2")
            .query("sortOrder", "desc");
        if !q.trim().is_empty() {
            req = req.query("searchFilter", q.trim())
        }
    }
    let doc = read_json(req)?;
    let mut out = vec![];
    for row in doc["data"]
        .as_array()
        .ok_or(crate::i18n::text("no_data_from_curseforge"))?
    {
        if id.is_empty() {
            out.push(json!({"project_id":row["id"].to_string(),"title":row["name"],"author":row["authors"][0]["name"],"description":row["summary"],"downloads":row["downloadCount"],"icon_url":row["logo"]["thumbnailUrl"],"gallery":row["screenshots"].as_array().into_iter().flatten().take(6).filter_map(|x|x["thumbnailUrl"].as_str()).collect::<Vec<_>>()}));
            continue;
        }
        if row["isAvailable"] == false
            || !row["gameVersions"]
                .as_array()
                .is_some_and(|vs| vs.iter().any(|v| v == &i.ver))
        {
            continue;
        }
        let Some(url) = row["downloadUrl"].as_str().filter(|u| cf_url(u)) else {
            continue;
        };
        let Some(hash) = row["hashes"]
            .as_array()
            .and_then(|a| a.iter().find(|x| x["algo"] == 1))
            .and_then(|x| x["value"].as_str())
        else {
            continue;
        };
        let deps: Vec<_> = row["dependencies"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|x| x["relationType"] == 3)
            .map(|x| x["modId"].to_string())
            .collect();
        out.push(json!({"filename":row["fileName"],"version":row["displayName"],"type":match row["releaseType"].as_u64(){Some(1)=>"Release",Some(2)=>"Beta",_=>"Alpha"},"url":url,"hashes":{"sha1":hash.to_ascii_lowercase()},"deps":deps}))
    }
    Ok(out)
}
pub fn cf_url(u: &str) -> bool {
    [
        "https://edge.forgecdn.net/files/",
        "https://mediafilez.forgecdn.net/files/",
        "https://media.forgecdn.net/files/",
    ]
    .iter()
    .any(|base| u.starts_with(base))
}
pub fn local(i: &Instance, kind: usize) -> R<String> {
    if kind == 1 {
        return Err(crate::i18n::text("import_prism_zip_or_mrpack_in").into());
    }
    let ext = if kind == 0 { "jar" } else { "zip" };
    let Some(src) = rfd::FileDialog::new().add_filter(ext, &[ext]).pick_file() else {
        return Ok(String::new());
    };
    idle()?;
    let filename = name(&src);
    if src.extension().and_then(|s| s.to_str()) != Some(ext)
        || !src.is_file()
        || src.metadata().map_err(err)?.len() > 536870912
    {
        return Err(crate::i18n::text("invalid_file_or_over_512_mib").into());
    }
    let mut zip = zip::ZipArchive::new(fs::File::open(&src).map_err(err)?).map_err(err)?;
    if kind == 0 {
        let id = compatible_mod(&src, &i.loader)?;
        if scan(&i.game).iter().any(|m| m.active && m.id == id) {
            return Err(crate::i18n::render("duplicate_id_id", &[&(id)]));
        }
    } else if (kind == 2 && zip.by_name("pack.mcmeta").is_err())
        || (kind == 3 && !zip.file_names().any(|v| v.starts_with("shaders/")))
    {
        return Err(crate::i18n::text("invalid_pack_structure").into());
    }
    let dir = i
        .game
        .join(["mods", "", "resourcepacks", "shaderpacks"][kind]);
    fs::create_dir_all(&dir).map_err(err)?;
    let dest = dir.join(&filename);
    let mut file = fs::File::create_new(&dest).map_err(err)?;
    if let Err(e) = std::io::copy(&mut fs::File::open(src).map_err(err)?, &mut file) {
        drop(file);
        let _ = fs::remove_file(dest);
        return Err(err(e));
    }
    Ok(crate::i18n::render("added_filename", &[&(filename)]))
}
pub fn pack(dir: &Path, file: &str) -> R<String> {
    idle()?;
    let src = crate::child(dir, file)?;
    let next = if let Some(n) = file.strip_suffix(".zip.disabled") {
        format!("{n}.zip")
    } else if file.ends_with(".zip") {
        format!("{file}.disabled")
    } else {
        return Err(crate::i18n::text("zip_only").into());
    };
    if !src.is_file() || dir.join(&next).exists() {
        return Err(crate::i18n::text("filename_exists_or_pack_invalid").into());
    }
    fs::rename(src, dir.join(next)).map_err(err)?;
    Ok(crate::i18n::text("pack_status_changed_check_selection_in").into())
}
pub fn skin(i: &Instance, index: usize, url: &str) -> R<String> {
    let profiles = crate::offline::load();
    let user = profiles
        .get(index)
        .ok_or(crate::i18n::text("choose_an_offline_profile"))?;
    let data = if url.is_empty() {
        let Some(p) = rfd::FileDialog::new()
            .add_filter("PNG", &["png"])
            .pick_file()
        else {
            return Ok(String::new());
        };
        if !p.is_file() || p.metadata().map_err(err)?.len() > 1048576 {
            return Err(crate::i18n::text("png_up_to_1_mib").into());
        }
        fs::read(p).map_err(err)?
    } else {
        if !url.starts_with("https://") || url.len() > 2048 {
            return Err(crate::i18n::text("use_a_direct_https_link_to").into());
        }
        let http = ureq::AgentBuilder::new()
            .redirects(0)
            .timeout(Duration::from_secs(12))
            .resolver(|netloc: &str| {
                use std::net::ToSocketAddrs;
                let public: Vec<_> = netloc
                    .to_socket_addrs()?
                    .filter(|a| match a.ip() {
                        std::net::IpAddr::V4(v) => {
                            a.port() == 443
                                && !v.is_private()
                                && !v.is_loopback()
                                && !v.is_link_local()
                                && !v.is_multicast()
                                && !v.is_unspecified()
                                && !v.is_broadcast()
                                && v.octets()[0] != 0
                                && !(v.octets()[0] == 100 && (64..128).contains(&v.octets()[1]))
                        }
                        _ => false,
                    })
                    .collect();
                if public.is_empty() {
                    return Err(std::io::ErrorKind::PermissionDenied.into());
                }
                Ok(public)
            })
            .build();
        let mut data = vec![];
        http.get(url)
            .call()
            .map_err(|_| crate::i18n::text("png_download_failed_choose_a_local"))?
            .into_reader()
            .take(1048577)
            .read_to_end(&mut data)
            .map_err(err)?;
        data
    };
    idle()?;
    save_skin(&i.game, &user.name, &data)
}
fn save_skin(game: &Path, user: &str, data: &[u8]) -> R<String> {
    if data.len() > 1048576
        || data.len() < 24
        || data[16..20] != 64u32.to_be_bytes()
        || (data[20..24] != 32u32.to_be_bytes() && data[20..24] != 64u32.to_be_bytes())
    {
        return Err(crate::i18n::text("use_a_64_64_or_64").into());
    }
    let img = image::load_from_memory_with_format(data, image::ImageFormat::Png).map_err(err)?;
    let dir = game.join("config/offlineskins");
    fs::create_dir_all(&dir).map_err(err)?;
    let path = dir.join(format!("{user}.png"));
    let tmp = dir.join(format!("{user}.part"));
    img.save_with_format(&tmp, image::ImageFormat::Png)
        .map_err(err)?;
    if path.exists() {
        fs::copy(&path, path.with_extension("png.bak")).map_err(err)?;
    }
    fs::rename(tmp, path).map_err(err)?;
    Ok(crate::i18n::render(
        "saved_user_png_run_offlineskins_list",
        &[&(user)],
    ))
}
#[test]
fn skin_rejects_bad_image() {
    assert!(save_skin(Path::new("."), "player", &[0; 24]).is_err());
    assert!(!cf_url("https://edge.forgecdn.net.example.org/files/a.jar"))
}

#[test]
fn skin_roundtrip() {
    let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::new(64, 64)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    save_skin(&dir, "Player", png.get_ref()).unwrap();
    save_skin(&dir, "Player", png.get_ref()).unwrap();
    assert!(dir.join("config/offlineskins/Player.png.bak").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore]
fn offline_skin_download_smoke() {
    let base = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let i = Instance {
        game: base.clone(),
        ver: "26.2".into(),
        loader: "Fabric 0.20.1".into(),
        ..Default::default()
    };
    let rows = actions::releases(&i, 0, "dUHrybXD").unwrap();
    let v = rows
        .iter()
        .find(|v| v["url"].as_str().is_some_and(|s| s.contains("/riGLfNTT/")))
        .unwrap();
    actions::install(&i, 0, v).unwrap();
    let mods = scan(&base);
    assert_eq!(mods[0].id, "offline-skins");
    assert!(actions::install(&i, 0, v).is_err());
    fs::remove_dir_all(base).unwrap();
}
