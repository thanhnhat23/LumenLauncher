use super::contract::{Run, Side};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::{Cursor, Read};

type Checked<T> = Result<T, &'static str>;

#[derive(Clone)]
pub struct Capture {
    duration_ms: u32,
    times: Vec<u64>,
    digest: [u8; 32],
}

pub fn parse(bytes: &[u8]) -> Checked<Capture> {
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("zipSize");
    }
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "brokenZip")?;
    let mut read = |path: &str, max: u64| -> Checked<String> {
        let entry = zip.by_name(path).map_err(|_| "missingClient")?;
        let mut body = String::new();
        if entry.size() > max
            || entry
                .take(max + 1)
                .read_to_string(&mut body)
                .map_err(|_| "brokenZip")? as u64
                > max
        {
            return Err("zipSize");
        }
        Ok(body)
    };
    let profile = read("client/profiling.txt", 8 * 1024 * 1024)?;
    let csv = read("client/metrics/ticking.csv", 4 * 1024 * 1024)?;
    let value = |key: &str, unit: &str| -> Checked<u32> {
        let mut fields = profile.lines().filter_map(|l| l.strip_prefix(key));
        let number = fields
            .next()
            .and_then(|s| s.strip_suffix(unit))
            .and_then(|s| s.parse().ok())
            .ok_or("profile")?;
        if fields.next().is_some() {
            return Err("profile");
        }
        Ok(number)
    };
    if !profile.lines().any(|l| l == "Version: 26.2") {
        return Err("version");
    }
    let duration_ms = value("Time span: ", " ms")?;
    let count = value("Tick span: ", " ticks")?;
    if !(9900..=10200).contains(&duration_ms) {
        return Err("duration");
    }
    let mut lines = csv.lines();
    if lines.next() != Some("@tick,ticktime") {
        return Err("tickHeader");
    }
    let mut times = Vec::new();
    let mut hash = Sha256::new();
    hash.update(duration_ms.to_le_bytes());
    for (i, line) in lines.enumerate() {
        let (index, tick) = line.split_once(',').ok_or("tick")?;
        let ns = tick.parse::<f64>().map_err(|_| "tick")?;
        if index.parse::<usize>() != Ok(i + 1)
            || !(1.0..=10_200_000_000.).contains(&ns)
            || ns.fract() != 0.
        {
            return Err("tick");
        }
        times.push(ns as u64);
        hash.update((ns as u64).to_le_bytes());
    }
    if times.is_empty() || times.len() != count as usize {
        return Err("countMismatch");
    }
    Ok(Capture {
        duration_ms,
        times,
        digest: hash.finalize().into(),
    })
}

pub fn p99(ns: &mut [u64]) -> Checked<u64> {
    if ns.is_empty() {
        return Err("empty");
    }
    let index = ns.len() - 1 - ns.len() / 100;
    Ok(*ns.select_nth_unstable(index).1)
}

pub struct Stats {
    pub loops: u32,
    pub duration_ms: u32,
    pub p99_ns: u64,
    pub over33: u32,
    pub over50: u32,
    pub suspicious: bool,
}
impl Stats {
    pub fn fps(&self) -> f64 {
        1000. * f64::from(self.loops) / f64::from(self.duration_ms)
    }
    pub fn per_minute(&self, count: u32) -> f64 {
        60000. * f64::from(count) / f64::from(self.duration_ms)
    }
}

pub fn summary(segments: &[Capture]) -> Checked<Stats> {
    if segments.len() != 3 {
        return Err("missingZip");
    }
    let mut seen = HashSet::new();
    let mut times = Vec::new();
    let mut duration_ms = 0;
    let mut suspicious = false;
    for s in segments {
        if !seen.insert(s.digest) {
            return Err("duplicateZip");
        }
        duration_ms += s.duration_ms;
        suspicious |= s.times.len() as u64 * 1000 <= u64::from(s.duration_ms) * 11;
        times.extend_from_slice(&s.times);
    }
    Ok(Stats {
        loops: times.len() as u32,
        duration_ms,
        p99_ns: p99(&mut times)?,
        over33: times.iter().filter(|&&n| n > 33330000).count() as u32,
        over50: times.iter().filter(|&&n| n > 50000000).count() as u32,
        suspicious,
    })
}

pub struct Memory {
    pub mean: u64,
    pub peak: u64,
    pub count: u32,
}

pub fn weighted(samples: &[Option<(u32, u64)>; 60], durations: [u32; 3]) -> Checked<Memory> {
    let mut count = 0;
    let mut total = 0u128;
    let mut observed = 0u128;
    let mut peak = 0;
    for (segment, duration) in durations.into_iter().enumerate() {
        if !(9900..=10200).contains(&duration) {
            return Err("duration");
        }
        let mut previous = None;
        for slot in 0..20 {
            let Some((at, bytes)) = samples[segment * 20 + slot] else {
                continue;
            };
            if bytes == 0 || at / 500 != slot as u32 || at >= duration {
                return Err("ramSample");
            }
            if let Some((last, value)) = previous.take() {
                let weight = u128::from(at - last);
                observed += weight;
                total += weight * u128::from(value);
            }
            peak = peak.max(bytes);
            count += 1;
            if slot == 19 || samples[segment * 20 + slot + 1].is_none() {
                let end = if slot == 19 {
                    duration
                } else {
                    (slot as u32 + 1) * 500
                };
                let weight = u128::from(end - at);
                observed += weight;
                total += weight * u128::from(bytes);
            } else {
                previous = Some((at, bytes))
            }
        }
    }
    if count < 54 || observed == 0 {
        return Err("ramCoverage");
    }
    Ok(Memory {
        mean: ((total + observed / 2) / observed) as u64,
        peak,
        count,
    })
}

pub fn measure(
    id: u32,
    pair: u8,
    side: Side,
    segments: &[Capture; 3],
    samples: &[Option<(u32, u64)>; 60],
) -> Checked<(Run, [[u8; 32]; 3])> {
    let stats = summary(segments)?;
    let ram = weighted(samples, segments.each_ref().map(|s| s.duration_ms))?;
    Ok((
        Run {
            id,
            pair,
            side,
            loops: stats.loops,
            duration_ms: stats.duration_ms,
            p99_ns: stats.p99_ns,
            working_set_bytes: ram.mean,
            peak_bytes: ram.peak,
            private_bytes: None,
            post_gc_heap_bytes: None,
            vram_bytes: None,
            ram_samples: ram.count,
            over33: stats.over33,
            over50: stats.over50,
            suspicious: stats.suspicious,
        },
        segments.each_ref().map(|s| s.digest),
    ))
}
