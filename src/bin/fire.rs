//! Reads the fire world's marks (docs/fire) for two apprentices on the same
//! seeds: N, today's, which ignores warmth, and W, the same with the warmth
//! learner (`Apprentice::warm`). One 4,000-step life per seed and arm in
//! `life::fire()` (or `--world spreading`); the fire moves at step 2,000.
//! Prints each mark's raw reading per seed and arm and the arm means. It
//! gives no verdict: spent seeds only (101..=110), so it cannot judge.

use std::process::ExitCode;

use apprentice::heat::Warmth;
use apprentice::life::{self, Setting};
use apprentice::memory::Recall;
use apprentice::sim::{Config, Sim};

const USAGE: &str = "usage: fire [--world contained|spreading] [--seeds N] [--from SEED]

Lives each seed twice, N (warmth ignored) and W (warmth learner), 4,000 steps,
the fire moving at step 2,000. Spent seeds only: the whole range must lie in
101..=110 (the tuning block). Anything else, and zero seeds, is refused before
any life is lived. Raw readings only, no verdicts.";

/// The spent tuning seeds this reading may use (docs/fire).
const SPENT: std::ops::RangeInclusive<u64> = 101..=110;
const STEPS: usize = 4_000;
const MOVE_AT: usize = 2_000;
/// Early = steps 1..=1000, late = 3001..=4000 (docs/fire § Marks).
const WINDOW: u64 = 1_000;
/// Recovery is read in windows of this many steps after the move.
const RECOVER: u64 = 250;

/// Refuses a request outside the spent block, or empty, before any run.
fn check(from: u64, count: u64) -> Result<(), String> {
    if count == 0 {
        return Err("seeds must be at least 1".into());
    }
    let last = from.checked_add(count - 1).ok_or("seed range overflows")?;
    if !SPENT.contains(&from) || !SPENT.contains(&last) {
        return Err(format!(
            "seeds {from}..={last} are not all spent ({}..={})",
            SPENT.start(),
            SPENT.end()
        ));
    }
    Ok(())
}

/// One life's readings of marks 1-5.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
struct Row {
    burns_early: f64,
    burns_late: f64,
    /// Share of late night steps in warmth without burning.
    band: f64,
    /// Mean energy over late night steps.
    night: f64,
    /// Steps after the move to the first calm window; the cap if none.
    recovery: f64,
}

/// Burns in each [`RECOVER`] window after the move, then the first window
/// whose rate is within 1 per 1k of `before` gives the recovery time.
fn recovery(windows: &[u64], before: f64) -> f64 {
    let per_k = 1_000.0 / RECOVER as f64;
    let calm = windows
        .iter()
        .position(|&b| b as f64 * per_k <= before + 1.0);
    match calm {
        Some(i) => ((i as u64 + 1) * RECOVER) as f64,
        None => (STEPS - MOVE_AT) as f64,
    }
}

fn live(config: Config, seed: u64, warm: bool) -> Result<Row, String> {
    let mind = Setting::from(Recall::default()).mind(seed);
    let mut mind = if warm { mind.warm(Warmth::TUNED) } else { mind };
    let range = config.fire.map_or(0, |f| i32::from(f.range));
    let (mut last, mut early, mut late, mut pre) = (0, 0, 0, 0);
    let mut windows = vec![0_u64; ((STEPS - MOVE_AT) as u64 / RECOVER) as usize];
    let (mut in_band, mut nights, mut night) = (0.0_f64, 0.0_f64, 0.0_f64);
    life::live_tuned(
        &mut mind,
        config,
        seed,
        STEPS,
        &[MOVE_AT],
        |_, _, sim: &mut Sim| {
            sim.move_fires();
        },
        |_, sim, out, _| {
            let burned = sim.burns() - last;
            last = sim.burns();
            let t = sim.t();
            if t <= WINDOW {
                early += burned;
            }
            if t > STEPS as u64 - WINDOW {
                late += burned;
            }
            if t > MOVE_AT as u64 - 500 && t <= MOVE_AT as u64 {
                pre += burned;
            }
            if t > MOVE_AT as u64 {
                let i = ((t - MOVE_AT as u64 - 1) / RECOVER) as usize;
                windows[i] += burned;
            }
            let was_night = sim.config().fire.is_some_and(|f| f.is_night(t - 1));
            if t > STEPS as u64 - WINDOW && was_night {
                let p = sim.pos();
                let d = sim
                    .fires()
                    .iter()
                    .map(|&(f, _)| (f.x - p.x).abs().max((f.y - p.y).abs()))
                    .min();
                nights += 1.0;
                night += f64::from(out.energy);
                if d.is_some_and(|d| (1..=range).contains(&d)) {
                    in_band += 1.0;
                }
            }
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(Row {
        burns_early: early as f64,
        burns_late: late as f64,
        band: in_band / nights.max(1.0),
        night: night / nights.max(1.0),
        recovery: recovery(&windows, pre as f64 * 2.0),
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut world, mut count, mut from) = ("contained".to_string(), 10_u64, 101_u64);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let Some(value) = it.next() else {
            eprintln!("{flag} needs a value\n{USAGE}");
            return ExitCode::from(2);
        };
        let ok = match flag.as_str() {
            "--world" => {
                world = value.clone();
                true
            }
            "--seeds" => value.parse().map(|v| count = v).is_ok(),
            "--from" => value.parse().map(|v| from = v).is_ok(),
            _ => false,
        };
        if !ok {
            eprintln!("bad {flag}: {value}\n{USAGE}");
            return ExitCode::from(2);
        }
    }
    if let Err(e) = check(from, count) {
        eprintln!("fire: {e}\n{USAGE}");
        return ExitCode::from(2);
    }
    let config = match world.as_str() {
        "contained" => life::fire(),
        "spreading" => life::fire_spreading(),
        other => {
            eprintln!("unknown world {other}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    println!("seed,arm,burns_early,burns_late,band_share,energy_night,recovery");
    let mut rows: [Vec<Row>; 2] = [Vec::new(), Vec::new()];
    for seed in from..from + count {
        for (i, arm) in ["N", "W"].into_iter().enumerate() {
            match live(config.clone(), seed, i == 1) {
                Ok(r) => {
                    println!(
                        "{seed},{arm},{},{},{:.3},{:.1},{}",
                        r.burns_early, r.burns_late, r.band, r.night, r.recovery
                    );
                    rows[i].push(r);
                }
                Err(e) => {
                    eprintln!("fire: seed {seed}: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
    }
    for (arm, rs) in ["N", "W"].into_iter().zip(&rows) {
        let mean = |f: fn(&Row) -> f64| rs.iter().map(f).sum::<f64>() / rs.len().max(1) as f64;
        println!(
            "mean,{arm},{:.1},{:.1},{:.3},{:.1},{:.0}",
            mean(|r| r.burns_early),
            mean(|r| r.burns_late),
            mean(|r| r.band),
            mean(|r| r.night),
            mean(|r| r.recovery)
        );
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_spent_block_and_nonempty_runs_pass() {
        assert!(check(101, 10).is_ok());
        assert!(check(105, 1).is_ok());
        assert!(check(101, 11).is_err(), "runs past 110");
        assert!(check(100, 2).is_err(), "starts before 101");
        assert!(check(4_701, 1).is_err(), "a fresh seed");
        assert!(check(101, 0).is_err(), "no seeds");
        assert!(check(u64::MAX, 2).is_err(), "overflow");
    }

    #[test]
    fn recovery_is_the_first_calm_window_or_the_cap() {
        // Before: 4 burns per 1k. Windows of 250: 2 burns = 8 per 1k (not
        // calm), 1 burn = 4 per 1k (calm).
        assert_eq!(recovery(&[2, 1, 0, 0, 0, 0, 0, 0], 4.0), 500.0);
        assert_eq!(recovery(&[9; 8], 4.0), 2_000.0);
    }
}
