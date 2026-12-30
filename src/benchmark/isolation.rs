use std::{
    fs,
    io::{self, Read, Write},
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};
use uuid::Uuid;

fn reject() -> io::Error {
    io::ErrorKind::InvalidInput.into()
}

fn plain(p: &Path) -> io::Result<fs::Metadata> {
    let meta = p.symlink_metadata()?;
    if meta.file_attributes() & 0x400 != 0 {
        return Err(reject());
    }
    Ok(meta)
}

fn directory(p: &Path) -> io::Result<PathBuf> {
    if !plain(p)?.is_dir() {
        return Err(reject());
    }
    p.canonicalize()
}

fn copy_tree(from: &Path, to: &Path, ready: &impl Fn() -> bool, left: &mut u64) -> io::Result<()> {
    if !ready() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let metadata = plain(from)?;
    if metadata.is_dir() {
        fs::create_dir(to)?;
        for item in fs::read_dir(from)? {
            let entry = item?;
            copy_tree(&entry.path(), &to.join(entry.file_name()), ready, left)?;
        }
    } else if metadata.is_file() {
        let mut source = fs::File::open(from)?;
        let mut dest = fs::File::create_new(to)?;
        let mut buffer = vec![0; 65536];
        loop {
            if !ready() {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let n = source.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            *left = left
                .checked_sub(n as u64)
                .ok_or(io::ErrorKind::StorageFull)?;
            dest.write_all(&buffer[..n])?;
        }
        dest.sync_all()?;
    } else {
        return Err(reject());
    }
    Ok(())
}

pub struct Snapshot {
    base: PathBuf,
    id: Uuid,
}
impl Snapshot {
    pub fn id(&self) -> String {
        self.id.to_string()
    }
    fn root(&self) -> PathBuf {
        self.base.join(self.id())
    }
    fn checked(&self) -> io::Result<PathBuf> {
        let root = self.root();
        let marker = root.join(".lumen-session");
        if directory(&root)? != root
            || !plain(&marker)?.is_file()
            || fs::read_to_string(marker)? != self.id()
        {
            return Err(reject());
        }
        Ok(root)
    }
    pub fn reopen(base: &Path, id: &str) -> io::Result<Self> {
        let snapshot = Self {
            base: directory(base)?,
            id: Uuid::parse_str(id).map_err(|_| reject())?,
        };
        snapshot.checked()?;
        Ok(snapshot)
    }
    pub fn create(world: &Path, base: &Path, ready: impl Fn() -> bool) -> io::Result<Self> {
        Self::create_with_budget(world, base, ready, u64::MAX)
    }
    pub fn create_with_budget(
        world: &Path,
        base: &Path,
        ready: impl Fn() -> bool,
        mut budget: u64,
    ) -> io::Result<Self> {
        let world = directory(world)?;
        let base = directory(base)?;
        if !ready()
            || base.starts_with(&world)
            || world.starts_with(&base)
            || !plain(&world.join("level.dat"))?.is_file()
        {
            return Err(reject());
        }
        let snapshot = Self {
            base,
            id: Uuid::new_v4(),
        };
        let root = snapshot.root();
        fs::create_dir(&root)?;
        if let Err(e) = fs::File::create_new(root.join(".lumen-session"))
            .and_then(|mut f| f.write_all(snapshot.id().as_bytes()))
        {
            let _ = fs::remove_dir(&root);
            return Err(e);
        }
        if let Err(e) = copy_tree(&world, &root.join("snapshot"), &ready, &mut budget) {
            snapshot.cleanup(Some(false))?;
            return Err(e);
        }
        Ok(snapshot)
    }
    pub fn restore(&self, ready: impl Fn() -> bool) -> io::Result<PathBuf> {
        let root = self.checked()?;
        let dest = root.join(Uuid::new_v4().to_string());
        let mut budget = u64::MAX;
        copy_tree(&root.join("snapshot"), &dest, &ready, &mut budget)?;
        Ok(dest)
    }
    pub fn cleanup(&self, running: Option<bool>) -> io::Result<()> {
        if running != Some(false) {
            return Err(reject());
        }
        fs::remove_dir_all(self.checked()?)
    }
}
