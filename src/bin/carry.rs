//! The transfer harness (card #1219): what knowledge carries into a new
//! world. Raises each seed through four bush worlds, wipes one learned store
//! (or none, or all) and lives an unseen bush world; a newborn lives it too.
//! The design and how to read it are in docs/transfer/README.md.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use apprentice::carry::{ARMS, Arm, Plan, Row, Unseen, rows};
use apprentice::judge::{Interval, seed_list};
use apprentice::life::Setting;
use apprentice::memory::Recall;

const USAGE: &str = "\
usage: carry [--seeds LIST] [--out DIR]

Seeds as ranges, e.g. 1-200 (default 101-102, smoke). Lives the baseline
plan (four bush worlds of 1,000 steps, then an unseen bush world of 6,000)
seven ways: E experienced, P patterns wiped, M maps wiped, V own values
wiped, U mushroom wiped, F all four wiped, N newborn. Prints each measure
per arm against N and against E; writes DIR/carry.csv and
DIR/carry_raised.csv (default DIR: runs/carry).";

type Error = Box<dyn std::error::Error>;

/// Parsed flags.
struct Args {
    seeds: Vec<u64>,
    out: PathBuf,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut seeds = seed_list("101-102")?;
    let mut out = PathBuf::from("runs/carry");
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--seeds" => seeds = seed_list(value)?,
            "--out" => out = PathBuf::from(value),
            _ => return Err(format!("unknown flag: {flag}")),
        }
    }
    if seeds.len() < 2 {
        return Err("--seeds needs at least 2 seeds for intervals".into());
    }
    Ok(Args { seeds, out })
}

/// Which way a measure is better.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Better {
    Higher,
    Lower,
}

/// A named per-seed measure of the unseen world.
struct Measure {
    name: &'static str,
    better: Better,
    of: fn(&Unseen) -> f64,
}

const MEASURES: [Measure; 7] = [
    Measure {
        name: "meals_first_1k",
        better: Better::Higher,
        of: |u| f64::from(u.meals_first_1k),
    },
    Measure {
        name: "settle_step",
        better: Better::Lower,
        of: |u| u.settle_step as f64,
    },
    Measure {
        name: "surprise_first_sight",
        better: Better::Lower,
        of: |u| u.surprise_first_sight,
    },
    Measure {
        name: "sleeps_first_1k",
        better: Better::Lower,
        of: |u| f64::from(u.sleeps_first_1k),
    },
    Measure {
        name: "sleeps_final_per_1k",
        better: Better::Lower,
        of: |u| u.sleeps_final_per_1k,
    },
    Measure {
        name: "sleeps",
        better: Better::Lower,
        of: |u| f64::from(u.sleeps),
    },
    Measure {
        name: "meals",
        better: Better::Higher,
        of: |u| f64::from(u.meals),
    },
];

fn at(arm: Arm) -> usize {
    ARMS.iter().position(|&a| a == arm).unwrap_or(0)
}

fn column(rows: &[Row], arm: Arm, f: fn(&Unseen) -> f64) -> Vec<f64> {
    rows.iter().map(|r| f(&r.arms[at(arm)])).collect()
}

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

fn csv(rows: &[Row]) -> String {
    let mut out = String::from(
        "seed,arm,meals_first_1k,settle_step,settled,surprise_first_sight,first_sights,\
         sleeps_first_1k,sleeps_final_per_1k,sleeps,meals\n",
    );
    for r in rows {
        for (arm, u) in ARMS.iter().zip(&r.arms) {
            out.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{}\n",
                r.seed,
                arm.name(),
                u.meals_first_1k,
                u.settle_step,
                u8::from(u.settled),
                u.surprise_first_sight,
                u.first_sights,
                u.sleeps_first_1k,
                u.sleeps_final_per_1k,
                u.sleeps,
                u.meals
            ));
        }
    }
    out
}

fn raised_csv(rows: &[Row]) -> String {
    let mut out = String::from("seed,world,sleeps,meals\n");
    for r in rows {
        for (i, s) in r.raised.iter().enumerate() {
            out.push_str(&format!("{},{},{},{}\n", r.seed, i + 1, s.sleeps, s.meals));
        }
    }
    out
}

/// `x − base` paired: typical change and raw difference, as text.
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
    Ok((text, raw))
}

/// Whether a raw-difference interval lies wholly on the better side of 0.
fn wholly_better(raw: Interval, better: Better) -> bool {
    match better {
        Better::Higher => raw.lo > 0.0,
        Better::Lower => raw.hi < 0.0,
    }
}

fn report(rows: &[Row], m: &Measure) -> Result<(), Error> {
    let newborn = column(rows, Arm::Newborn, m.of);
    let experienced = column(rows, Arm::Experienced, m.of);
    let (text, transfer) = versus(&newborn, &experienced)?;
    let transfers = wholly_better(transfer, m.better);
    let side = if m.better == Better::Higher {
        "higher"
    } else {
        "lower"
    };
    println!(
        "{} ({side} is better); E vs N {text}: {}",
        m.name,
        if transfers {
            "transfers"
        } else {
            "no transfer shown"
        }
    );
    let gap = mean(&newborn) - mean(&experienced);
    for &arm in &ARMS {
        let xs = column(rows, arm, m.of);
        let own = Interval::mean(&xs)?;
        let mut line = format!(
            "   {} {:.2} [{:.2}, {:.2}]",
            arm.name(),
            own.mid,
            own.lo,
            own.hi
        );
        if !matches!(arm, Arm::Experienced | Arm::Newborn) {
            let (vs_n, _) = versus(&newborn, &xs)?;
            let (vs_e, _) = versus(&experienced, &xs)?;
            let lost = if transfers {
                format!("{:.0}%", 100.0 * (mean(&xs) - mean(&experienced)) / gap)
            } else {
                "n/a".into()
            };
            line.push_str(&format!("; vs N {vs_n}; vs E {vs_e}; share lost {lost}"));
        }
        println!("{line}");
    }
    Ok(())
}

fn execute(args: &Args) -> Result<(), Error> {
    let plan = Plan::baseline();
    let rows = rows(&plan, Setting::from(Recall::default()), &args.seeds)?;
    let first = args.seeds.first().copied().unwrap_or(0);
    let last = args.seeds.last().copied().unwrap_or(0);
    println!(
        "carry: {} seeds ({first}..{last}), unseen world {} steps",
        args.seeds.len(),
        plan.unseen_steps()
    );
    for m in &MEASURES {
        report(&rows, m)?;
    }
    for arm in ARMS {
        let settled = rows.iter().filter(|r| r.arms[at(arm)].settled).count();
        let sights = mean(&column(&rows, arm, |u| f64::from(u.first_sights)));
        println!(
            "{}: settled {settled}/{}, first sights {sights:.1}",
            arm.name(),
            rows.len()
        );
    }
    fs::create_dir_all(&args.out)?;
    fs::write(args.out.join("carry.csv"), csv(&rows))?;
    fs::write(args.out.join("carry_raised.csv"), raised_csv(&rows))?;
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
            eprintln!("carry: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_parse_as_ranges() {
        let a = parse(&["--seeds".into(), "1-3,7".into()]).unwrap();
        assert_eq!(a.seeds, vec![1, 2, 3, 7]);
    }

    #[test]
    fn one_seed_is_refused() {
        assert!(parse(&["--seeds".into(), "5".into()]).is_err());
    }

    #[test]
    fn better_side_follows_the_measure() {
        let up = Interval {
            lo: 0.5,
            mid: 1.0,
            hi: 1.5,
        };
        assert!(wholly_better(up, Better::Higher));
        assert!(!wholly_better(up, Better::Lower));
        let across = Interval {
            lo: -0.5,
            mid: 0.0,
            hi: 0.5,
        };
        assert!(!wholly_better(across, Better::Higher));
        assert!(!wholly_better(across, Better::Lower));
    }
}
