//! Staged waking: does memory wake when sight goes flat, and not on pure
//! noise? Judges the marks pinned in `docs/staging/README.md` and writes the
//! wake logs (`seed,region,step,reason`), error readings
//! (`seed,region,step,error`) and flat labels (`seed,region,step,label`).

use std::fs;
use std::process::ExitCode;
use std::thread;

use apprentice::facing::Stage;
use apprentice::judge::Interval;
use apprentice::staging::{Label, Mode, Region, Rule, Run, StagedLife, live_staged};

const USAGE: &str = "\
usage: staging [--from SEED] [--seeds N] [--steps S] [--judge] [--out DIR]
               [--window W] [--check C] [--eps E] [--hold H] [--low L] [--margin M]

Seeds FROM..FROM+N-1 (default 201..202, smoke; tune on --from 201 --seeds 10).
Lives S steps (default 20,000) in four settings: matching staged, matching
always-awake, turning staged (control) and pure noise staged. Prints each
seed's wake and labels; with --judge, judges the pinned marks (judge once
on --from 1501 --seeds 200). Writes DIR/{wakes,readings,flats}.csv
(default DIR: runs/staging).";

/// Memory must wake by this step for mark 1.
const BY: u64 = 10_000;
/// Mark 1 and 2: share of seeds, lower end at least this.
const SHARE: f64 = 0.90;
/// Mark 3: staged less always-awake one-ahead accuracy, lower end at least this.
const NO_WORSE: f64 = -0.02;

struct Args {
    from: u64,
    seeds: u64,
    steps: usize,
    judge: bool,
    out: String,
    rule: Rule,
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        from: 201,
        seeds: 2,
        steps: 20_000,
        judge: false,
        out: "runs/staging".into(),
        rule: Rule::default(),
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or(format!("{flag} needs a value"));
        let bad = |e: String| format!("{flag}: {e}");
        match flag.as_str() {
            "--from" => {
                a.from = value()?
                    .parse()
                    .map_err(|e: std::num::ParseIntError| bad(e.to_string()))?
            }
            "--seeds" => {
                a.seeds = value()?
                    .parse()
                    .map_err(|e: std::num::ParseIntError| bad(e.to_string()))?
            }
            "--steps" => {
                a.steps = value()?
                    .parse()
                    .map_err(|e: std::num::ParseIntError| bad(e.to_string()))?
            }
            "--window" => {
                a.rule.window = value()?
                    .parse()
                    .map_err(|e: std::num::ParseIntError| bad(e.to_string()))?
            }
            "--check" => {
                a.rule.check = value()?
                    .parse()
                    .map_err(|e: std::num::ParseIntError| bad(e.to_string()))?
            }
            "--hold" => {
                a.rule.hold = value()?
                    .parse()
                    .map_err(|e: std::num::ParseIntError| bad(e.to_string()))?
            }
            "--eps" => {
                a.rule.eps = value()?
                    .parse()
                    .map_err(|e: std::num::ParseFloatError| bad(e.to_string()))?
            }
            "--low" => {
                a.rule.low = value()?
                    .parse()
                    .map_err(|e: std::num::ParseFloatError| bad(e.to_string()))?
            }
            "--margin" => {
                a.rule.margin = value()?
                    .parse()
                    .map_err(|e: std::num::ParseFloatError| bad(e.to_string()))?
            }
            "--judge" => a.judge = true,
            "--out" => a.out = value()?,
            _ => return Err(format!("unknown flag {flag}")),
        }
    }
    if a.rule.check == 0 || a.rule.window < a.rule.check {
        return Err("--check must be at least 1 and no more than --window".into());
    }
    Ok(a)
}

/// One seed's four lives.
struct Seed {
    seed: u64,
    matching: Run,
    always: Run,
    turning: Run,
    noise: Run,
}

fn lives(a: &Args, seed: u64) -> Result<Seed, String> {
    let go = |stage, mode| {
        let mut life = StagedLife::new(stage, mode, a.steps);
        life.rule = a.rule;
        live_staged(&life, seed).map_err(|e| format!("seed {seed}: {e}"))
    };
    Ok(Seed {
        seed,
        matching: go(Stage::Matching, Mode::Staged)?,
        always: go(Stage::Matching, Mode::Always)?,
        turning: go(Stage::Turning, Mode::Staged)?,
        noise: go(Stage::Matching, Mode::Noise)?,
    })
}

fn run(a: &Args) -> Result<Vec<Seed>, String> {
    let seeds: Vec<u64> = (a.from..a.from + a.seeds).collect();
    let workers = thread::available_parallelism().map_or(4, |n| n.get());
    let chunk = seeds.len().div_ceil(workers).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = seeds
            .chunks(chunk)
            .map(|part| {
                s.spawn(move || {
                    part.iter()
                        .map(|&x| lives(a, x))
                        .collect::<Result<Vec<_>, _>>()
                })
            })
            .collect();
        let mut all = vec![];
        for h in handles {
            all.extend(h.join().map_err(|_| "a worker panicked".to_string())??);
        }
        Ok(all)
    })
}

fn label(l: Option<Label>) -> &'static str {
    match l {
        None => "birth",
        Some(Label::Mastered) => "mastered",
        Some(Label::Stuck) => "stuck",
        Some(Label::NoiseLimited) => "noise_limited",
    }
}

fn wake(run: &Run) -> String {
    match run.woke(Region::Memory) {
        Some(w) => format!("{} at {} ({})", "memory", w.step, label(w.because)),
        None => "no wake".into(),
    }
}

fn first_flat(run: &Run) -> String {
    match run.flats.first() {
        Some(f) => format!("{} at {}", label(Some(f.label)), f.step),
        None => "never flat".into(),
    }
}

fn print(rows: &[Seed]) {
    println!(
        "seed  matching                      turning                       noise                         one-ahead staged / always"
    );
    for r in rows {
        println!(
            "{:<5} {:<29} {:<29} {:<29} {:.3} / {:.3}",
            r.seed,
            format!("{}; flat {}", wake(&r.matching), first_flat(&r.matching)),
            format!("{}; flat {}", wake(&r.turning), first_flat(&r.turning)),
            format!("{}; flat {}", wake(&r.noise), first_flat(&r.noise)),
            r.matching.score.one.unwrap_or(f64::NAN),
            r.always.score.one.unwrap_or(f64::NAN),
        );
    }
}

fn judge(rows: &[Seed]) -> Result<(), String> {
    let n = rows.len();
    let err = |e: apprentice::judge::JudgeError| e.to_string();
    let woke = rows
        .iter()
        .filter(|r| {
            r.matching
                .woke(Region::Memory)
                .is_some_and(|w| w.step <= BY && w.because == Some(Label::Stuck))
        })
        .count();
    let one = Interval::share(woke, n).map_err(err)?;
    println!(
        "1 memory wakes on a stuck sight by step {BY}: {:.3} [{:.3}, {:.3}] (lower >= {SHARE}): {}; raw {woke}/{n}",
        one.mid,
        one.lo,
        one.hi,
        one.at_least(SHARE)
    );
    let quiet = rows
        .iter()
        .filter(|r| {
            r.noise.woke(Region::Memory).is_none()
                && r.noise.flats.iter().any(|f| f.label == Label::NoiseLimited)
                && r.noise.flats.iter().all(|f| f.label == Label::NoiseLimited)
        })
        .count();
    let two = Interval::share(quiet, n).map_err(err)?;
    println!(
        "2 pure noise: no wake and read noise-limited: {:.3} [{:.3}, {:.3}] (lower >= {SHARE}): {}; raw {quiet}/{n}",
        two.mid,
        two.lo,
        two.hi,
        two.at_least(SHARE)
    );
    let diffs: Vec<f64> = rows
        .iter()
        .filter_map(|r| Some(r.matching.score.one? - r.always.score.one?))
        .collect();
    let three = Interval::mean(&diffs).map_err(err)?;
    let mean = |f: fn(&Seed) -> Option<f64>| {
        let v: Vec<f64> = rows.iter().filter_map(f).collect();
        v.iter().sum::<f64>() / v.len().max(1) as f64
    };
    println!(
        "3 no regression, final one-ahead staged - always: {:+.4} [{:+.4}, {:+.4}] (lower >= {NO_WORSE}): {}; raw {:.3} -> {:.3}",
        three.mid,
        three.lo,
        three.hi,
        three.at_least(NO_WORSE),
        mean(|r| r.always.score.one),
        mean(|r| r.matching.score.one),
    );
    let turning_mastered = rows
        .iter()
        .filter(|r| {
            r.turning
                .flats
                .first()
                .is_some_and(|f| f.label == Label::Mastered)
        })
        .count();
    println!(
        "reported: turning (fully predictable) first flat is mastered on {turning_mastered}/{n}"
    );
    Ok(())
}

fn write(a: &Args, rows: &[Seed]) -> Result<(), String> {
    fs::create_dir_all(&a.out).map_err(|e| format!("{}: {e}", a.out))?;
    let (mut wakes, mut readings, mut flats) = (
        String::from("seed,world,region,step,reason\n"),
        String::from("seed,world,region,step,error\n"),
        String::from("seed,world,region,step,label\n"),
    );
    for r in rows {
        for (world, run) in [
            ("matching", &r.matching),
            ("always", &r.always),
            ("turning", &r.turning),
            ("noise", &r.noise),
        ] {
            for w in &run.wakes {
                wakes += &format!(
                    "{},{world},{:?},{},{}\n",
                    r.seed,
                    w.region,
                    w.step,
                    label(w.because)
                );
            }
            for x in &run.readings {
                readings += &format!(
                    "{},{world},{:?},{},{:.4}\n",
                    r.seed, x.region, x.step, x.error
                );
            }
            for f in &run.flats {
                flats += &format!(
                    "{},{world},{:?},{},{}\n",
                    r.seed,
                    f.region,
                    f.step,
                    label(Some(f.label))
                );
            }
        }
    }
    for (name, text) in [("wakes", wakes), ("readings", readings), ("flats", flats)] {
        let path = format!("{}/{name}.csv", a.out);
        fs::write(&path, text).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let a = match parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let result = run(&a).and_then(|rows| {
        print(&rows);
        write(&a, &rows)?;
        if a.judge { judge(&rows) } else { Ok(()) }
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
