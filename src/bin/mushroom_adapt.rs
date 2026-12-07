//! Card #1702 (docs/changing-world, D92): when the world changes partway
//! through a life, does the felt-taught mushroom still not hurt?
//!
//! Each life: 20,000 bush steps, then all the food moves (F) or half the
//! walls move (W), then 10,000 steps. M = mushroom on (`Teach::Felt`, weight
//! 1.0) against P = off, paired per seed, read by the six pinned guards.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use apprentice::adaptation::{self, Change, Recovery, Setup};
use apprentice::judge::{Interval, Verdict, seed_list};
use apprentice::life::{self, Learner, Setting};
use apprentice::memory::Recall;
use apprentice::mushroom::{Graft, Teach};
use apprentice::sim::Event;

const USAGE: &str = "\
usage: mushroom_adapt --range LIST [--out DIR]

Compares M (mushroom taught from felt, weight 1.0) with P (off) after food
moves and after walls move, for the seeds in LIST, and prints each guard's
interval. Only the held-out block 2901-3100 is a judgment, with a reading;
any other LIST (e.g. spent 101-102) is a smoke run with no reading. Writes
DIR/judgment.csv or DIR/smoke.csv (default DIR: runs/changing-world).";

type Error = Box<dyn std::error::Error>;

/// The candidate judged on #1701 (docs/mushroom-felt).
const TUNED: Graft = Graft {
    teach: Teach::Felt,
    weight: 1.0,
};

/// The held-out block D92 judges on, once.
const JUDGED: std::ops::RangeInclusive<u64> = 2901..=3100;

const WARMUP: usize = 20_000;
const AFTER: usize = 10_000;
/// Width of the windows after the change.
const WINDOW: usize = 2_000;
const WINDOWS: usize = AFTER / WINDOW;
/// Steps to adapt counted for a life that never adapts.
const NEVER: usize = AFTER + 1;

/// A judgment on exactly `JUDGED`, or a smoke run on anything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Smoke,
    Judgment,
}

impl Mode {
    fn of(seeds: &[u64]) -> Self {
        if seeds.iter().copied().eq(JUDGED) {
            Self::Judgment
        } else {
            Self::Smoke
        }
    }

    fn csv(self) -> &'static str {
        match self {
            Self::Smoke => "smoke.csv",
            Self::Judgment => "judgment.csv",
        }
    }
}

/// One window of steps after the change.
#[derive(Debug, Default, Clone, Copy)]
struct Window {
    sleeps: u32,
    meals: u32,
    futile: u32,
}

/// The mushroom's weights: mean approach, mean avoid, share of approach at 0.
#[derive(Debug, Default, Clone, Copy)]
struct Weights {
    approach: f64,
    avoid: f64,
    dead: f64,
}

fn weights(mind: &Learner) -> Weights {
    let Some(w) = mind.wired() else {
        return Weights::default();
    };
    let (ap, av) = w.weights();
    let n = ap.len().max(1) as f64;
    Weights {
        approach: ap.iter().sum::<f64>() / n,
        avoid: av.iter().sum::<f64>() / n,
        dead: ap.iter().filter(|&&x| x == 0.0).count() as f64 / n,
    }
}

/// What one life after one change showed.
#[derive(Debug, Clone, Copy)]
struct Life {
    recovery: Recovery,
    first_meal: Option<usize>,
    windows: [Window; WINDOWS],
    at_change: Weights,
    at_end: Weights,
}

impl Life {
    fn steps(&self) -> f64 {
        self.recovery.both.unwrap_or(NEVER) as f64
    }
}

fn setting(mushroom: Option<Graft>) -> Setting {
    Setting {
        mushroom,
        ..Setting::from(Recall::default())
    }
}

fn live(seed: u64, change: Change, mushroom: Option<Graft>) -> Result<Life, Error> {
    let setup = Setup {
        config: life::bushes(),
        seed,
        warmup: WARMUP,
        after: AFTER,
        ..Setup::for_change(change)
    };
    let mut mind = setting(mushroom).mind(seed);
    let mut windows = [Window::default(); WINDOWS];
    let mut at_change = Weights::default();
    let trace = adaptation::run_watched(&setup, &mut mind, |m, _, step, t| {
        if t + 1 == WARMUP {
            at_change = weights(m);
        }
        let Some(w) = t.checked_sub(WARMUP).map(|k| &mut windows[k / WINDOW]) else {
            return;
        };
        w.sleeps += u32::from(step.outcome.slept);
        w.meals += u32::from(step.outcome.event == Event::Ate);
        w.futile += u32::from(step.outcome.event == Event::AteNothing);
    })?;
    Ok(Life {
        recovery: adaptation::recovery(&trace, setup.floor_window, setup.trail),
        first_meal: trace.first_meal,
        windows,
        at_change,
        at_end: weights(&mind),
    })
}

/// Each seed's lives: per change (F, W), per arm (P, M).
type Lives = Vec<(u64, [[Life; 2]; 2])>;

const CHANGES: [Change; 2] = [Change::Food, Change::Walls];

fn lives(seeds: &[u64]) -> Result<Lives, Error> {
    let one = |seed: u64| -> Result<(u64, [[Life; 2]; 2]), String> {
        let pair = |c: Change| -> Result<[Life; 2], String> {
            let p = live(seed, c, None).map_err(|e| e.to_string())?;
            let m = live(seed, c, Some(TUNED)).map_err(|e| e.to_string())?;
            Ok([p, m])
        };
        Ok((seed, [pair(CHANGES[0])?, pair(CHANGES[1])?]))
    };
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let chunk = seeds.len().div_ceil(workers).max(1);
    let parts: Vec<Result<Vec<_>, String>> = std::thread::scope(|scope| {
        let handles: Vec<_> = seeds
            .chunks(chunk)
            .map(|part| scope.spawn(move || part.iter().map(|&s| one(s)).collect()))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or(Err("a worker thread panicked".into())))
            .collect()
    });
    let mut all = Vec::with_capacity(seeds.len());
    for part in parts {
        all.extend(part?);
    }
    Ok(all)
}

/// Typical change M vs P of paired `base`/`test`, and the raw mean
/// difference.
fn paired(base: &[f64], test: &[f64]) -> Result<(Interval, Interval), Error> {
    let diffs: Vec<f64> = test.iter().zip(base).map(|(t, b)| t - b).collect();
    Ok((Interval::change(base, test)?, Interval::mean(&diffs)?))
}

fn shown(i: &Interval, raw: &Interval) -> String {
    format!(
        "{:+.1}% [{:+.1}%, {:+.1}%], raw {:+.2} [{:+.2}, {:+.2}]",
        100.0 * i.mid,
        100.0 * i.lo,
        100.0 * i.hi,
        raw.mid,
        raw.lo,
        raw.hi
    )
}

/// The worse of two verdicts: missed, then unclear, then met.
fn worst(a: Verdict, b: Verdict) -> Verdict {
    match (a, b) {
        (Verdict::Missed, _) | (_, Verdict::Missed) => Verdict::Missed,
        (Verdict::Unclear, _) | (_, Verdict::Unclear) => Verdict::Unclear,
        _ => Verdict::Met,
    }
}

/// The pinned reading (docs/changing-world § Marks): six guards, no headline.
fn reading(all: Verdict) -> &'static str {
    match all {
        Verdict::Met => {
            "Reading: all six guards met -> concern not borne out; the flip may be offered (own PR, Nano's OK)"
        }
        Verdict::Missed => {
            "Reading: a guard missed -> stays off, not yet; offer the recovery mechanism (D87 candidate 2) next"
        }
        Verdict::Unclear => {
            "Reading: a guard unclear, none missed -> stays off, not yet; offer the recovery mechanism (D87 candidate 2) next"
        }
    }
}

/// A per-life measure.
type Measure = fn(&Life) -> f64;

/// A pinned guard: name, change index (0 = F, 1 = W), measure, verdict rule.
type Guard = (&'static str, usize, Measure, fn(&Interval) -> Verdict);

fn judge(seeds: &[u64], out: &PathBuf) -> Result<(), Error> {
    let all = lives(seeds)?;
    let mode = Mode::of(seeds);
    let arm = |c: usize, i: usize, f: Measure| -> Vec<f64> {
        all.iter().map(|(_, l)| f(&l[c][i])).collect()
    };
    let (first, last) = (seeds[0], seeds[seeds.len() - 1]);
    println!(
        "{mode:?}: M = {TUNED:?}; seeds {first}..{last} ({}), paired M vs P; \
         {WARMUP} bush steps, then the change, then {AFTER}",
        seeds.len()
    );
    let up10 = |i: &Interval| i.at_most(0.10);
    let down10 = |i: &Interval| i.at_least(-0.10);
    let marks: [Guard; 6] = [
        ("1. F steps to adapt <= +10%", 0, Life::steps, up10),
        (
            "2. F sleeps 1-2,000 <= +10%",
            0,
            |l| f64::from(l.windows[0].sleeps),
            up10,
        ),
        (
            "3. F meals 1-2,000 >= -10%",
            0,
            |l| f64::from(l.windows[0].meals),
            down10,
        ),
        (
            "4. F sleeps 8,001-10,000 <= +10%",
            0,
            |l| f64::from(l.windows[WINDOWS - 1].sleeps),
            up10,
        ),
        ("5. W steps to adapt <= +10%", 1, Life::steps, up10),
        (
            "6. W sleeps 1-2,000 <= +10%",
            1,
            |l| f64::from(l.windows[0].sleeps),
            up10,
        ),
    ];
    let mut verdict = Verdict::Met;
    let mut ahead = vec![];
    for (k, (name, c, f, v)) in marks.into_iter().enumerate() {
        let (i, raw) = paired(&arm(c, 0, f), &arm(c, 1, f))?;
        let got = v(&i);
        verdict = worst(verdict, got);
        if k < 2 && i.hi < 0.0 {
            ahead.push(name);
        }
        println!("{name}: {} -> {got}", shown(&i, &raw));
    }

    println!("Reported only, M vs P:");
    for (c, change) in CHANGES.iter().enumerate() {
        for w in 0..WINDOWS {
            let f = |i: usize| -> Vec<f64> {
                all.iter()
                    .map(|(_, l)| f64::from(l[c][i].windows[w].futile))
                    .collect()
            };
            let (i, raw) = paired(&f(0), &f(1))?;
            println!(
                "  {change:?} futile eats {}-{}: {}",
                w * WINDOW + 1,
                (w + 1) * WINDOW,
                shown(&i, &raw)
            );
        }
        let never = |i: usize| {
            all.iter()
                .filter(|(_, l)| l[c][i].recovery.both.is_none())
                .count()
        };
        let floor = all
            .iter()
            .filter(|(_, l)| l[c][0].recovery.both == Some(setup_trail()))
            .count();
        println!(
            "  {change:?} never adapted: P {} / M {} of {}; P at the {}-step floor: {floor}",
            never(0),
            never(1),
            all.len(),
            setup_trail()
        );
        for (label, f) in [
            (
                "by surprise alone",
                (|l: &Life| l.recovery.surprise.unwrap_or(NEVER) as f64) as Measure,
            ),
            ("by map alone", |l: &Life| {
                l.recovery.map.unwrap_or(NEVER) as f64
            }),
            ("first meal", |l: &Life| {
                l.first_meal.unwrap_or(NEVER) as f64
            }),
        ] {
            let (i, raw) = paired(&arm(c, 0, f), &arm(c, 1, f))?;
            println!("  {change:?} steps {label}: {}", shown(&i, &raw));
        }
        let mean = |f: fn(&Life) -> f64| arm(c, 1, f).iter().sum::<f64>() / all.len().max(1) as f64;
        println!(
            "  {change:?} M weights at change: approach {:.3}, avoid {:.3}, dead {:.3}; at end: approach {:.3}, avoid {:.3}, dead {:.3}",
            mean(|l| l.at_change.approach),
            mean(|l| l.at_change.avoid),
            mean(|l| l.at_change.dead),
            mean(|l| l.at_end.approach),
            mean(|l| l.at_end.avoid),
            mean(|l| l.at_end.dead),
        );
    }

    match mode {
        Mode::Judgment => {
            println!("{}", reading(verdict));
            if !ahead.is_empty() {
                println!("Pulls ahead after the change: {}", ahead.join("; "));
            }
        }
        Mode::Smoke => println!("Smoke run, not the judged block {JUDGED:?}: no reading"),
    }
    fs::create_dir_all(out)?;
    fs::write(out.join(mode.csv()), csv(&all))?;
    Ok(())
}

/// The adaptation floor: the earliest a life can count as adapted.
fn setup_trail() -> usize {
    Setup::default().trail
}

fn csv(all: &Lives) -> String {
    let mut out = String::from(
        "seed,change,arm,steps,surprise_steps,map_steps,first_meal,sleeps_1,meals_1,futile_1,sleeps_5,futile_5\n",
    );
    let opt = |x: Option<usize>| x.map_or(String::from("never"), |v| v.to_string());
    for (seed, l) in all {
        for (c, change) in CHANGES.iter().enumerate() {
            for (i, name) in ["P", "M"].iter().enumerate() {
                let x = &l[c][i];
                let (w0, w4) = (x.windows[0], x.windows[WINDOWS - 1]);
                out.push_str(&format!(
                    "{seed},{change:?},{name},{},{},{},{},{},{},{},{},{}\n",
                    opt(x.recovery.both),
                    opt(x.recovery.surprise),
                    opt(x.recovery.map),
                    opt(x.first_meal),
                    w0.sleeps,
                    w0.meals,
                    w0.futile,
                    w4.sleeps,
                    w4.futile,
                ));
            }
        }
    }
    out
}

fn execute(args: &[String]) -> Result<(), Error> {
    let mut range = None;
    let mut out = PathBuf::from("runs/changing-world");
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--range" => range = Some(seed_list(value)?),
            "--out" => out = PathBuf::from(value),
            _ => return Err(format!("unknown flag: {flag}").into()),
        }
    }
    let seeds = range.ok_or("--range is required")?;
    if seeds.len() < 2 {
        return Err("--range needs at least 2 seeds".into());
    }
    judge(&seeds, &out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if let Err(e) = execute(&args) {
        eprintln!("mushroom_adapt: {e}\n\n{USAGE}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use Verdict::{Met, Missed, Unclear};

    #[test]
    fn only_the_exact_held_out_block_is_a_judgment() {
        let block: Vec<u64> = JUDGED.collect();
        assert_eq!(Mode::of(&block), Mode::Judgment);
        assert_eq!(Mode::of(&[101, 102]), Mode::Smoke);
        assert_eq!(Mode::of(&block[1..]), Mode::Smoke);
        assert_ne!(Mode::Smoke.csv(), Mode::Judgment.csv());
    }

    #[test]
    fn offers_the_flip_only_when_every_guard_is_met() {
        assert!(reading(Met).contains("flip may be offered"));
        assert!(reading(Unclear).contains("not yet"));
        assert!(reading(Missed).contains("not yet"));
        assert_eq!(worst(Met, Unclear), Unclear);
        assert_eq!(worst(Unclear, Missed), Missed);
    }

    #[test]
    fn a_life_that_never_adapts_counts_as_after_plus_one() {
        let life = Life {
            recovery: Recovery {
                floor: 0.0,
                baseline_accuracy: 0.0,
                surprise: None,
                map: None,
                both: None,
            },
            first_meal: None,
            windows: [Window::default(); WINDOWS],
            at_change: Weights::default(),
            at_end: Weights::default(),
        };
        assert_eq!(life.steps(), (AFTER + 1) as f64);
    }
}
