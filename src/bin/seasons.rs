//! The seasons world through the transfer harness (docs/seasons, card
//! #1708, D133–D139): four seasons worlds, then an unseen seasons world,
//! seven arms per seed. Prints each arm's meals and anticipation, the three
//! pinned marks (a preview on spent seeds, never a verdict), and the
//! tuning's viability check (D140): does a newborn in the unseen world sleep
//! at most twice as much as a newborn in a bushes world?

use std::fs;
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::process::ExitCode;

use apprentice::carry::{ARMS, Arm};
use apprentice::judge::{Interval, Verdict, seed_list};
use apprentice::life::{self, Learner, Setting};
use apprentice::memory::Recall;
use apprentice::seasons::{SeasonRow, plan, rows};
use apprentice::sim::{Config, Seasons, SimError};

const USAGE: &str = "\
usage: seasons [--seeds LIST] [--length STEPS] [--out DIR]

Seeds as ranges (default 101-102, smoke; tuning is 101-110, D138). Season
length defaults to 250 (D134); tuning tries 150, 250 and 400. Writes
DIR/seasons.csv (default DIR: runs/seasons). Marks print as a verdict only
on the judging block 3901-4100 (D143); elsewhere as a preview.";

/// The judging block, Nano's OK 2026-12-07 (D143): judged once.
const JUDGED: Option<std::ops::RangeInclusive<u64>> = Some(3901..=4100);
/// Mark (a): E vs N meals, first 1,000 steps, at least +10%.
const TRANSFER: f64 = 0.10;
/// Mark (b): E vs N latency, first 1,000 steps, at most −10%.
const ANTICIPATE: f64 = -0.10;
/// Mark (c): E vs M meals within ±10%.
const MAP_BAND: f64 = 0.10;
/// Viable: a newborn sleeps at most this many times a bushes newborn (D140).
const VIABLE: f64 = 2.0;
/// Steps of the unseen world and of the newborn references.
const STEPS: usize = 6_000;

type Error = Box<dyn std::error::Error>;

struct Args {
    seeds: Vec<u64>,
    length: NonZeroU64,
    out: PathBuf,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut seeds = seed_list("101-102")?;
    let mut length = life::SEASONS.length;
    let mut out = PathBuf::from("runs/seasons");
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        let bad = || format!("bad value for {flag}: {value}");
        match flag.as_str() {
            "--seeds" => seeds = seed_list(value)?,
            "--length" => length = value.parse().map_err(|_| bad())?,
            "--out" => out = PathBuf::from(value),
            _ => return Err(format!("unknown flag: {flag}")),
        }
    }
    if seeds.len() < 2 {
        return Err("--seeds needs at least 2 seeds for intervals".into());
    }
    Ok(Args { seeds, length, out })
}

fn world(length: NonZeroU64) -> Config {
    Config {
        seasons: Some(Seasons {
            length,
            ..life::SEASONS
        }),
        ..life::seasons()
    }
}

fn at(arm: Arm) -> usize {
    ARMS.iter().position(|&a| a == arm).unwrap_or(0)
}

fn meals(r: &SeasonRow, arm: Arm) -> f64 {
    f64::from(r.row.arms[at(arm)].meals_first_1k)
}

fn latency(r: &SeasonRow, arm: Arm) -> f64 {
    r.arms[at(arm)].latency_first_1k
}

fn column(rows: &[SeasonRow], arm: Arm, f: fn(&SeasonRow, Arm) -> f64) -> Vec<f64> {
    rows.iter().map(|r| f(r, arm)).collect()
}

/// Typical change of `xs` against `base`, with the raw difference, as text.
fn versus(base: &[f64], xs: &[f64]) -> Result<(String, Interval), Error> {
    let change = Interval::change(base, xs)?;
    let diffs: Vec<f64> = xs.iter().zip(base).map(|(x, b)| x - b).collect();
    let raw = Interval::mean(&diffs)?;
    let text = format!(
        "{:+.0}% [{:+.0}%, {:+.0}%], raw {:+.2} [{:+.2}, {:+.2}]",
        100.0 * change.mid,
        100.0 * change.lo,
        100.0 * change.hi,
        raw.mid,
        raw.lo,
        raw.hi
    );
    Ok((text, change))
}

/// Mark (c): met inside ±`MAP_BAND`, missed wholly outside, else unclear.
fn within(change: &Interval) -> Verdict {
    if change.lo >= -MAP_BAND && change.hi <= MAP_BAND {
        Verdict::Met
    } else if change.lo > MAP_BAND || change.hi < -MAP_BAND {
        Verdict::Missed
    } else {
        Verdict::Unclear
    }
}

fn csv(rows: &[SeasonRow]) -> String {
    let mut out = String::from(
        "seed,arm,meals_first_1k,meals,sleeps_first_1k,sleeps,settle_step,\
         turns_first_1k,latency_first_1k,ready_first_1k,turns,latency,ready,chance\n",
    );
    for r in rows {
        for ((arm, u), a) in ARMS.iter().zip(&r.row.arms).zip(&r.arms) {
            out.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
                r.row.seed,
                arm.name(),
                u.meals_first_1k,
                u.meals,
                u.sleeps_first_1k,
                u.sleeps,
                u.settle_step,
                a.turns_first_1k,
                a.latency_first_1k,
                a.ready_first_1k,
                a.turns,
                a.latency,
                a.ready,
                a.chance
            ));
        }
    }
    out
}

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

/// Mean sleeps per 1,000 steps of a newborn living `world` on each seed's
/// unseen-world seed: the tuning's viability yardstick (D140).
fn newborn_level(world: &Config, seeds: &[u64]) -> Result<f64, SimError> {
    let offset = life::test_offset(&life::seasons());
    let setting = Setting::from(Recall::default());
    let mut sleeps = Vec::with_capacity(seeds.len());
    for &seed in seeds {
        let mut mind: Learner = setting.mind(seed);
        let stay = life::live(&mut mind, world.clone(), seed + offset, STEPS)?;
        sleeps.push(f64::from(stay.sleeps) * 1_000.0 / STEPS as f64);
    }
    Ok(mean(&sleeps))
}

fn arms_table(rows: &[SeasonRow]) -> Result<(), Error> {
    let newborn = column(rows, Arm::Newborn, meals);
    let experienced = column(rows, Arm::Experienced, meals);
    println!("arm  meals 1k  latency 1k  ready 1k  sleeps/1k  meals vs E");
    for arm in ARMS {
        let m = mean(&column(rows, arm, meals));
        let l = mean(&column(rows, arm, latency));
        let ready = mean(
            &rows
                .iter()
                .map(|r| r.arms[at(arm)].ready_first_1k)
                .collect::<Vec<_>>(),
        );
        let sleeps = mean(
            &rows
                .iter()
                .map(|r| f64::from(r.row.arms[at(arm)].sleeps))
                .collect::<Vec<_>>(),
        );
        let vs = match arm {
            Arm::Experienced => String::new(),
            _ => versus(&experienced, &column(rows, arm, meals))?.0,
        };
        println!(
            "{:<4} {m:>8.1}  {l:>10.1}  {ready:>8.2}  {:>9.2}  {vs}",
            arm.name(),
            sleeps * 1_000.0 / STEPS as f64
        );
    }
    let chance = mean(
        &rows
            .iter()
            .map(|r| r.arms[at(Arm::Newborn)].chance)
            .collect::<Vec<_>>(),
    );
    println!(
        "ready chance level {chance:.2}; newborn meals mean {:.1}",
        mean(&newborn)
    );
    Ok(())
}

fn marks(rows: &[SeasonRow], judged: bool) -> Result<(), Error> {
    let n_meals = column(rows, Arm::Newborn, meals);
    let e_meals = column(rows, Arm::Experienced, meals);
    let m_meals = column(rows, Arm::Maps, meals);
    let (a_text, a) = versus(&n_meals, &e_meals)?;
    let (b_text, b) = versus(
        &column(rows, Arm::Newborn, latency),
        &column(rows, Arm::Experienced, latency),
    )?;
    let (c_text, c) = versus(&e_meals, &m_meals)?;
    let label = if judged {
        "verdict"
    } else {
        "preview, not a verdict"
    };
    println!("marks ({label}):");
    println!(
        "  (a) E vs N meals 1k ≥ +10%: {a_text}: {:?}",
        a.at_least(TRANSFER)
    );
    println!(
        "  (b) E vs N latency 1k ≤ −10%: {b_text}: {:?}",
        b.at_most(ANTICIPATE)
    );
    println!(
        "  (c) M vs E meals 1k within ±10%: {c_text}: {:?}",
        within(&c)
    );
    Ok(())
}

/// A run is the verdict only on exactly the judging block, in order, at the
/// pinned season length (D137, D142, D144); anything else is a preview.
fn is_verdict(seeds: &[u64], length: NonZeroU64) -> bool {
    JUDGED.is_some_and(|block| seeds.iter().copied().eq(block)) && length == life::SEASONS.length
}

fn execute(args: &Args) -> Result<(), Error> {
    let plan = plan(world(args.length))?;
    let rows = rows(&plan, Setting::from(Recall::default()), &args.seeds)?;
    let (first, last) = (args.seeds[0], args.seeds[args.seeds.len() - 1]);
    println!(
        "seasons: {} seeds ({first}..{last}), season length {}, unseen world {STEPS} steps",
        args.seeds.len(),
        args.length
    );
    arms_table(&rows)?;
    let judged = is_verdict(&args.seeds, args.length);
    marks(&rows, judged)?;
    let newborn = rows
        .iter()
        .map(|r| f64::from(r.row.arms[at(Arm::Newborn)].sleeps))
        .collect::<Vec<_>>();
    let n_level = mean(&newborn) * 1_000.0 / STEPS as f64;
    let bushes = newborn_level(&life::bushes(), &args.seeds)?;
    let barren = newborn_level(&life::barren(), &args.seeds)?;
    let viable = if n_level <= VIABLE * bushes {
        "viable"
    } else {
        "not viable"
    };
    println!(
        "viability (D140): newborn sleeps/1k {n_level:.2} vs {VIABLE}x bushes newborn {bushes:.2}: \
         {viable} (barren newborn {barren:.2}, context only)"
    );
    fs::create_dir_all(&args.out)?;
    fs::write(args.out.join("seasons.csv"), csv(&rows))?;
    Ok(())
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match parse(&raw) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match execute(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("seasons: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn iv(lo: f64, hi: f64) -> Interval {
        Interval {
            lo,
            mid: (lo + hi) / 2.0,
            hi,
        }
    }

    #[test]
    fn only_the_whole_block_at_the_pinned_length_is_a_verdict() {
        let block: Vec<u64> = (3901..=4100).collect();
        let pinned = life::SEASONS.length;
        let other = NonZeroU64::new(400).unwrap();
        assert!(is_verdict(&block, pinned));
        assert!(!is_verdict(&block[..100], pinned), "a subset is a preview");
        assert!(!is_verdict(&block, other), "another length is a preview");
        assert!(!is_verdict(&[101, 102], pinned));
    }

    #[test]
    fn mark_c_is_met_only_wholly_inside_the_band() {
        assert_eq!(within(&iv(-0.05, 0.08)), Verdict::Met);
        assert_eq!(within(&iv(-0.15, 0.05)), Verdict::Unclear);
        assert_eq!(within(&iv(-0.30, -0.12)), Verdict::Missed);
        assert_eq!(within(&iv(0.11, 0.20)), Verdict::Missed);
    }

    #[test]
    fn flags_parse_and_a_zero_length_is_refused() {
        let a = parse(&[
            "--seeds".into(),
            "101-110".into(),
            "--length".into(),
            "400".into(),
        ])
        .unwrap();
        assert_eq!((a.seeds.len(), a.length.get()), (10, 400));
        assert!(parse(&["--length".into(), "0".into()]).is_err());
        assert!(parse(&["--seeds".into(), "5".into()]).is_err());
    }

    #[test]
    fn the_tuned_world_changes_only_the_season_length() {
        let w = world(NonZeroU64::new(400).unwrap());
        assert_eq!(w.seasons.map(|s| s.length.get()), Some(400));
        assert_eq!(
            Config {
                seasons: life::seasons().seasons,
                ..w
            },
            life::seasons()
        );
    }
}
