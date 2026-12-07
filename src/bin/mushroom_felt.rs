//! Card #1701 step 2 (docs/mushroom-felt, D88): judged once, does the
//! mushroom taught from felt help the apprentice's shared life?
//!
//! M = mushroom on (no table, `Teach::Felt`, the tuned weight) against
//! P = off, paired per seed, both on `Drives::default()`, read by the marks
//! pinned in the doc.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use apprentice::judge::{Interval, Verdict, seed_list};
use apprentice::life::{Life, Measure, Setting, lives_under};
use apprentice::memory::Recall;
use apprentice::mushroom::{Graft, Teach};

const USAGE: &str = "\
usage: mushroom_felt --range LIST [--out DIR]

Compares M (mushroom taught from felt, weight 1.0) with P (off) on the
shared life for the seeds in LIST and prints each mark's interval. Only the
held-out block 2701-2900 is a judgment, with a reading; any other LIST
(e.g. spent 101-102) is a smoke run with no reading. Writes
DIR/judgment.csv or DIR/smoke.csv (default DIR: runs/mushroom-felt).";

type Error = Box<dyn std::error::Error>;

/// The pick of step 1's pinned tuning (docs/mushroom-felt § Results).
const TUNED: Graft = Graft {
    teach: Teach::Felt,
    weight: 1.0,
};

/// The held-out block D88 judges on, once.
const JUDGED: std::ops::RangeInclusive<u64> = 2701..=2900;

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

/// D15: at most +0.25 wrong per home test, raw, upper end.
const HOME_LIMIT: f64 = 0.25;

fn setting(mushroom: Option<Graft>) -> Setting {
    Setting {
        mushroom,
        ..Setting::from(Recall::default())
    }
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

/// One mark: prints its line, returns its verdict.
fn mark(
    name: &str,
    base: &[f64],
    test: &[f64],
    verdict: fn(&Interval) -> Verdict,
) -> Result<Verdict, Error> {
    let (c, raw) = paired(base, test)?;
    let v = verdict(&c);
    println!("{name}: {} -> {v}", shown(&c, &raw));
    Ok(v)
}

/// The worse of two verdicts: missed, then unclear, then met.
fn worst(a: Verdict, b: Verdict) -> Verdict {
    match (a, b) {
        (Verdict::Missed, _) | (_, Verdict::Missed) => Verdict::Missed,
        (Verdict::Unclear, _) | (_, Verdict::Unclear) => Verdict::Unclear,
        _ => Verdict::Met,
    }
}

/// The pinned reading (docs/mushroom-felt § Step 2): headline 1, guards 2-4.
fn reading(v1: Verdict, guards: Verdict, v3: Verdict) -> &'static str {
    if v3 == Verdict::Missed {
        return "Reading: 3 missed -> stays off (D15 hard limit)";
    }
    if guards == Verdict::Missed {
        return "Reading: a guard missed -> stays off; offer keep-as-experiment or delete";
    }
    if guards != Verdict::Met || v3 != Verdict::Met {
        return "Reading: a guard unclear, none missed -> stays off as an experiment setting";
    }
    match v1 {
        Verdict::Met => "Reading: all marks met -> recommend on by default (own PR, Nano's OK)",
        Verdict::Missed => {
            "Reading: headline missed, guards met -> stays off as an experiment setting"
        }
        Verdict::Unclear => {
            "Reading: headline unclear, guards met -> stays off as an experiment setting"
        }
    }
}

fn judge(seeds: &[u64], out: &PathBuf) -> Result<(), Error> {
    let lives = lives_under(seeds, &[setting(None), setting(Some(TUNED))])?;
    let arm = |i: usize, f: fn(&Life) -> f64| -> Vec<f64> {
        lives.iter().map(|(_, l)| f(&l[i])).collect()
    };
    let (first, last) = (seeds[0], seeds[seeds.len() - 1]);
    println!(
        "{:?}: M = {TUNED:?}; seeds {first}..{last} ({}), paired M vs P",
        Mode::of(seeds),
        seeds.len()
    );
    let v1 = mark(
        "1. headline: bush test sleeps <= -10%",
        &arm(0, |l| f64::from(l.bush.sleeps)),
        &arm(1, |l| f64::from(l.bush.sleeps)),
        |i| i.at_most(-0.10),
    )?;
    println!("2. each at most +10%:");
    let guards: [Measure; 4] = [
        ("   bush upbringing sleeps", |l| {
            f64::from(l.raised_sleeps(false))
        }),
        ("   barren test sleeps", |l| f64::from(l.barren.sleeps)),
        ("   barren upbringing sleeps", |l| {
            f64::from(l.raised_sleeps(true))
        }),
        ("   home-test wrong (100 steps)", |l| f64::from(l.home.0)),
    ];
    let mut v2 = Verdict::Met;
    for (name, f) in guards {
        v2 = worst(v2, mark(name, &arm(0, f), &arm(1, f), |i| i.at_most(0.10))?);
    }
    let home = |l: &Life| f64::from(l.home.0);
    let diffs: Vec<f64> = arm(1, home)
        .iter()
        .zip(arm(0, home))
        .map(|(t, b)| t - b)
        .collect();
    let raw = Interval::mean(&diffs)?;
    let v3 = raw.at_most(HOME_LIMIT);
    println!(
        "3. D15 home-test wrong, raw M - P {:+.3} [{:+.3}, {:+.3}], upper <= +{HOME_LIMIT} -> {v3}",
        raw.mid, raw.lo, raw.hi
    );
    let v4 = mark(
        "4. bush test meals >= -10%",
        &arm(0, |l| f64::from(l.bush.meals)),
        &arm(1, |l| f64::from(l.bush.meals)),
        |i| i.at_least(-0.10),
    )?;

    println!("Reported only, M vs P:");
    let shared: [Measure; 4] = [
        ("barren meals", |l| f64::from(l.barren.meals)),
        ("home-test wrong (300 steps)", |l| f64::from(l.home.1)),
        ("bush futile eats", |l| f64::from(l.bush.futile)),
        ("barren false hopes", |l| f64::from(l.barren.hopes)),
    ];
    for (name, f) in shared {
        let (c, raw) = paired(&arm(0, f), &arm(1, f))?;
        println!("  {name}: {}", shown(&c, &raw));
    }

    let mode = Mode::of(seeds);
    match mode {
        Mode::Judgment => println!("{}", reading(v1, worst(v2, v4), v3)),
        Mode::Smoke => println!("Smoke run, not the judged block {JUDGED:?}: no reading"),
    }
    fs::create_dir_all(out)?;
    fs::write(out.join(mode.csv()), csv(&lives))?;
    Ok(())
}

fn csv(lives: &[(u64, Vec<Life>)]) -> String {
    let mut out = String::from(
        "seed,arm,bush_sleeps,bush_raised_sleeps,barren_sleeps,barren_raised_sleeps,home_wrong_100,home_wrong_300,bush_meals,barren_meals,bush_futile\n",
    );
    for (seed, ls) in lives {
        for (l, name) in ls.iter().zip(["P", "M"]) {
            out.push_str(&format!(
                "{seed},{name},{},{},{},{},{},{},{},{},{}\n",
                l.bush.sleeps,
                l.raised_sleeps(false),
                l.barren.sleeps,
                l.raised_sleeps(true),
                l.home.0,
                l.home.1,
                l.bush.meals,
                l.barren.meals,
                l.bush.futile,
            ));
        }
    }
    out
}

fn execute(args: &[String]) -> Result<(), Error> {
    let mut range = None;
    let mut out = PathBuf::from("runs/mushroom-felt");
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
        eprintln!("mushroom_felt: {e}\n\n{USAGE}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use Verdict::{Met, Missed, Unclear};

    #[test]
    fn recommends_on_only_when_every_mark_is_met() {
        assert!(reading(Met, Met, Met).contains("recommend on"));
        assert!(!reading(Met, Met, Unclear).contains("recommend on"));
        assert!(!reading(Unclear, Met, Met).contains("recommend on"));
        assert!(reading(Met, Met, Missed).contains("D15"));
        assert!(reading(Met, Missed, Met).contains("guard missed"));
    }

    #[test]
    fn a_missed_headline_reads_as_missed() {
        let r = reading(Missed, Met, Met);
        assert!(r.contains("headline missed") && !r.contains("recommend on"));
        assert!(reading(Unclear, Met, Met).contains("headline unclear"));
        assert!(!reading(Met, Unclear, Met).contains("recommend on"));
    }

    #[test]
    fn only_the_exact_held_out_block_is_a_judgment() {
        let block: Vec<u64> = JUDGED.collect();
        assert_eq!(Mode::of(&block), Mode::Judgment);
        assert_eq!(Mode::of(&[101, 102]), Mode::Smoke);
        assert_eq!(Mode::of(&block[1..]), Mode::Smoke);
        let mut more = block.clone();
        more.push(2901);
        assert_eq!(Mode::of(&more), Mode::Smoke);
        assert_ne!(Mode::Smoke.csv(), Mode::Judgment.csv());
    }
}
