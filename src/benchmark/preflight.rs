use super::contract::{Settings, Variable, change};

#[derive(Clone, Copy)]
pub struct Environment<'a> {
    pub version: &'a str,
    pub java_major: u32,
    pub vanilla: bool,
    pub mods: bool,
    pub shader: bool,
    pub frames: bool,
    pub agent: bool,
    pub running: Option<bool>,
    pub free: Option<u64>,
    pub required: u64,
    pub identity: Option<[u8; 32]>,
}

impl Environment<'_> {
    pub fn verify(&self, current: &Self) -> Result<(), &'static str> {
        for e in [self, current] {
            if e.version != "26.2" || e.java_major != 25 {
                return Err("version");
            }
            if !e.vanilla || e.mods || e.shader || e.frames || e.agent {
                return Err("notVanilla");
            }
            if e.running != Some(false) {
                return Err("gameState");
            }
            if e.required == 0 || e.free.is_none_or(|n| n < e.required) {
                return Err("diskFull");
            }
        }
        if self.identity.is_none()
            || self.identity != current.identity
            || self.required != current.required
        {
            return Err("configuration");
        }
        Ok(())
    }
}

pub struct Effective {
    pub settings: Settings,
    xms: u64,
    gc: &'static str,
}

impl Effective {
    pub fn compare(&self, b: &Self, ceiling: u32) -> Result<Variable, &'static str> {
        if self.xms != b.xms || self.gc != b.gc {
            return Err("configuration");
        }
        change(self.settings, b.settings, ceiling)
    }
}

pub fn effective(output: Option<&str>) -> Result<Effective, &'static str> {
    let output = output.ok_or("jvmRejected")?;
    let value = |name: &str| {
        let mut values = output.lines().filter_map(|line| {
            let mut words = line.split_whitespace();
            if words.nth(1)? != name || !matches!(words.next()?, "=" | ":=") {
                return None;
            }
            words.next()
        });
        values.next().filter(|_| values.next().is_none())
    };
    let bytes = |name| {
        value(name)
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or("heap")
    };
    let xms = bytes("InitialHeapSize")?;
    let xmx = bytes("MaxHeapSize")?;
    if xms == 0 || xms > xmx || xmx % 1048576 != 0 {
        return Err("heap");
    }
    let mut collectors = [
        "UseG1GC",
        "UseZGC",
        "UseParallelGC",
        "UseSerialGC",
        "UseShenandoahGC",
        "UseEpsilonGC",
    ]
    .into_iter()
    .filter(|name| value(name) == Some("true"));
    let gc = collectors.next().ok_or("collector")?;
    if collectors.next().is_some() {
        return Err("collector");
    }
    let compact = value("UseCompactObjectHeaders")
        .and_then(|s| s.parse().ok())
        .ok_or("headers")?;
    let settings = Settings {
        xmx_mib: u32::try_from(xmx / 1048576).map_err(|_| "heap")?,
        compact,
    };
    Ok(Effective { settings, xms, gc })
}
