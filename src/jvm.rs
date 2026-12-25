use crate::{engine, err, library::*, runtime};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufRead, BufReader},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn flags(major: u64, p: &Value) -> R<Vec<String>> {
    let mut args = vec![];
    match p["gc"].as_str().unwrap_or("auto") {
        "G1" if major >= 8 => args.push("-XX:+UseG1GC".into()),
        "ZGC" if major >= 17 => args.push("-XX:+UseZGC".into()),
        "auto" | "" => (),
        _ => {
            return Err(
                "GC không tương thích. Chọn Tự động hoặc dùng Java phù hợp (ZGC từ Java 17)."
                    .into(),
            );
        }
    }
    if p["compact"] == true {
        if major < 25 {
            return Err(
                "Header gọn cần Java 25 trở lên. Hãy tắt trong Cài đặt cho bản game cũ.".into(),
            );
        }
        args.push("-XX:+UseCompactObjectHeaders".into());
    }
    if p["gcLog"] == true && major < 9 {
        return Err("Nhật ký GC cần Java 9 trở lên. Hãy tắt ghi GC cho bản game này.".into());
    }
    Ok(args)
}
fn log_arg(path: &Path) -> String {
    format!(
        "-Xlog:gc,gc+phases=info:file={}:uptime,level,tags:filecount=1,filesize=8M",
        path.display()
    )
}
fn dir(i: &Instance) -> PathBuf {
    let hash = format!("{:x}", Sha256::digest(i.game.to_string_lossy().as_bytes()));
    engine::home().join("gc").join(&hash[..24])
}
fn probe(java: &Path, ram: u64, args: &[String], compact: bool) -> R<String> {
    if !java.is_file()
        || !matches!(
            name(java).to_ascii_lowercase().as_str(),
            "java.exe" | "javaw.exe"
        )
    {
        return Err("Đường dẫn Java không hợp lệ".into());
    }
    let console = java.with_file_name("java.exe");
    let exe = if console.is_file() { &console } else { java };
    let out = Command::new(exe)
        .creation_flags(0x08000000)
        .env_remove("LUMEN_CURSEFORGE_API_KEY")
        .args(["-Xms512M", &format!("-Xmx{ram}M")])
        .args(args)
        .args(["-XX:+PrintFlagsFinal", "-version"])
        .output()
        .map_err(err)?;
    if !out.status.success() {
        return Err("JVM từ chối cấu hình. Kiểm tra RAM, GC và tuỳ chọn header gọn.".into());
    }
    let output = String::from_utf8_lossy(&out.stdout);
    let on = |key: &str| {
        output.lines().any(|l| {
            let mut w = l.split_whitespace();
            w.nth(1) == Some(key) && w.nth(1) == Some("true")
        })
    };
    if compact && !on("UseCompactObjectHeaders") {
        return Err("JVM chưa bật được header gọn.".into());
    }
    let gc = if on("UseZGC") {
        "ZGC"
    } else if on("UseG1GC") {
        "G1"
    } else if on("UseParallelGC") {
        "Parallel"
    } else {
        "JVM"
    };
    Ok(format!(
        "{gc} · {} MiB · header gọn {}",
        ram,
        if on("UseCompactObjectHeaders") {
            "bật"
        } else {
            "tắt"
        }
    ))
}
pub fn check(i: &Instance) -> R<String> {
    let doc = engine::meta(&root(), "net.minecraft", &i.ver)?;
    let java = runtime::resolve(i, &doc)?;
    let major = runtime::major(&java).unwrap_or_default();
    let p = engine::prefs(i);
    let args = flags(major, &p)?;
    let result = probe(&java, engine::memory(i), &args, p["compact"] == true)?;
    Ok(format!("Java {major} · {result}"))
}
pub fn configure(cmd: &mut Command, i: &Instance, java: &Path, ram: u64, record: bool) -> R<()> {
    let p = engine::prefs(i);
    let major = runtime::major(java).unwrap_or_default();
    let args = flags(major, &p)?;
    if p["compact"] == true {
        probe(java, ram, &args, true)?;
    }
    cmd.args(args);
    if record && p["gcLog"] == true {
        let base = dir(i);
        fs::create_dir_all(&base).map_err(err)?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(err)?
            .as_millis();
        let path = base.join(format!("{stamp}.log"));
        let gc = p["gc"].as_str().filter(|v| !v.is_empty()).unwrap_or("auto");
        fs::write(path.with_extension("json"),json!({"stamp":stamp,"version":i.ver,"java":major,"ram":ram,"gc":gc,"compact":p["compact"]==true}).to_string()).map_err(err)?;
        cmd.arg(log_arg(&path));
        for file in entries(&base)
            .into_iter()
            .rev()
            .filter(|f| is_record(f))
            .skip(3)
        {
            for ext in ["log", "log.0", "json"] {
                let _ = fs::remove_file(file.with_extension(ext));
            }
        }
    }
    Ok(())
}
fn is_record(p: &Path) -> bool {
    p.extension().is_some_and(|v| v == "log")
        && p.file_stem()
            .is_some_and(|v| v.to_string_lossy().parse::<u64>().is_ok())
}
fn parse<Rd: BufRead>(reader: Rd, stats: &mut Value) {
    let mut pauses = vec![];
    let mut last = 0.;
    for l in reader.lines().map_while(Result::ok) {
        if let Some(t) = l
            .strip_prefix('[')
            .and_then(|x| x.split_once("s]"))
            .and_then(|x| x.0.parse::<f64>().ok())
        {
            last = t
        }
        if let Some((_, gc)) = l.split_once("] Using ") {
            stats["gc"] = json!(gc)
        }
        if !l.contains(" Pause ") {
            continue;
        }
        if let Some(ms) = l
            .split_whitespace()
            .last()
            .and_then(|w| w.strip_suffix("ms"))
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|n| n.is_finite() && *n >= 0.)
        {
            pauses.push(ms)
        }
    }
    pauses.sort_by(f64::total_cmp);
    stats["count"] = json!(pauses.len());
    stats["max"] = json!(pauses.last());
    stats["last"] = json!(last);
    stats["total"] = json!(pauses.iter().sum::<f64>());
    if pauses.len() >= 20 {
        stats["p95"] = json!(pauses[(pauses.len() * 95).div_ceil(100) - 1])
    }
}
pub fn history(i: &Instance) -> R<Value> {
    let mut rows = vec![];
    for path in entries(&dir(i)).into_iter().rev().filter(|f| is_record(f)) {
        let Ok(mut row) = serde_json::from_str::<Value>(&read(&path.with_extension("json"))) else {
            continue;
        };
        if !row.is_object() {
            continue;
        }
        let Ok(file) = fs::File::open(&path) else {
            continue;
        };
        row["partial"] = json!(path.with_extension("log.0").exists());
        parse(BufReader::new(file), &mut row);
        if row["last"] == 0.0 && row["count"] == 0 {
            continue;
        }
        rows.push(row);
        if rows.len() == 2 {
            break;
        }
    }
    Ok(json!(rows))
}
#[test]
fn pause_metrics() {
    let mut stats = json!({});
    parse(&b"[0.02s][info][gc] Using G1\n[1.2s][info][gc] GC(0) Pause Young 40M->11M 8.2ms\n[1.4s][info][gc] GC(1) Concurrent Mark 12.8ms\n[2.1s][info][gc,phases] GC(2) Pause Mark End 0.300ms\n"[..],&mut stats);
    assert_eq!(stats["count"], 2);
    assert_eq!(stats["max"], 8.2);
    assert_eq!(stats["total"], 8.5);
    assert!(stats["p95"].is_null());
    assert!(flags(21, &json!({"compact":true})).is_err());
    assert!(flags(8, &json!({"gcLog":true})).is_err());
    assert!(flags(25, &json!({"gc":"G1","compact":true})).unwrap().len() == 2)
}
#[test]
#[ignore]
fn live_probe() {
    let java = PathBuf::from(std::env::var_os("LUMEN_TEST_JAVA").unwrap());
    let f = std::env::temp_dir().join(format!("lumen test {}.log", uuid::Uuid::new_v4()));
    for gc in ["G1", "ZGC"] {
        let mut args = flags(25, &json!({"gc":gc,"compact":true})).unwrap();
        args.push(log_arg(&f));
        let r = probe(&java, 1024, &args, true).unwrap();
        assert!(r.contains(gc));
        assert!(f.is_file());
        fs::remove_file(&f).unwrap()
    }
}
