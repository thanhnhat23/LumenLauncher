use lumen_launcher::benchmark::contract::*;
use serde_json::{Value, json};

fn fixture() -> Value {
    serde_json::from_str(include_str!("benchmark/v1.json")).unwrap()
}

#[test]
fn seven_independent_examples() {
    let suite = fixture();
    assert_eq!(suite["version"], 1);
    let cases = suite["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 7);
    for (index, case) in cases.iter().enumerate() {
        assert_eq!(case["id"], format!("A{}", index + 1));
        assert!(case["input"].is_object() && case["expected"].is_object());
    }
    assert_eq!(cases[0]["input"]["kind"], "legacy");
    assert_eq!(cases[0]["expected"]["canApply"], false);
    assert_eq!(cases[0]["expected"]["clientFps"], json!([249.54, 276.70]));
    assert_eq!(cases[0]["expected"]["over50"], json!([1, 3]));
    assert_eq!(cases[2]["expected"]["canApply"], true);
    assert_eq!(cases[3]["expected"]["reason"], "fpsLoss");
}

#[test]
fn malformed_reports_are_rejected() {
    let valid = fixture()["cases"][2]["input"].clone();
    assert!(validate(&valid).is_ok());
    for (field, bad) in [
        ("version", json!(2)),
        ("goal", Value::Null),
        ("token", json!("private")),
        ("path", json!("private")),
        ("account", json!("private")),
        ("world", json!({})),
    ] {
        let mut report = valid.clone();
        report[field] = bad;
        assert!(validate(&report).is_err(), "{field}");
    }
    let mut report = valid.clone();
    report["runs"][1]["id"] = report["runs"][0]["id"].clone();
    assert!(validate(&report).is_err());
    let mut report = valid.clone();
    report["runs"][0]["name"] = json!("private");
    assert!(validate(&report).is_err());
    assert!(validate(&fixture()["cases"][0]["input"]).is_err());
}

fn validate(report: &Value) -> Result<(), ()> {
    serde_json::from_value::<Report>(report.clone())
        .map_err(|_| ())?
        .validate(4096)
        .map_err(|_| ())
}
#[test]
fn only_one_effective_change() {
    let suite = fixture();
    let case = &suite["cases"][1];
    let parse = |v: &Value| serde_json::from_value::<Settings>(v.clone()).unwrap();
    let a = parse(&case["input"]["a"]);
    assert_eq!(
        change(a, parse(&case["input"]["b"]), 4096).unwrap_err(),
        case["expected"]["reason"]
    );
    assert_eq!(change(a, a, 4096), Err("unchanged"));
    assert_eq!(
        change(a, Settings { xmx_mib: 8192, ..a }, 4096),
        Err("heapLimit")
    );
}

#[test]
fn validate_order_identity_and_units() {
    let base = fixture()["cases"][2]["input"].clone();
    for (field, bad) in [
        ("side", json!("B")),
        ("pair", json!(2)),
        ("durationMs", json!(29699)),
        ("loops", json!(0)),
        ("ramSamples", json!(53)),
        ("workingSetBytes", Value::Null),
        ("p99Ns", json!(0)),
        ("over50", json!(3)),
    ] {
        let mut v = base.clone();
        v["runs"][0][field] = bad;
        assert!(validate(&v).is_err(), "{field}");
    }
    let mut reverse = base.clone();
    for run in reverse["runs"].as_array_mut().unwrap() {
        run["side"] = if run["side"] == "B" {
            json!("A")
        } else {
            json!("B")
        };
        run["ramSamples"] = json!(54);
    }
    assert!(validate(&reverse).is_ok());
    let mut missing = base;
    missing["runs"].as_array_mut().unwrap().pop();
    assert!(validate(&missing).is_err());
}

#[test]
fn late_archive_cannot_move_the_sampling_window() {
    let sample = Window {
        start: 60000,
        end: 70000,
        zip_ready: Some(93000),
        elapsed: Some(10000),
        pid_created: 20,
        foreground: true,
        scene: true,
    };
    assert_eq!(sample.validate(20), Ok(()));
    assert_eq!(sample.validate(21), Err("pidReused"));
    assert_eq!(
        Window {
            foreground: false,
            ..sample
        }
        .validate(20),
        Err("focusLost")
    );
    assert_eq!(
        Window {
            scene: false,
            ..sample
        }
        .validate(20),
        Err("exploratory")
    );
    assert_eq!(
        Window {
            elapsed: None,
            ..sample
        }
        .validate(20),
        Err("clockMissing")
    );
    assert_eq!(
        Window {
            zip_ready: None,
            ..sample
        }
        .validate(20),
        Err("missingZip")
    );
    assert_eq!(
        Window {
            elapsed: Some(9949),
            ..sample
        }
        .validate(20),
        Err("clockDrift")
    );
}

use lumen_launcher::benchmark::policy::*;

fn example(i: usize) -> Report {
    serde_json::from_value(fixture()["cases"][i]["input"].clone()).unwrap()
}

fn reference(r: &Report) -> &'static str {
    let mut changes = [vec![], vec![], vec![]];
    let mut time = [0.; 2];
    let mut stalls = [0.; 2];
    for pair in r.runs.chunks_exact(2) {
        let mut metrics = [[0.; 3]; 2];
        for run in pair {
            let i = usize::from(run.side == Side::B);
            metrics[i] = [
                run.p99_ns as f64,
                run.working_set_bytes as f64,
                run.loops as f64 / run.duration_ms as f64,
            ];
            time[i] += run.duration_ms as f64;
            stalls[i] += run.over50 as f64;
        }
        for i in 0..3 {
            changes[i].push(100. * (metrics[1][i] - metrics[0][i]) / metrics[0][i]);
        }
    }
    for row in &mut changes {
        row.sort_by(f64::total_cmp)
    }
    let target = &changes[usize::from(r.goal == Goal::Memory)];
    if target[0] < 0. && target[2] > 0. && target[2] - target[0] > 15.000000001 {
        "unstable"
    } else if changes[2][1] < -3.000000001 {
        "fpsLoss"
    } else if changes[0][1] > 5.000000001 {
        "p99Loss"
    } else if changes[1][1] > 5.000000001 {
        "ramLoss"
    } else if stalls[1] / time[1] > stalls[0] / time[0] {
        "stalls"
    } else if target[1] <= -9.999999999 && target.iter().filter(|&&v| v < 0.).count() >= 2 {
        "recommend"
    } else {
        "target"
    }
}

#[test]
fn independent_policy_oracle() {
    for i in [2, 3] {
        let r = example(i);
        assert_eq!(
            decide(&r, 4096).unwrap(),
            fixture()["cases"][i]["expected"]["reason"]
        );
    }
    let mut seed = 73u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut r = example(2);
    for _ in 0..5000 {
        r.goal = if next() % 2 == 0 {
            Goal::Memory
        } else {
            Goal::Stutter
        };
        for run in &mut r.runs {
            run.duration_ms = 29700 + next() % 901;
            run.loops = 2700 + next() % 600;
            run.working_set_bytes = u64::from(800 + next() % 300) * 1048576;
            run.p99_ns = u64::from(800 + next() % 300) * 10000;
            run.over50 = next() % 3;
        }
        assert_eq!(decide(&r, 4096).unwrap(), reference(&r), "{r:?}");
    }
}

#[test]
fn exact_boundaries() {
    let mut r = example(2);
    for (values, reason) in [
        ([90, 90, 105], "recommend"),
        ([90, 90, 106], "unstable"),
        ([91, 91, 91], "target"),
        ([89, 90, 90], "recommend"),
        ([106, 106, 106], "p99Loss"),
    ] {
        for (j, index) in [1, 2, 5].into_iter().enumerate() {
            r.runs[index].p99_ns = values[j] * 100000;
        }
        assert_eq!(decide(&r, 4096), Ok(reason));
    }
    for order in [
        [88, 89, 91],
        [88, 91, 89],
        [89, 88, 91],
        [89, 91, 88],
        [91, 88, 89],
        [91, 89, 88],
    ] {
        for (j, index) in [1, 2, 5].into_iter().enumerate() {
            r.runs[index].p99_ns = order[j] * 100000;
        }
        assert_eq!(decide(&r, 4096), Ok("recommend"));
    }
    for (fps, ram, severe, reason) in [
        (2910, 2100, 0, "recommend"),
        (2909, 2100, 0, "fpsLoss"),
        (3000, 2101, 0, "ramLoss"),
        (3000, 2100, 1, "stalls"),
    ] {
        for i in [1, 2, 5] {
            r.runs[i].loops = fps;
            r.runs[i].working_set_bytes = ram * 1048576;
            r.runs[i].over50 = severe;
        }
        assert_eq!(decide(&r, 4096), Ok(reason));
    }
    r.runs[0].p99_ns = 0;
    assert_eq!(decide(&r, 4096), Err("metrics"));
}

#[test]
fn invalid_pair_discards_both_runs() {
    let mut session = schedule(false);
    assert_eq!(record(&mut session, 1, Side::A, [1, 2, 3]), Ok(()));
    assert_eq!(
        record(&mut session, 1, Side::B, [4, 2, 5]),
        Err("duplicateZip")
    );
    assert_eq!(record(&mut session, 1, Side::B, [6, 7, 8]), Err("order"));
    assert_eq!(
        record(&mut session, 1, Side::A, [9, 10, 11]),
        Err("stopped")
    );
    assert_eq!(session.valid_pairs(), 0);
}

#[test]
fn schedule_cannot_skip_pairs_or_resume_after_cancel() {
    let mut s = schedule(false);
    assert_eq!(record(&mut s, 2, Side::A, [1, 2, 3]), Err("order"));
    for (n, side) in [Side::A, Side::B, Side::B, Side::A, Side::A, Side::B]
        .into_iter()
        .enumerate()
    {
        let k = 10 + n as u64 * 3;
        assert_eq!(record(&mut s, n / 2 + 1, side, [k, k + 1, k + 2]), Ok(()));
        assert_eq!(s.confirmed(), n == 5);
    }
    s.cancel();
    assert!(!s.confirmed());
    assert_eq!(record(&mut s, 1, Side::A, [30, 31, 32]), Err("stopped"));
}

use lumen_launcher::benchmark::capture::*;
use std::io::{Cursor, Write};

fn archive(duration: u32, count: usize, csv: &str, client: &str) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    z.start_file(format!("{client}/profiling.txt"), opts)
        .unwrap();
    writeln!(
        z,
        "Version: 26.2\nTime span: {duration} ms\nTick span: {count} ticks"
    )
    .unwrap();
    z.start_file(format!("{client}/metrics/ticking.csv"), opts)
        .unwrap();
    write!(z, "@tick,ticktime\n{csv}").unwrap();
    z.finish().unwrap().into_inner()
}

#[test]
fn archive_rejections() {
    let csv = "1,1.0E7\n2,50000000";
    for (duration, count, body, side) in [
        (9899, 2, csv, "client"),
        (10201, 2, csv, "client"),
        (10000, 1, csv, "client"),
        (10000, 2, csv, "server"),
        (10000, 2, csv, "../client"),
        (10000, 1, "1,NaN", "client"),
        (10000, 1, "1,-1", "client"),
        (10000, 2, "1,1\n1,2", "client"),
    ] {
        assert!(
            parse(&archive(duration, count, body, side)).is_err(),
            "{body}"
        );
    }
    for bytes in [&[][..], b"broken"] {
        assert!(parse(bytes).is_err())
    }
    assert!(parse(&archive(10000, 1, &"x".repeat(4_194_305), "client")).is_err());
    let a = parse(&archive(9900, 2, csv, "client")).unwrap();
    let b = parse(&archive(10200, 2, csv, "client")).unwrap();
    assert!(summary(&[a.clone(), b.clone(), a]).is_err());
    assert!(summary(&[b]).is_err());
}

#[test]
fn nearest_rank_and_strict_stalls() {
    for n in [1usize, 2, 99, 100, 101, 199, 200, 201] {
        let mut times = (1..=n as u64).rev().collect::<Vec<_>>();
        assert_eq!(p99(&mut times), Ok((n as f64 * 0.99).ceil() as u64));
    }
    assert!(p99(&mut []).is_err());
    let samples = [9900, 10000, 10200].map(|d| {
        parse(&archive(
            d,
            4,
            "1,33330000\n2,33330001\n3,50000000\n4,50000001",
            "client",
        ))
        .unwrap()
    });
    let stats = summary(&samples).unwrap();
    assert_eq!(
        (stats.over33, stats.over50, stats.duration_ms, stats.p99_ns),
        (9, 3, 30100, 50000001)
    );
    assert_eq!(stats.fps(), 12000. / 30100.);
    assert_eq!(stats.per_minute(stats.over50), 180000. / 30100.);
    assert!(stats.suspicious);
}

#[test]
fn weighted_ram_does_not_fill_missing_samples() {
    let mut samples = std::array::from_fn(|i| Some(((i % 20) as u32 * 500, 100)));
    samples[..6].fill(None);
    samples[59] = Some((9500, 208));
    let ram = weighted(&samples, [10000; 3]).unwrap();
    assert_eq!((ram.mean, ram.peak, ram.count), (102, 208, 54));
    samples[6] = None;
    assert!(weighted(&samples, [10000; 3]).is_err());
    assert!(weighted(&[None; 60], [10000; 3]).is_err());
}

#[test]
fn legacy_summary_matches_fixture() {
    let suite = fixture();
    let case = &suite["cases"][0];
    for i in 0..2 {
        let legacy = &case["input"]["runs"][i];
        let stats = if let Ok(root) = std::env::var("LUMEN_LEGACY_FIXTURES") {
            let dir = std::path::Path::new(&root).join(if i == 0 { "run-A3" } else { "run-B4" });
            let captures = [1, 2, 3]
                .map(|n| parse(&std::fs::read(dir.join(format!("{n}.zip"))).unwrap()).unwrap());
            summary(&captures).unwrap()
        } else {
            let fps = legacy["clientFps"].as_f64().unwrap();
            let loops = (fps * 30.).round() as usize;
            let total = (loops as f64 * 1000. / fps).round() as u32;
            let mut captures = vec![];
            for j in 0..3 {
                let n = loops / 3 + usize::from(j < loops % 3);
                let csv = (1..=n)
                    .map(|k| {
                        format!(
                            "{k},{}",
                            if k == 1 && j < legacy["over50"].as_u64().unwrap() as usize {
                                51000000
                            } else {
                                4000000 + j
                            }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                captures.push(
                    parse(&archive(
                        if j == 2 { total - 20000 } else { 10000 },
                        n,
                        &csv,
                        "client",
                    ))
                    .unwrap(),
                );
            }
            summary(&captures).unwrap()
        };
        assert_eq!(
            (stats.fps() * 100.).round() / 100.,
            case["expected"]["clientFps"][i].as_f64().unwrap()
        );
        assert_eq!(stats.over50, case["expected"]["over50"][i]);
    }
}

#[test]
fn suspect_segment_blocks_otherwise_valid_report() {
    let mut raw = fixture()["cases"][2]["input"].clone();
    raw["runs"][2]["suspicious"] = json!(true);
    let r: Report = serde_json::from_value(raw).unwrap();
    assert_eq!(decide(&r, 4096), Err("retest"));
}

#[test]
fn shifted_sample_cannot_cover_another_slot() {
    let mut samples = std::array::from_fn(|i| Some(((i % 20) as u32 * 500, 100u64)));
    samples[59] = Some((9500, 200));
    assert_eq!(weighted(&samples, [10000, 10000, 10200]).unwrap().mean, 102);
    samples[59] = Some((9000, 200));
    assert!(weighted(&samples, [10000; 3]).is_err());
}

#[test]
fn both_schedules_and_retry_reset() {
    let mut s = schedule(true);
    for (i, side) in [Side::B, Side::A, Side::A, Side::B, Side::B, Side::A]
        .into_iter()
        .enumerate()
    {
        let k = 20 + 3 * i as u64;
        if i % 2 == 0 {
            assert_eq!(
                record(&mut s, i / 2 + 1, side, [k, k, k]),
                Err("duplicateZip")
            );
        }
        record(&mut s, i / 2 + 1, side, [k + 1, k + 2, k + 3 + 100]).unwrap();
    }
    assert!(s.confirmed());
}

use lumen_launcher::benchmark::preflight::*;

#[test]
fn preflight_must_be_rechecked() {
    let clean = Environment {
        version: "26.2",
        java_major: 25,
        vanilla: true,
        mods: false,
        shader: false,
        frames: false,
        agent: false,
        running: Some(false),
        free: Some(4096),
        required: 2048,
        identity: Some([1; 32]),
    };
    assert!(clean.verify(&clean).is_ok());
    for changed in [
        Environment {
            version: "26.1",
            ..clean
        },
        Environment {
            java_major: 21,
            ..clean
        },
        Environment {
            vanilla: false,
            ..clean
        },
        Environment {
            mods: true,
            ..clean
        },
        Environment {
            shader: true,
            ..clean
        },
        Environment {
            frames: true,
            ..clean
        },
        Environment {
            agent: true,
            ..clean
        },
        Environment {
            running: None,
            ..clean
        },
        Environment {
            running: Some(true),
            ..clean
        },
        Environment {
            free: None,
            ..clean
        },
        Environment {
            free: Some(2047),
            ..clean
        },
        Environment {
            identity: None,
            ..clean
        },
        Environment {
            identity: Some([2; 32]),
            ..clean
        },
    ] {
        assert!(clean.verify(&changed).is_err());
    }
}

#[test]
fn effective_flags_win_over_requested_flags() {
    let flags = "size_t MaxHeapSize = 4294967296 {product}\nsize_t InitialHeapSize = 536870912\nbool UseG1GC = true\nbool UseCompactObjectHeaders = false";
    let a = effective(Some(flags)).unwrap();
    assert_eq!(a.settings.xmx_mib, 4096);
    assert!(!a.settings.compact);
    assert_eq!(a.compare(&a, 4096), Err("unchanged"));
    assert!(effective(None).is_err());
    assert!(effective(Some("")).is_err());
    let b = effective(Some(&flags.replace("false", "true"))).unwrap();
    assert_eq!(a.compare(&b, 4096), Ok(Variable::Compact));
    for flags in [
        flags.replace("G1", "Z"),
        flags.replace("536870912", "1073741824"),
    ] {
        let b = effective(Some(&flags.replace("false", "true"))).unwrap();
        assert_eq!(a.compare(&b, 4096), Err("configuration"));
    }
}

use lumen_launcher::benchmark::{isolation::*, transaction::*};
use std::{fs, path::PathBuf};

struct Sandbox(PathBuf);
impl Sandbox {
    fn new() -> Self {
        let path = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}

#[test]
fn isolated_world_restarts_from_snapshot() {
    let dir = Sandbox::new();
    let original = dir.0.join("world");
    let base = dir.0.join("sessions");
    fs::create_dir(&original).unwrap();
    fs::create_dir(&base).unwrap();
    fs::write(original.join("level.dat"), b"initial").unwrap();
    assert!(Snapshot::create(&original, &base, || false).is_err());
    assert!(Snapshot::create(&original, &original, || true).is_err());
    let snapshot = Snapshot::create(&original, &base, || true).unwrap();
    let first = snapshot.restore(|| true).unwrap();
    fs::write(first.join("level.dat"), b"changed").unwrap();
    let next = snapshot.restore(|| true).unwrap();
    assert_ne!(first, next);
    assert_eq!(fs::read(next.join("level.dat")).unwrap(), b"initial");
    assert_eq!(fs::read(original.join("level.dat")).unwrap(), b"initial");
    assert!(snapshot.cleanup(Some(true)).is_err());
    assert!(snapshot.cleanup(None).is_err());
    assert!(first.exists());
    snapshot.cleanup(Some(false)).unwrap();
    assert!(!first.exists() && original.exists());
}

#[test]
fn fault_injection_preserves_originals() {
    let dir = Sandbox::new();
    let base = dir.0.join("sessions");
    fs::create_dir(&base).unwrap();
    let original = dir.0.join("world");
    fs::create_dir(&original).unwrap();
    let paths = [
        original.join("level.dat"),
        dir.0.join("gc.log"),
        dir.0.join("lumen.json"),
    ];
    for p in &paths {
        fs::write(p, b"original").unwrap()
    }
    let suite = fixture();
    for fault in suite["cases"][5]["input"]["faults"].as_array().unwrap() {
        match fault.as_str().unwrap() {
            "cancel" => assert!(Snapshot::create(&original, &base, || false).is_err()),
            "diskFull" => {
                assert!(Snapshot::create_with_budget(&original, &base, || true, 2).is_err())
            }
            "jvmRejected" => assert!(effective(None).is_err()),
            "restart" => {
                let snap = Snapshot::create(&original, &base, || true).unwrap();
                let id = snap.id();
                drop(snap);
                assert!(Snapshot::reopen(&base, "../world").is_err());
                Snapshot::reopen(&base, &id)
                    .unwrap()
                    .cleanup(Some(false))
                    .unwrap();
            }
            _ => panic!(),
        }
        for p in &paths {
            assert_eq!(fs::read(p).unwrap(), b"original")
        }
        assert_eq!(fs::read_dir(&base).unwrap().count(), 0);
    }
}

#[test]
fn undo_survives_restart_and_refuses_external_edits() {
    let dir = Sandbox::new();
    let suite = fixture();
    let case = &suite["cases"][6];
    let before = serde_json::to_vec_pretty(&case["input"]["before"]).unwrap();
    let p = dir.0.join("lumen.json");
    fs::write(&p, &before).unwrap();
    let report = example(2);
    let mut session = schedule(false);
    for (i, r) in report.runs.iter().enumerate() {
        let k = i as u64 * 3;
        session
            .record(*r, [k, k + 1, k + 2].map(|v| [v as u8; 32]))
            .unwrap();
    }
    let pending = Pending::prepare(&dir.0, &session, &report, 4096).unwrap();
    assert!(pending.apply(&dir.0, 42, false).is_err());
    assert!(pending.apply(&dir.0, 43, true).is_err());
    assert!(pending.apply(&Sandbox::new().0, 42, true).is_err());
    assert_eq!(fs::read(&p).unwrap(), before);
    assert!(Pending::prepare(&dir.0, &session, &example(3), 4096).is_err());
    pending.apply(&dir.0, 42, true).unwrap();
    let after = fs::read(&p).unwrap();
    let settings: Value = serde_json::from_slice(&after).unwrap();
    assert_eq!(settings["adaptive"], false);
    assert_eq!(settings["compact"], true);
    drop(pending);
    fs::write(&p, b"{}").unwrap();
    assert!(undo(&dir.0).is_err());
    assert_eq!(fs::read(&p).unwrap(), b"{}");
    fs::write(&p, after).unwrap();
    undo(&dir.0).unwrap();
    assert_eq!(fs::read(&p).unwrap(), before);
    assert_eq!(
        serde_json::from_slice::<Value>(&before).unwrap(),
        case["expected"]["restored"]
    );
    assert!(undo(&dir.0).is_err());
    fs::remove_file(&p).unwrap();
    Pending::prepare(&dir.0, &session, &report, 4096)
        .unwrap()
        .apply(&dir.0, 42, true)
        .unwrap();
    undo(&dir.0).unwrap();
    assert!(!p.exists());
}

#[test]
fn cancelled_and_unconfirmed_sessions_cannot_write() {
    let dir = Sandbox::new();
    let report = example(2);
    let mut session = schedule(false);
    assert!(Pending::prepare(&dir.0, &session, &report, 4096).is_err());
    for (i, r) in report.runs.iter().enumerate() {
        let k = i as u64 * 3;
        session
            .record(*r, [k, k + 1, k + 2].map(|v| [v as u8; 32]))
            .unwrap();
    }
    assert!(Pending::prepare(&dir.0, &session, &report, 4096).is_ok());
    let mut unrelated = example(2);
    unrelated.runs[0].id = 99;
    assert!(Pending::prepare(&dir.0, &session, &unrelated, 4096).is_err());
    unrelated = example(2);
    unrelated.environment = 99;
    assert!(Pending::prepare(&dir.0, &session, &unrelated, 4096).is_err());
    session.cancel();
    assert!(Pending::prepare(&dir.0, &session, &report, 4096).is_err());
}

#[test]
fn changed_marker_blocks_session_removal() {
    let dir = Sandbox::new();
    let world = dir.0.join("world");
    let base = dir.0.join("sessions");
    fs::create_dir(&world).unwrap();
    fs::create_dir(&base).unwrap();
    fs::write(world.join("level.dat"), b"original").unwrap();
    let snapshot = Snapshot::create(&world, &base, || true).unwrap();
    let root = base.join(snapshot.id());
    fs::write(root.join(".lumen-session"), b"foreign").unwrap();
    assert!(snapshot.cleanup(Some(false)).is_err());
    assert!(root.exists());
}

#[test]
fn ram_and_metric_extremes() {
    let mut r = example(2);
    for run in &mut r.runs {
        run.peak_bytes = u64::MAX;
        run.working_set_bytes = u64::MAX;
    }
    assert_eq!(decide(&r, 4096), Ok("recommend"));
    r.goal = Goal::Memory;
    r.runs[1].working_set_bytes = 1;
    r.runs[3].working_set_bytes = u64::MAX - 1;
    assert_eq!(decide(&r, 4096), Ok("unstable"));
    let mut r = example(2);
    for run in &mut r.runs {
        run.over50 = 1;
        run.duration_ms = if run.side == Side::A { 30000 } else { 29999 };
    }
    assert_eq!(decide(&r, 4096), Ok("stalls"));
}

fn schedule(reverse: bool) -> Session {
    let r = example(2);
    Session::new(r.environment, r.goal, r.variable, r.a, r.b, reverse)
}

fn record(
    session: &mut Session,
    pair: usize,
    side: Side,
    segments: [u64; 3],
) -> Result<(), &'static str> {
    let mut run = example(2).runs[0];
    run.id = segments[0] as u32 + 1;
    run.pair = pair as u8;
    run.side = side;
    session.record(run, segments.map(|v| [v as u8; 32]))
}

#[test]
fn measured_run_has_display_units_and_distinct_sources() {
    let segments = [9900, 10000, 10200].map(|duration| {
        parse(&archive(
            duration,
            120,
            &(1..=120)
                .map(|i| format!("{i},1.25E7"))
                .collect::<Vec<_>>()
                .join("\n"),
            "client",
        ))
        .unwrap()
    });
    let samples = std::array::from_fn(|i| Some(((i % 20) as u32 * 500, 2048 * 1048576)));
    let (run, hashes) = measure(1, 1, Side::A, &segments, &samples).unwrap();
    assert_eq!(run.p99_ms(), 12.5);
    assert_eq!(run.memory_mib().working_set_mib, 2048.);
    assert_eq!(run.loops, 360);
    let mut s = schedule(false);
    s.record(run, hashes).unwrap();
    assert_eq!(
        s.record(
            Run {
                id: 2,
                side: Side::B,
                ..run
            },
            hashes
        ),
        Err("duplicateZip")
    );
}

#[test]
fn confirmation_requires_three_whole_pairs() {
    let mut input = fixture()["cases"][2]["input"].clone();
    for n in (0..6).rev() {
        input["runs"].as_array_mut().unwrap().truncate(n);
        assert!(validate(&input).is_err());
    }
    let mut reversed = example(2);
    for pair in reversed.runs.chunks_exact_mut(2) {
        pair.swap(0, 1)
    }
    assert_eq!(decide(&reversed, 4096), Ok("recommend"));
    assert_eq!(decide(&reversed, 4096).unwrap(), reference(&reversed));
}

#[test]
fn no_mixing_evidence_across_failed_attempts() {
    let mut s = schedule(false);
    record(&mut s, 1, Side::A, [1, 2, 3]).unwrap();
    assert_eq!(s.invalidate("focusLost"), Err("focusLost"));
    assert_eq!(record(&mut s, 1, Side::A, [4, 5, 3]), Err("duplicateZip"));
    assert_eq!(s.valid_pairs(), 0);
    assert_eq!(record(&mut s, 1, Side::A, [6, 7, 8]), Err("stopped"));
}

#[test]
fn threshold_at_eleven_client_loops_per_second() {
    let make = |count| {
        [0, 1, 2].map(|j| {
            let body = (1..=count)
                .map(|i| format!("{i},{}", 90000000 + j))
                .collect::<Vec<_>>()
                .join("\n");
            parse(&archive(10000, count, &body, "client")).unwrap()
        })
    };
    assert!(summary(&make(110)).unwrap().suspicious);
    assert!(!summary(&make(111)).unwrap().suspicious);
}

#[test]
fn cutoff_for_time_alignment_is_inclusive() {
    let w = Window {
        start: 60000,
        end: 70000,
        elapsed: Some(9950),
        zip_ready: Some(70000),
        pid_created: 7,
        scene: true,
        foreground: true,
    };
    assert!(w.validate(7).is_ok());
    assert_eq!(
        Window {
            zip_ready: Some(69999),
            ..w
        }
        .validate(7),
        Err("staleZip")
    );
    assert_eq!(Window { start: 59999, ..w }.validate(7), Err("clockDrift"));
}

#[test]
fn memory_dimensions_remain_separate_and_optional() {
    let mut raw = fixture()["cases"][2]["input"].clone();
    let initial = serde_json::to_value(example(2)).unwrap();
    assert!(initial["runs"][0]["privateBytes"].is_null());
    for (field, v) in [
        ("privateBytes", 3000u64),
        ("postGcHeapBytes", 1200),
        ("vramBytes", 4096),
    ] {
        raw["runs"][0][field] = json!(v * 1048576);
    }
    let report: Report = serde_json::from_value(raw).unwrap();
    let displayed = report.runs[0].memory_mib();
    assert_eq!(displayed.working_set_mib, 2000.);
    assert_eq!(displayed.peak_mib, 2200.);
    assert_eq!(displayed.private_mib, Some(3000.));
    assert_eq!(displayed.post_gc_heap_mib, Some(1200.));
    assert_eq!(displayed.vram_mib, Some(4096.));
    assert_eq!(report.runs[1].memory_mib().private_mib, None);
    assert_eq!(decide(&report, 4096), Ok("recommend"));
}

#[test]
fn absence_of_stalls_is_distinct_from_no_regression() {
    let mut report = example(2);
    let first = assessment(&report, 4096).unwrap();
    assert!(first.no_severe_stalls);
    assert_eq!(first.reason, "recommend");
    assert!((first.median_p99_percent + 11.).abs() < 1e-10);
    assert_eq!(first.median_fps_percent, 0.);
    assert_eq!(first.median_ram_percent, 0.);
    for run in &mut report.runs {
        run.over50 = 1;
    }
    let both = assessment(&report, 4096).unwrap();
    assert!(!both.no_severe_stalls);
    assert_eq!(both.reason, "recommend");
    report.runs[1].over50 = 2;
    let more = assessment(&report, 4096).unwrap();
    assert_eq!(more.reason, "stalls");
    assert!(!more.no_severe_stalls);
    report.runs[1].loops = 0;
    assert!(assessment(&report, 4096).is_err());
}

#[test]
fn memory_goal_needs_a_median_win_and_guardrails() {
    let mut r = example(3);
    let metrics = assessment(&r, 4096).unwrap();
    assert_eq!(metrics.median_ram_percent, -15.);
    assert_eq!(metrics.median_fps_percent, -6.);
    for i in [1, 2, 5] {
        r.runs[i].loops = 2910;
    }
    assert_eq!(decide(&r, 4096), Ok("recommend"));
    for i in [1, 2, 5] {
        r.runs[i].working_set_bytes = 1800 * 1048576;
    }
    assert_eq!(decide(&r, 4096), Ok("recommend"));
    r.runs[1].working_set_bytes += 1;
    r.runs[2].working_set_bytes += 1;
    assert_eq!(decide(&r, 4096), Ok("target"));
    r.runs[1].working_set_bytes = 1900 * 1048576;
    r.runs[2].working_set_bytes = 2100 * 1048576;
    r.runs[5].working_set_bytes = 1800 * 1048576;
    assert_eq!(decide(&r, 4096), Ok("target"));
    r.runs[2].working_set_bytes += 1;
    assert_eq!(decide(&r, 4096), Ok("unstable"));
    r.runs[5].working_set_bytes = 0;
    assert_eq!(decide(&r, 4096), Err("metrics"));
}
