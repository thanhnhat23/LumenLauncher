use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    #[serde(rename = "xmxMiB")]
    pub xmx_mib: u32,
    pub compact: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Variable {
    Xmx,
    Compact,
}

pub fn change(a: Settings, b: Settings, ceiling: u32) -> Result<Variable, &'static str> {
    if [a, b]
        .iter()
        .any(|s| !(1024..=32768).contains(&s.xmx_mib) || s.xmx_mib > ceiling)
    {
        return Err("heapLimit");
    }
    match (a.xmx_mib != b.xmx_mib, a.compact != b.compact) {
        (true, true) => Err("multipleChanges"),
        (false, false) => Err("unchanged"),
        (true, false) => Ok(Variable::Xmx),
        (false, true) => Ok(Variable::Compact),
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Goal {
    Stutter,
    Memory,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Side {
    A,
    B,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Run {
    pub id: u32,
    pub pair: u8,
    pub side: Side,
    pub loops: u32,
    pub duration_ms: u32,
    pub p99_ns: u64,
    pub working_set_bytes: u64,
    pub over33: u32,
    pub over50: u32,
    pub ram_samples: u32,
    pub peak_bytes: u64,
    pub private_bytes: Option<u64>,
    pub post_gc_heap_bytes: Option<u64>,
    pub vram_bytes: Option<u64>,
    pub suspicious: bool,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Confirmation,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Report {
    pub version: u8,
    pub kind: Kind,
    pub goal: Goal,
    pub environment: u64,
    pub variable: Variable,
    pub a: Settings,
    pub b: Settings,
    pub runs: [Run; 6],
}

impl Report {
    pub fn validate(&self, ceiling: u32) -> Result<(), &'static str> {
        if self.version != 1 {
            return Err("version");
        }
        if self.environment == 0 || change(self.a, self.b, ceiling)? != self.variable {
            return Err("configuration");
        }
        let mut ids = HashSet::new();
        let first = self.runs[0].side;
        for (i, r) in self.runs.iter().enumerate() {
            if r.id == 0 || !ids.insert(r.id) {
                return Err("duplicateId");
            }
            if usize::from(r.pair) != i / 2 + 1 || (r.side == first) != matches!(i, 0 | 3 | 4) {
                return Err("order");
            }
            r.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct Window {
    pub start: u64,
    pub end: u64,
    pub zip_ready: Option<u64>,
    pub elapsed: Option<u64>,
    pub pid_created: u64,
    pub foreground: bool,
    pub scene: bool,
}

impl Window {
    pub fn validate(self, expected_creation: u64) -> Result<(), &'static str> {
        if expected_creation == 0 || self.pid_created != expected_creation {
            return Err("pidReused");
        }
        if !self.foreground {
            return Err("focusLost");
        }
        if !self.scene {
            return Err("exploratory");
        }
        let elapsed = self.elapsed.ok_or("clockMissing")?;
        if self.start < 60000
            || !(9900..=10200).contains(&elapsed)
            || self
                .end
                .checked_sub(self.start)
                .is_none_or(|span| span.abs_diff(elapsed) > 50)
        {
            return Err("clockDrift");
        }
        if self.zip_ready.ok_or("missingZip")? < self.end {
            return Err("staleZip");
        }
        Ok(())
    }
}

impl Run {
    pub fn validate(&self) -> Result<(), &'static str> {
        let r = self;
        if r.id == 0 {
            return Err("duplicateId");
        }
        if !(29700..=30600).contains(&r.duration_ms)
            || r.loops == 0
            || r.p99_ns == 0
            || r.working_set_bytes == 0
            || r.over50 > r.over33
            || r.over33 > r.loops
        {
            return Err("metrics");
        }
        if r.suspicious {
            return Err("retest");
        }
        if r.peak_bytes < r.working_set_bytes {
            return Err("ramSample");
        }
        if !(54..=60).contains(&r.ram_samples) {
            return Err("ramCoverage");
        }
        Ok(())
    }
}
#[derive(Serialize)]
pub struct MemoryMiB {
    #[serde(rename = "workingSetMiB")]
    pub working_set_mib: f64,
    #[serde(rename = "peakMiB")]
    pub peak_mib: f64,
    #[serde(rename = "privateMiB")]
    pub private_mib: Option<f64>,
    #[serde(rename = "postGcHeapMiB")]
    pub post_gc_heap_mib: Option<f64>,
    #[serde(rename = "vramMiB")]
    pub vram_mib: Option<f64>,
}

impl Run {
    pub fn p99_ms(&self) -> f64 {
        self.p99_ns as f64 / 1_000_000.
    }
    pub fn memory_mib(&self) -> MemoryMiB {
        let mib = |bytes: u64| bytes as f64 / 1_048_576.;
        MemoryMiB {
            working_set_mib: mib(self.working_set_bytes),
            peak_mib: mib(self.peak_bytes),
            private_mib: self.private_bytes.map(mib),
            post_gc_heap_mib: self.post_gc_heap_bytes.map(mib),
            vram_mib: self.vram_bytes.map(mib),
        }
    }
}
