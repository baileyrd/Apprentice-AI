//! Self-learned landmarks (card #511, D166-D169): does weighting squares that
//! never change more, when judging a map's fit, keep the home test, adaptation
//! and bush sleeps intact? Marks are in docs/recognition/README.md § Landmarks.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use apprentice::carry::{Plan, Row, rows};
use apprentice::judge::{Interval, seed_list};
use apprentice::life::{
    Answers, BUSH_STEPS, Life, Setting, home_test, home_trial, lives_under, trial_places,
};
use apprentice::memory::{Landmarks, Recall};

const USAGE: &str = "\
usage: landmarks [--seeds LIST] [--gain G] [--cap C] [--grid] [--out DIR]
       landmarks --merge DIR

Seeds as ranges (default 101-110, spent tuning seeds). Lives each seed with
landmarks off and on (gain G default 2, cap C default 8), paired. With --grid
runs the pinned tuning grid, gain 1,2,4 x cap 4,8,16, home test only (D169
picks by M1), and prints M1 for each.
Prints M1 home test wrong after 100 steps (raw), M2 carry arm E meals in the
first 1,000 steps, M3 bush meals and sleeps; writes DIR/landmarks.csv
(default DIR: runs/landmarks). --merge DIR reports from the shard files
DIR/*/landmarks.csv (judging shards), living no lives.";

type Error = Box<dyn std::error::Error>;

/// D15 hard limit: raw upper end of the paired home-test difference.
const HOME_LIMIT: f64 = 0.25;
/// D168 no-regression bar for M2 and M3.
const FLOOR: f64 = -0.05;
const GRID_GAIN: [f64; 3] = [1.0, 2.0, 4.0];
const GRID_CAP: [u32; 3] = [4, 8, 16];

struct Args {
    seeds: Vec<u64>,
    gain: f64,
    cap: u32,
    grid: bool,
    out: PathBuf,
    /// Report from shard CSVs already written, living no lives.
    merge: Option<PathBuf>,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut a = Args {
        seeds: seed_list("101-110")?,
        gain: 2.0,
        cap: 8,
        grid: false,
        out: PathBuf::from("runs/landmarks"),
        merge: None,
    };
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        if flag == "--grid" {
            a.grid = true;
            continue;
        }
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        let bad = || format!("bad {flag}: {value}");
        match flag.as_str() {
            "--seeds" => a.seeds = seed_list(value)?,
            "--gain" => a.gain = value.parse().map_err(|_| bad())?,
            "--cap" => a.cap = value.parse().map_err(|_| bad())?,
            "--out" => a.out = PathBuf::from(value),
            "--merge" => a.merge = Some(PathBuf::from(value)),
            _ => return Err(format!("unknown flag: {flag}")),
        }
    }
    if a.seeds.len() < 2 {
        return Err("--seeds needs at least 2 seeds for intervals".into());
    }
    if a.cap == 0 || a.gain < 0.0 {
        return Err("--cap must be positive and --gain not negative".into());
    }
    Ok(a)
}

/// One candidate's lives and carry rows next to the baseline's.
struct Run {
    off: Vec<Life>,
    on: Vec<Life>,
    carry_off: Vec<Row>,
    carry_on: Vec<Row>,
    /// Each seed's five home trials (home, changed home, three strangers).
    trials_off: Vec<Vec<Answers>>,
    trials_on: Vec<Vec<Answers>>,
}

/// One seed's home trials, answers kept per place (D168 reports the rules).
fn trials(setting: Setting, seed: u64) -> Result<Vec<Answers>, Box<dyn std::error::Error + Send>> {
    let one = |place| {
        let mut mind = setting.mind(seed);
        home_trial(&mut mind, place, seed)
            .map(|a| {
                a.unwrap_or(Answers {
                    asked: false,
                    last: false,
                })
            })
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send>)
    };
    trial_places().map(one).collect()
}

/// Home trials for every seed, one thread per seed.
fn all_trials(setting: Setting, seeds: &[u64]) -> Result<Vec<Vec<Answers>>, Error> {
    let out: Vec<_> = std::thread::scope(|s| {
        let hs: Vec<_> = seeds
            .iter()
            .map(|&seed| s.spawn(move || trials(setting, seed).map_err(|e| e.to_string())))
            .collect();
        hs.into_iter()
            .map(|h| h.join().unwrap_or(Err("a worker panicked".into())))
            .collect()
    });
    Ok(out.into_iter().collect::<Result<_, _>>()?)
}

fn run(seeds: &[u64], landmarks: Landmarks) -> Result<Run, Error> {
    let off = Recall::default();
    let on = Recall {
        landmarks: Some(landmarks),
        ..off
    };
    let lives = lives_under(seeds, &[off, on])?;
    let plan = Plan::baseline();
    Ok(Run {
        off: lives.iter().map(|l| l.1[0]).collect(),
        on: lives.iter().map(|l| l.1[1]).collect(),
        carry_off: rows(&plan, Setting::from(off), seeds)?,
        carry_on: rows(&plan, Setting::from(on), seeds)?,
        trials_off: all_trials(Setting::from(off), seeds)?,
        trials_on: all_trials(Setting::from(on), seeds)?,
    })
}

fn pct(i: &Interval) -> String {
    format!(
        "{:+.1}% [{:+.1}%, {:+.1}%]",
        100.0 * i.mid,
        100.0 * i.lo,
        100.0 * i.hi
    )
}

/// Everything one seed showed under one setting: the CSV's row, and what the
/// report reads (so a merged run and a direct run report the same way).
#[derive(Debug, Clone, PartialEq)]
struct Rec {
    seed: u64,
    /// Wrong home-test answers after 100 and 300 steps (of five trials).
    wrong: [u32; 2],
    bush_meals: u32,
    bush_sleeps: u32,
    /// Right answers: home, changed home, strangers (of 3), at 100 then 300.
    rules: [u32; 6],
    /// Carry arms E, P, M: meals in the first 1,000 steps, settle step.
    meals: [u32; 3],
    settle: [u32; 3],
}

const HEADER: &str = "seed,landmarks,home_wrong_100,home_wrong_300,bush_meals,bush_sleeps,home_100,changed_100,strangers_right_100,home_300,changed_300,strangers_right_300,carry_E_meals_1k,carry_P_meals_1k,carry_M_meals_1k,carry_E_settle,carry_P_settle,carry_M_settle";

impl Rec {
    fn line(&self, name: &str) -> String {
        let nums: Vec<String> = self
            .wrong
            .iter()
            .chain(&[self.bush_meals, self.bush_sleeps])
            .chain(&self.rules)
            .chain(&self.meals)
            .chain(&self.settle)
            .map(u32::to_string)
            .collect();
        format!("{},{name},{}", self.seed, nums.join(","))
    }

    /// A row of the CSV: its setting name ("off" or "on") and the record.
    fn parse(line: &str) -> Result<(String, Self), String> {
        let f: Vec<&str> = line.split(',').collect();
        if f.len() != 18 {
            return Err(format!("expected 18 fields: {line}"));
        }
        let n = |i: usize| {
            f[i].parse::<u32>()
                .map_err(|_| format!("bad field {i}: {line}"))
        };
        let seed = f[0]
            .parse::<u64>()
            .map_err(|_| format!("bad seed: {line}"))?;
        Ok((
            f[1].to_string(),
            Self {
                seed,
                wrong: [n(2)?, n(3)?],
                bush_meals: n(4)?,
                bush_sleeps: n(5)?,
                rules: [n(6)?, n(7)?, n(8)?, n(9)?, n(10)?, n(11)?],
                meals: [n(12)?, n(13)?, n(14)?],
                settle: [n(15)?, n(16)?, n(17)?],
            },
        ))
    }
}

/// The records of one setting from a run's lives, carry rows and trials.
fn recs(seeds: &[u64], lives: &[Life], carry: &[Row], trials: &[Vec<Answers>]) -> Vec<Rec> {
    let mut out = Vec::new();
    for (((&seed, l), c), t) in seeds.iter().zip(lives).zip(carry).zip(trials) {
        let strangers = |last: bool| {
            t[2..]
                .iter()
                .filter(|a| if last { a.last } else { a.asked })
                .count() as u32
        };
        let one = |i: usize, last: bool| u32::from(if last { t[i].last } else { t[i].asked });
        out.push(Rec {
            seed,
            wrong: [l.home.0, l.home.1],
            bush_meals: l.bush.meals,
            bush_sleeps: l.bush.sleeps,
            rules: [
                one(0, false),
                one(1, false),
                strangers(false),
                one(0, true),
                one(1, true),
                strangers(true),
            ],
            meals: std::array::from_fn(|i| c.arms[i].meals_first_1k),
            settle: std::array::from_fn(|i| c.arms[i].settle_step as u32),
        });
    }
    out
}

fn csv(off: &[Rec], on: &[Rec]) -> String {
    let lines = off
        .iter()
        .map(|r| r.line("off"))
        .chain(on.iter().map(|r| r.line("on")));
    std::iter::once(HEADER.to_string())
        .chain(lines)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// Merges shard CSVs: every `landmarks.csv` one level under `dir`, paired
/// off/on by seed in seed order. Refuses repeated or unpaired seeds.
fn merge(dir: &std::path::Path) -> Result<(Vec<Rec>, Vec<Rec>), Error> {
    let (mut off, mut on) = (Vec::new(), Vec::new());
    for entry in fs::read_dir(dir)? {
        let path = entry?.path().join("landmarks.csv");
        if !path.exists() {
            continue;
        }
        for line in fs::read_to_string(&path)?.lines().skip(1) {
            let (name, rec) = Rec::parse(line)?;
            match name.as_str() {
                "off" => off.push(rec),
                "on" => on.push(rec),
                other => return Err(format!("unknown setting {other}: {line}").into()),
            }
        }
    }
    off.sort_by_key(|r| r.seed);
    on.sort_by_key(|r| r.seed);
    let seeds = |v: &[Rec]| v.iter().map(|r| r.seed).collect::<Vec<_>>();
    let mut distinct = seeds(&off);
    distinct.dedup();
    if distinct.len() != off.len() || seeds(&off) != seeds(&on) {
        return Err("shards repeat seeds or off/on seeds differ".into());
    }
    Ok((off, on))
}

fn column(recs: &[Rec], f: impl Fn(&Rec) -> f64) -> Vec<f64> {
    recs.iter().map(f).collect()
}

/// Raw paired mean difference, on minus off.
fn raw(off: &[f64], on: &[f64]) -> Result<Interval, Error> {
    let d: Vec<f64> = off.iter().zip(on).map(|(b, t)| t - b).collect();
    Ok(Interval::mean(&d)?)
}

/// Prints the three marks; returns M1's raw interval.
fn report(off: &[Rec], on: &[Rec]) -> Result<Interval, Error> {
    let w = |k: usize| move |r: &Rec| f64::from(r.wrong[k]);
    let m1 = raw(&column(off, w(0)), &column(on, w(0)))?;
    println!(
        "M1 home wrong@100 on-off raw {:+.3} [{:+.3}, {:+.3}], upper <= {HOME_LIMIT}: {}",
        m1.mid,
        m1.lo,
        m1.hi,
        m1.at_most(HOME_LIMIT)
    );
    let l300 = raw(&column(off, w(1)), &column(on, w(1)))?;
    println!(
        "   (reported) wrong@300 raw {:+.3} [{:+.3}, {:+.3}]; mean wrong@100 off {:.3} on {:.3}",
        l300.mid,
        l300.lo,
        l300.hi,
        mean(&column(off, w(0))),
        mean(&column(on, w(0)))
    );
    let meals = |r: &Rec| f64::from(r.meals[0]);
    let (e_off, e_on) = (column(off, meals), column(on, meals));
    let m2 = Interval::change(&e_off, &e_on)?;
    println!(
        "M2 carry E meals first 1k {} (raw means {:.1} -> {:.1}), lower >= {FLOOR}: {}",
        pct(&m2),
        mean(&e_off),
        mean(&e_on),
        m2.at_least(FLOOR)
    );
    let bm = |r: &Rec| per_1k(r.bush_meals);
    let bs = |r: &Rec| per_1k(r.bush_sleeps);
    let m3m = Interval::change(&column(off, bm), &column(on, bm))?;
    let m3s = Interval::change(&column(off, bs), &column(on, bs))?;
    println!(
        "M3 bush meals per 1k {} : {}",
        pct(&m3m),
        m3m.at_least(FLOOR)
    );
    println!(
        "M3 bush sleeps per 1k {} (raw means {:.2} -> {:.2}), upper <= {}: {}",
        pct(&m3s),
        mean(&column(off, bs)),
        mean(&column(on, bs)),
        -FLOOR,
        m3s.at_most(-FLOOR)
    );
    diagnostics(off, on);
    Ok(m1)
}

/// Reported, not judged (D168): the three home rules, and carry arms P, M
/// meals and settle steps (arms in `ARMS` order: E, P, M).
fn diagnostics(off: &[Rec], on: &[Rec]) {
    for (name, recs) in [("off", off), ("on", on)] {
        let n = recs.len();
        let sum = |k: usize| recs.iter().map(|r| r.rules[k]).sum::<u32>();
        println!(
            "   home rules {name}@100: home {}/{n}, changed {}/{n}, strangers {}/{}; @300: home {}/{n}, changed {}/{n}, strangers {}/{}",
            sum(0),
            sum(1),
            sum(2),
            3 * n,
            sum(3),
            sum(4),
            sum(5),
            3 * n
        );
    }
    for (i, arm) in ["E", "P", "M"].iter().enumerate() {
        let col = |recs: &[Rec], f: fn(&Rec, usize) -> u32| -> f64 {
            mean(&recs.iter().map(|r| f64::from(f(r, i))).collect::<Vec<_>>())
        };
        let meals: fn(&Rec, usize) -> u32 = |r, i| r.meals[i];
        let settle: fn(&Rec, usize) -> u32 = |r, i| r.settle[i];
        println!(
            "   carry {arm}: meals first 1k {:.1} -> {:.1}, settle step {:.0} -> {:.0}",
            col(off, meals),
            col(on, meals),
            col(off, settle),
            col(on, settle)
        );
    }
}

/// A bush-test count as a rate per 1,000 steps (D168 pins per-1k rates).
fn per_1k(count: u32) -> f64 {
    f64::from(count) * 1_000.0 / BUSH_STEPS as f64
}

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

/// Home-test wrong after 100 steps, per seed, one thread each (D169 picks
/// by M1 alone, so the grid runs the home test only).
fn homes(seeds: &[u64], landmarks: Option<Landmarks>) -> Result<Vec<f64>, Error> {
    let setting = Setting::from(Recall {
        landmarks,
        ..Recall::default()
    });
    let rows: Vec<Result<f64, String>> = std::thread::scope(|s| {
        let hs: Vec<_> = seeds
            .iter()
            .map(|&seed| s.spawn(move || home_test(setting, seed)))
            .collect();
        hs.into_iter()
            .map(|h| match h.join() {
                Ok(Ok(((w, _), _))) => Ok(f64::from(w)),
                Ok(Err(e)) => Err(e.to_string()),
                Err(_) => Err("a worker panicked".into()),
            })
            .collect()
    });
    Ok(rows.into_iter().collect::<Result<_, _>>()?)
}

fn grid(seeds: &[u64]) -> Result<(), Error> {
    let off = homes(seeds, None)?;
    println!("off: mean wrong@100 {:.3}", mean(&off));
    for gain in GRID_GAIN {
        for cap in GRID_CAP {
            let on = homes(seeds, Some(Landmarks { gain, cap }))?;
            let m1 = raw(&off, &on)?;
            println!(
                "gain {gain} cap {cap}: wrong@100 {:.3}, on-off raw {:+.3} [{:+.3}, {:+.3}], limit: {}",
                mean(&on),
                m1.mid,
                m1.lo,
                m1.hi,
                m1.at_most(HOME_LIMIT)
            );
        }
    }
    Ok(())
}

fn execute(a: &Args) -> Result<(), Error> {
    if let Some(dir) = &a.merge {
        let (off, on) = merge(dir)?;
        println!(
            "landmarks merged: {} seeds from {}",
            off.len(),
            dir.display()
        );
        report(&off, &on)?;
        return Ok(());
    }
    if a.grid {
        return grid(&a.seeds);
    }
    let r = run(
        &a.seeds,
        Landmarks {
            gain: a.gain,
            cap: a.cap,
        },
    )?;
    println!(
        "landmarks gain {} cap {}, {} seeds",
        a.gain,
        a.cap,
        a.seeds.len()
    );
    let plan = (
        recs(&a.seeds, &r.off, &r.carry_off, &r.trials_off),
        recs(&a.seeds, &r.on, &r.carry_on, &r.trials_on),
    );
    report(&plan.0, &plan.1)?;
    fs::create_dir_all(&a.out)?;
    fs::write(a.out.join("landmarks.csv"), csv(&plan.0, &plan.1))?;
    Ok(())
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match parse(&raw) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = execute(&args) {
        eprintln!("landmarks: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
