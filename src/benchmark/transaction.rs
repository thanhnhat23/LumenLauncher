use super::{
    contract::Report,
    policy::{Session, decide},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};
use uuid::Uuid;

static WRITE: Mutex<()> = Mutex::new(());
const CONFIG: &str = "lumen.json";
const HISTORY: &str = "lumen.benchmark.undo";
type Checked<T> = Result<T, &'static str>;

fn read(path: &Path) -> Checked<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err("read"),
    }
}

fn replace(path: &Path, bytes: &[u8]) -> Checked<()> {
    let temp = path.with_extension(Uuid::new_v4().to_string());
    let mut file = fs::File::create_new(&temp).map_err(|_| "create")?;
    let written = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    if written.and_then(|_| fs::rename(&temp, path)).is_err() {
        let _ = fs::remove_file(temp);
        return Err("write");
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct History {
    before: Option<Vec<u8>>,
    after: Vec<u8>,
}

pub struct Pending<'a> {
    session: &'a Session,
    expires: std::time::Instant,
    dir: PathBuf,
    environment: u64,
    manual: bool,
    history: History,
}

impl<'a> Pending<'a> {
    pub fn prepare(
        dir: &Path,
        session: &'a Session,
        report: &Report,
        ceiling: u32,
    ) -> Checked<Self> {
        if !session.matches(report) || decide(report, ceiling)? != "recommend" {
            return Err("ineligible");
        }
        let dir = dir.canonicalize().map_err(|_| "instance")?;
        let before = read(&dir.join(CONFIG))?;
        let mut current: Value = serde_json::from_slice(before.as_deref().unwrap_or(b"{}"))
            .map_err(|_| "configuration")?;
        if !current.is_object() {
            return Err("configuration");
        }
        let manual = current["adaptive"] == true;
        current["adaptive"] = json!(false);
        current["ram"] = json!(report.b.xmx_mib);
        current["compact"] = json!(report.b.compact);
        let after = serde_json::to_vec(&current).map_err(|_| "configuration")?;
        Ok(Self {
            dir,
            session,
            expires: std::time::Instant::now() + std::time::Duration::from_secs(900),
            environment: report.environment,
            manual,
            history: History { before, after },
        })
    }
    pub fn apply(&self, dir: &Path, environment: u64, confirm_manual: bool) -> Checked<()> {
        let _lock = WRITE.try_lock().map_err(|_| "busy")?;
        if !self.session.confirmed() || std::time::Instant::now() >= self.expires {
            return Err("expired");
        }
        if dir.canonicalize().map_err(|_| "instance")? != self.dir
            || environment != self.environment
        {
            return Err("configuration");
        }
        if self.manual && !confirm_manual {
            return Err("manualRequired");
        }
        let path = self.dir.join(CONFIG);
        let journal = self.dir.join(HISTORY);
        if read(&path)? != self.history.before {
            return Err("changed");
        }
        if let Some(bytes) = read(&journal)? {
            let old: History = serde_json::from_slice(&bytes).map_err(|_| "history")?;
            if old.before != self.history.before {
                return Err("undoPending");
            }
        }
        replace(
            &journal,
            &serde_json::to_vec(&self.history).map_err(|_| "history")?,
        )?;
        if read(&path)? != self.history.before {
            return Err("changed");
        }
        replace(&path, &self.history.after)
    }
}

pub fn undo(dir: &Path) -> Checked<()> {
    let _lock = WRITE.try_lock().map_err(|_| "busy")?;
    let journal = dir.join(HISTORY);
    let history: History =
        serde_json::from_slice(&read(&journal)?.ok_or("missing")?).map_err(|_| "history")?;
    let path = dir.join(CONFIG);
    let current = read(&path)?;
    if current != history.before {
        if current.as_ref() != Some(&history.after) {
            return Err("changed");
        }
        match history.before {
            Some(bytes) => replace(&path, &bytes)?,
            None => fs::remove_file(path).map_err(|_| "remove")?,
        }
    }
    fs::remove_file(journal).map_err(|_| "history")
}
