use super::contract::{Goal, Report, Run, Settings, Side, Variable};
use std::collections::HashSet;
#[derive(Clone, Copy)]
struct Ratio(u128, u128);

fn ratios(report: &Report, metric: impl Fn(&super::contract::Run) -> (u64, u64)) -> [Ratio; 3] {
    let mut result = std::array::from_fn(|i| {
        let pair = &report.runs[i * 2..i * 2 + 2];
        let a = usize::from(pair[0].side == Side::B);
        let (an, ad) = metric(&pair[a]);
        let (bn, bd) = metric(&pair[1 - a]);
        Ratio(
            u128::from(bn) * u128::from(ad),
            u128::from(an) * u128::from(bd),
        )
    });
    result.sort_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)));
    result
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Assessment {
    pub reason: &'static str,
    pub no_severe_stalls: bool,
    pub median_p99_percent: f64,
    pub median_fps_percent: f64,
    pub median_ram_percent: f64,
}

impl Ratio {
    fn percent(self) -> f64 {
        let change = 100. * self.0.abs_diff(self.1) as f64 / self.1 as f64;
        if self.0 < self.1 { -change } else { change }
    }
}

pub fn decide(report: &Report, ceiling: u32) -> Result<&'static str, &'static str> {
    Ok(assessment(report, ceiling)?.reason)
}
pub fn assessment(report: &Report, ceiling: u32) -> Result<Assessment, &'static str> {
    report.validate(ceiling)?;
    let fps = ratios(report, |r| (r.loops.into(), r.duration_ms.into()));
    let p99 = ratios(report, |r| (r.p99_ns, 1));
    let ram = ratios(report, |r| (r.working_set_bytes, 1));
    let totals = |side| {
        report
            .runs
            .iter()
            .filter(|r| r.side == side)
            .fold((0u128, 0u128), |(n, d), r| {
                (n + u128::from(r.over50), d + u128::from(r.duration_ms))
            })
    };
    let (na, da) = totals(Side::A);
    let (nb, db) = totals(Side::B);
    Ok(Assessment {
        reason: reason(report.goal, p99, ram, fps, nb * da > na * db),
        no_severe_stalls: na == 0 && nb == 0,
        median_p99_percent: p99[1].percent(),
        median_fps_percent: fps[1].percent(),
        median_ram_percent: ram[1].percent(),
    })
}

fn reason(
    goal: Goal,
    p99: [Ratio; 3],
    ram: [Ratio; 3],
    fps: [Ratio; 3],
    more_stalls: bool,
) -> &'static str {
    let [lo, mid, hi] = match goal {
        Goal::Stutter => p99,
        Goal::Memory => ram,
    };
    if lo.0 < lo.1 && hi.0 > hi.1 {
        let diff = hi.0 * lo.1 - lo.0 * hi.1;
        let base = lo.1 * hi.1;
        if diff > base / 20 * 3 + (base % 20) * 3 / 20 {
            return "unstable";
        }
    }
    if 100 * fps[1].0 < 97 * fps[1].1 {
        return "fpsLoss";
    }
    if 100 * p99[1].0 > 105 * p99[1].1 {
        return "p99Loss";
    }
    if 100 * ram[1].0 > 105 * ram[1].1 {
        return "ramLoss";
    }
    if more_stalls {
        return "stalls";
    }
    if mid.0 * 100 <= mid.1 * 90 {
        "recommend"
    } else {
        "target"
    }
}
#[derive(PartialEq)]
struct Plan {
    environment: u64,
    goal: Goal,
    variable: Variable,
    a: Settings,
    b: Settings,
}

pub struct Session {
    plan: Plan,
    accepted: Vec<Run>,
    failures: u8,
    reverse: bool,
    stopped: bool,
    used: HashSet<[u8; 32]>,
}
impl Session {
    pub fn new(
        environment: u64,
        goal: Goal,
        variable: Variable,
        a: Settings,
        b: Settings,
        reverse: bool,
    ) -> Self {
        Self {
            plan: Plan {
                environment,
                goal,
                variable,
                a,
                b,
            },
            accepted: Vec::with_capacity(6),
            failures: 0,
            reverse,
            stopped: false,
            used: HashSet::new(),
        }
    }
    pub fn matches(&self, report: &Report) -> bool {
        self.confirmed()
            && self.plan.environment == report.environment
            && self.plan.goal == report.goal
            && self.plan.variable == report.variable
            && self.plan.a == report.a
            && self.plan.b == report.b
            && self.accepted == report.runs
    }
    pub fn valid_pairs(&self) -> usize {
        self.accepted.len() / 2
    }
    pub fn confirmed(&self) -> bool {
        !self.stopped && self.valid_pairs() == 3
    }
    pub fn cancel(&mut self) {
        self.stopped = true;
    }
    pub fn invalidate(&mut self, reason: &'static str) -> Result<(), &'static str> {
        if self.stopped || self.confirmed() {
            return Err("stopped");
        }
        self.accepted.truncate(self.valid_pairs() * 2);
        self.failures += 1;
        self.stopped = self.failures >= 2;
        Err(reason)
    }
    pub fn record(&mut self, run: Run, segments: [[u8; 32]; 3]) -> Result<(), &'static str> {
        if self.stopped || self.confirmed() {
            return Err("stopped");
        }
        let expected_b = matches!(self.accepted.len(), 1 | 2 | 5) ^ self.reverse;
        let mut duplicate = false;
        for id in segments {
            duplicate |= !self.used.insert(id)
        }
        if usize::from(run.pair) != self.valid_pairs() + 1 || (run.side == Side::B) != expected_b {
            return self.invalidate("order");
        }
        if duplicate {
            return self.invalidate("duplicateZip");
        }
        if self.accepted.iter().any(|r| r.id == run.id) {
            return self.invalidate("duplicateId");
        }
        if let Err(reason) = run.validate() {
            return self.invalidate(reason);
        }
        self.accepted.push(run);
        if self.accepted.len() % 2 == 0 {
            self.failures = 0
        }
        Ok(())
    }
}
