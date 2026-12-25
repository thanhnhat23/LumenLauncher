#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod actions;
mod catalog;
mod content;
mod details;
mod engine;
mod i18n;
mod iris;
mod jvm;
mod library;
mod login;
mod offline;
mod packs;
mod runtime;
mod workspace;
use base64::Engine;
use library::*;
use serde_json::{Value, json};
use std::{
    fs,
    io::{Cursor, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::Mutex,
};

fn png(image: &image::RgbaImage) -> Option<String> {
    let mut buf = Cursor::new(Vec::new());
    image.write_to(&mut buf, image::ImageFormat::Png).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(buf.into_inner())
    ))
}
fn thumbnail(path: &Path) -> Option<String> {
    if path.metadata().ok()?.len() > 24_000_000 {
        return None;
    }
    let mut dec = image::ImageReader::open(path).ok()?;
    let mut lim = image::Limits::default();
    lim.max_image_width = Some(8192);
    lim.max_image_height = Some(8192);
    lim.max_alloc = Some(128 * 1024 * 1024);
    dec.limits(lim);
    png(&dec.decode().ok()?.thumbnail(320, 180).to_rgba8())
}
fn listing() -> Value {
    let profiles = offline::load();
    json!({"profiles":profiles.iter().map(|p|&p.name).collect::<Vec<_>>(),
 "instances":discover(&root()).iter().map(|i|{
 let prefs=engine::prefs(i);let info=workspace::load(i);
 json!({"last":i.last,"pin":info["pin"],"group":info["group"],"id":i.id,"source":packs::origin(i),"name":i.title,"gc":prefs["gc"],"adaptive":prefs["adaptive"]==true,"gcLog":prefs["gcLog"]==true,"compact":prefs["compact"]==true,"autoJava":prefs["java"].as_str().unwrap_or("").is_empty(),"version":i.ver,"loader":i.loader,"seconds":i.time,"ram":engine::memory(i),"java":engine::java(i),"width":prefs["width"].as_u64().unwrap_or(1280),"height":prefs["height"].as_u64().unwrap_or(720)})
 }).collect::<Vec<_>>(),"archived":entries(&actions::archived()).iter().filter(|p|p.join("instance.cfg").is_file()).map(|p|name(p)).collect::<Vec<_>>()})
}
fn mods(i: &Instance) -> Value {
    Value::Array(scan(&i.game).iter().map(|m|json!({"title":m.title,"file":name(&m.file),"id":m.id,"version":m.ver,"active":m.active,"warning":m.warning,"deps":m.deps,"icon":m.icon})).collect())
}
fn child(parent: &Path, n: &str) -> R<PathBuf> {
    let p = entries(parent)
        .into_iter()
        .find(|p| name(p) == n)
        .ok_or(crate::i18n::text("item_no_longer_exists_refresh"))?;
    if !p
        .canonicalize()
        .map_err(err)?
        .starts_with(parent.canonicalize().map_err(err)?)
    {
        return Err(crate::i18n::text("path_outside_folder").into());
    }
    Ok(p)
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn console(i: &Instance) -> String {
    let Ok(mut f) = fs::File::open(engine::home().join("logs").join(format!("{}.log", i.id)))
    else {
        return String::new();
    };
    let _ = f.seek(SeekFrom::Start(
        f.metadata()
            .map(|m| m.len().saturating_sub(20000))
            .unwrap_or(0),
    ));
    let mut data = Vec::new();
    let _ = f.take(20000).read_to_end(&mut data);
    String::from_utf8_lossy(&data)
        .lines()
        .filter(|l| {
            ![
                "token",
                "session",
                "authorization",
                "password",
                "uuid",
                "http",
                "username",
            ]
            .iter()
            .any(|s| l.to_lowercase().contains(s))
        })
        .map(|l| l.chars().take(350).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
static WRITE: Mutex<()> = Mutex::new(());
static CATALOG: Mutex<Vec<(String, usize, Value)>> = Mutex::new(Vec::new());
fn dispatch(op: &str, id: &str, a: &Value) -> R<Value> {
    let _lock = if matches!(
        op,
        "play"
            | "save"
            | "check"
            | "probeJava"
            | "install"
            | "meter"
            | "update"
            | "archive"
            | "restore"
            | "import"
            | "installPack"
            | "export"
            | "create"
            | "optimize"
            | "toggle"
            | "duplicate"
            | "template"
            | "world"
            | "profile"
            | "newOffline"
            | "skin"
            | "skinMod"
            | "pack"
            | "iris"
            | "local"
            | "store"
            | "version"
    ) {
        Some(
            WRITE
                .try_lock()
                .map_err(|_| crate::i18n::text("task_in_progress"))?,
        )
    } else {
        None
    };
    let s = |k: &str| a[k].as_str().unwrap_or("");
    let n = |k: &str| a[k].as_u64().unwrap_or(0) as usize;
    let file = s("file");
    let kind = n("kind");
    if kind > 3 {
        return Err(crate::i18n::text("invalid_type").into());
    }
    let msg = |result: R<String>| result.map(Value::String);
    match op {
        "list" => return Ok(listing()),
        "running" => return workspace::running(None),
        "pickArchive" => {
            return Ok(json!(
                rfd::FileDialog::new()
                    .add_filter("Prism ZIP / Modrinth", &["zip", "mrpack"])
                    .pick_file()
                    .map(|v| v.to_string_lossy().to_string())
            ));
        }
        "instancesFolder" => return msg(open(&library_dir())),
        "providers" => {
            let url = match s("site") {
                "Modrinth" => "https://modrinth.com/modpacks",
                "CurseForge" => "https://www.curseforge.com/minecraft/modpacks",
                _ => return Err(crate::i18n::text("invalid_source").into()),
            };
            std::process::Command::new("explorer.exe")
                .arg(url)
                .spawn()
                .map_err(err)?;
            return Ok(Value::Null);
        }
        "versions" => return catalog::games(a["force"] == true),
        "loaders" => return catalog::loaders(s("loader"), s("version"), a["force"] == true),
        "newOffline" => return msg(offline::create(s("name"))),
        "msStart" => return login::begin(s("client")),
        "msPoll" => return login::poll(),
        "msLogout" => {
            login::logout();
            return Ok(Value::Null);
        }
        "cfReady" => {
            return Ok(json!(
                std::env::var("LUMEN_CURSEFORGE_API_KEY").is_ok_and(|s| !s.trim().is_empty())
            ));
        }
        "browser" => {
            let url = match s("site") {
                "login" => "https://microsoft.com/devicelogin".to_owned(),
                "curse" => format!(
                    "https://www.curseforge.com/minecraft/{}",
                    ["mc-mods", "modpacks", "texture-packs", "shaders"][kind]
                ),
                "cfid" => format!(
                    "https://www.curseforge.com/projects/{}",
                    s("project").parse::<u64>().map_err(err)?
                ),
                _ => return Err(crate::i18n::text("invalid_page").into()),
            };
            std::process::Command::new("explorer.exe")
                .arg(url)
                .spawn()
                .map_err(err)?;
            return Ok(Value::Null);
        }
        "projectDetails" => return details::project(s("source"), s("project")),
        "packSearch" => return packs::search(s("site"), s("q")),
        "packVersions" => return packs::versions(s("site"), s("pack")),
        "packPreview" => return packs::preview(s("site"), s("pack"), s("release")),
        "packProgress" => return Ok(packs::progress(a["cancel"] == true)),
        "create" | "import" | "installPack" => {
            let instance_id = if op == "installPack" {
                packs::install(s("site"), s("pack"), s("release"), s("name").trim())?
            } else if op == "create" {
                actions::create(s("name").trim(), s("version"), s("loader"), s("build"))?
            } else {
                actions::import(file.trim().trim_matches('"'))?
            };
            let out = crate::i18n::render("added", &[&(instance_id)]);
            if !s("group").trim().is_empty() {
                if let Some(inst) = discover(&root()).iter().find(|x| x.id == instance_id) {
                    if let Err(e) = workspace::save(inst, "group", &json!(s("group").trim())) {
                        return Ok(json!(crate::i18n::render(
                            "out_cannot_save_group_e",
                            &[&(out), &(e)]
                        )));
                    }
                }
            }
            return Ok(json!(out));
        }
        "restore" => {
            return msg(actions::move_instance(
                &child(&actions::archived(), file)?,
                true,
            ));
        }
        "vault" => {
            fs::create_dir_all(actions::vault()).map_err(err)?;
            return msg(open(&actions::vault()));
        }
        "profile" => {
            return msg(offline::save(
                offline::load()
                    .get(n("index"))
                    .ok_or(crate::i18n::text("missing_profile"))?,
            ));
        }
        "web" => {
            let project = s("project");
            if project.is_empty() || !project.chars().all(|c| c.is_ascii_alphanumeric()) {
                return Err(crate::i18n::text("invalid_id").into());
            }
            std::process::Command::new("explorer.exe")
                .arg(format!("https://modrinth.com/project/{project}"))
                .spawn()
                .map_err(err)?;
            return Ok(Value::Null);
        }
        _ => {}
    }
    let i = discover(&root())
        .into_iter()
        .find(|x| x.id == id)
        .ok_or(crate::i18n::text("instance_not_found"))?;
    let dir = match s("dir") {
        "mods" | "saves" | "resourcepacks" | "screenshots" | "shaderpacks" | "crash-reports" => {
            i.game.join(s("dir"))
        }
        "logs" => engine::home().join("logs"),
        "" => i.game.clone(),
        _ => return Err(crate::i18n::text("invalid_folder").into()),
    };
    match op{
 "mods"=>Ok(mods(&i)),
"probeJava"=>msg(jvm::check(&i)),
"gcHistory"=>jvm::history(&i),
 "version"=>workspace::replace_version(&i,s("version"),s("loader"),s("build"),a["restore"]==true),
 "shareLog" if a["confirmed"]==true=>workspace::share(s("body")),
 "dashboard"=>Ok(workspace::dashboard(&i)),
 "workspace"=>Ok(workspace::load(&i)),
 "store"=>workspace::save(&i,s("key"),&a["value"]),
 "servers"=>workspace::servers(&i),
 "logList"=>Ok(workspace::logs(&i)),
 "logTail"=>workspace::tail(&i,file),
 "logFolder"=>msg(open(&i.game.join("logs"))),
 "stop"=>workspace::running(Some(id)),
 "shortcut"=>workspace::shortcut(&i),
 "local"=>msg(content::local(&i,kind)),
 "pack" if matches!(s("dir"),"resourcepacks"|"shaderpacks")=>msg(content::pack(&dir,file)),
 "skin"=>msg(content::skin(&i,n("index"),s("url"))),
 "skinMod" if i.ver=="26.2"&&i.loader.starts_with("Fabric")=>{
 let mods=scan(&i.game);
 if !mods.iter().any(|m|m.active&&m.id=="fabric-api"){return Err(crate::i18n::text("enable_fabric_api_0_152_0").into())}
 let v=actions::releases(&i,0,"dUHrybXD")?.into_iter().find(|v|v["url"].as_str().is_some_and(|s|s.contains("/riGLfNTT/"))).ok_or(crate::i18n::text("offlineskins_for_26_2_not_found"))?;
 msg(actions::install(&i,0,&v))},
 "files"=>Ok(Value::Array(entries(&dir).iter().rev().filter(|p|!name(p).ends_with(".part")).map(|p|json!({"name":name(p),"folder":p.is_dir(),"world":p.join("level.dat").is_file()})).collect())),
 "thumb"=>Ok(json!(thumbnail(&child(&i.game.join("screenshots"),file)?))),
 "folder"=>msg(open(&dir)),
 "view"=>{let p=child(&dir,file)?;msg(if p.is_dir(){open(&p)}else{actions::view(&p)})},
 "world"=>msg(actions::backup_world(&child(&i.game.join("saves"),file)?)),
 "export"|"duplicate"|"template"=>msg(actions::export(&i,op!="export",op=="template")),
 "archive"=>msg(actions::move_instance(i.game.parent().ok_or(crate::i18n::text("missing_folder"))?,false)),
 "play"=>{let online=if a["online"]==true{Some(login::current()?)}else{None};let profiles=offline::load();let profile=online.as_ref().map(|x|&x.0).or_else(||profiles.get(n("index")));if profile.is_none()&&a["demo"]!=true{return Err(crate::i18n::text("choose_an_offline_profile_before_playing").into())}
 if s("server").starts_with('-')||s("server").chars().any(char::is_whitespace){return Err(crate::i18n::text("invalid_server_address").into())}
 let world=s("world");if !world.is_empty()&&(!child(&i.game.join("saves"),world)?.join("level.dat").is_file()||world.starts_with('-')||profile.is_none()){return Err(crate::i18n::text("cannot_open_this_world").into())}
 if workspace::running(None)?.is_string(){return Err(crate::i18n::text("minecraft_is_running").into())}
 msg(engine::run(&i,profile,if world.is_empty(){s("server")}else{world},if world.is_empty(){"play"}else{"world"},online.as_ref().map(|x|x.1.as_str())))},
 "check"=>msg(engine::run(&i,None,"","check",None)),
 "save"=>{
 let java=Path::new(s("java"));
 if !s("java").is_empty()&&(!java.is_absolute()||!java.is_file()||!matches!(name(java).to_ascii_lowercase().as_str(),"javaw.exe"|"java.exe")){return Err(crate::i18n::text("choose_javaw_exe_or_java_exe").into())}
 if s("name").trim().is_empty()||!(1024..=32768).contains(&n("ram"))||!(640..=7680).contains(&n("width"))||!(360..=4320).contains(&n("height")){return Err(crate::i18n::text("check_name_ram_and_resolution").into())}
 let path=engine::settings(&i);let tmp=path.with_extension("json.part");
 fs::write(&tmp,json!({"name":s("name").trim(),"java":java,"gc":s("gc"),"adaptive":a["adaptive"]==true,"gcLog":a["gcLog"]==true,"compact":a["compact"]==true,"ram":n("ram"),"width":n("width"),"height":n("height")}).to_string()).map_err(err)?;
 fs::rename(tmp,path).map_err(err)?;Ok(json!(crate::i18n::text("settings_saved")))},
 "diagnostics"=>Ok(json!({"alerts":alerts(&i.game),"log":console(&i)})),
 "iris"=>msg(iris::toggle(&i.game,a["enabled"].as_bool().ok_or(crate::i18n::text("missing_status"))?)), "performance"=>Ok(json!({"iris":iris::status(&i.game),"current":values(&read(&i.game.join("options.txt"))),"profiles":PROFILES,"stats":read(&i.game.join("lumen-frames.txt")).chars().take(160).collect::<String>()})),
 "optimize" if n("profile")<=2=>msg(optimize(&i.game,n("profile"))),
 "meter"=>msg(install_meter(&i)),
 "identify" if matches!(s("dir"),"mods"|"resourcepacks"|"shaderpacks")=>details::identify(&child(&dir,file)?),
 "sha"=>msg(digest(&child(&i.game.join("mods"),file)?)),
 "toggle"=>msg(toggle(&scan(&i.game).into_iter().find(|m|name(&m.file)==file).ok_or(crate::i18n::text("mod_changed"))?)),
 "search" if s("source")=="curse"=>Ok(Value::Array(content::curse(&i,kind,s("query"),"")?)),
 "search"=>Ok(Value::Array(actions::search(&i,kind,s("query"))?)),
 "releases"|"updates"=>{
 let files=if op=="updates"{actions::updates(&i,&scan(&i.game))?}else if s("source")=="curse" && !s("project").is_empty(){content::curse(&i,kind,"",s("project"))?}else{actions::releases(&i,kind,s("project"))?};
 let mut cache=CATALOG.lock().map_err(err)?;cache.clear();for f in &files{cache.push((i.id.clone(),kind,f.clone()))}Ok(Value::Array(files))},
 "install"|"update"=>{
 let f=CATALOG.lock().map_err(err)?.iter().find(|(key,k,v)|key==id&&*k==kind&&!s("hash").is_empty()&&(v["hashes"]["sha512"]==s("hash")||v["hashes"]["sha1"]==s("hash"))&&v.get("old").is_some()==(op=="update")).map(|x|x.2.clone()).ok_or(crate::i18n::text("refresh_the_version_list"))?;
 msg(if op=="update"{actions::upgrade(&i,&f)}else{actions::install(&i,kind,&f)})},
 _=>Err(crate::i18n::text("unsupported_action").into())
 }
}
#[tauri::command]
async fn request(op: String, id: String, args: Value, locale: Option<String>) -> R<Value> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::i18n::set(locale.as_deref().unwrap_or("en"));
        dispatch(&op, &id, &args)
    })
    .await
    .map_err(err)?
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--check") => {
            let mut report = format!("Offline profiles={}\n", offline::load().len());
            for i in discover(&root()) {
                let a = scan(&i.game);
                report += &format!(
                    "{} {} {} active={} errors={} options={:?}\n",
                    i.id,
                    i.ver,
                    i.loader,
                    a.iter().filter(|m| m.active).count(),
                    a.iter().filter(|m| !m.warning.is_empty()).count(),
                    values(&read(&i.game.join("options.txt")))
                );
            }
            fs::write("check.txt", report).unwrap();
            return;
        }
        Some("--play") => {
            if dispatch(
                "play",
                args.get(2).map(String::as_str).unwrap_or(""),
                &json!({"demo":true}),
            )
            .is_err()
            {
                std::process::exit(3)
            }
            return;
        }
        _ => {}
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![request])
        .run(tauri::generate_context!())
        .expect("Lumen");
}
