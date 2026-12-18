//! Walls: the stage after walking. Lives the clone learner through
//! turning, walking and walls in one life per seed and judges the marks
//! pinned in `docs/walls/README.md`.

use std::process::ExitCode;

use apprentice::judge::{Interval, JudgeError, Verdict};
use apprentice::walls::{Life, Marks, Walled, live_seeds};

const USAGE: &str = "\
usage: walls [--from SEED] [--seeds N] [--turning S] [--walking S] [--walls S]
             [--clones C] [--recruit R] [--persist P] [--jitter J] [--cap N]

Seeds FROM..FROM+N-1 (default 101..102, smoke; tune on --from 201 --seeds 10).
Prints each seed, then the marks. A reading is printed only for the judging
block, 3501..3700 (Nano's OK 2026-12-08, D108).";

const PASS_ONE: f64 = 0.95;
const PASS_TWO: f64 = 0.90;
const PASS_LONG: f64 = 0.90;
const PASS_SHARE: f64 = 0.95;
/// Marks 3 and 4: largest drop that counts as held.
const HELD_DROP: f64 = 0.05;
/// The judging block (D108; Nano's OK 2026-12-08): judged once.
const JUDGED: Option<std::ops::RangeInclusive<u64>> = Some(3501..=3700);

struct Args {
    seeds: Vec<u64>,
    life: Life,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let (mut from, mut n) = (101_u64, 2_u64);
    let mut life = Life::PINNED;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        let bad = || format!("bad value for {flag}: {value}");
        match flag.as_str() {
            "--from" => from = value.parse().map_err(|_| bad())?,
            "--seeds" => n = value.parse().map_err(|_| bad())?,
            "--turning" => life.turning = value.parse().map_err(|_| bad())?,
            "--walking" => life.walking = value.parse().map_err(|_| bad())?,
            "--walls" => life.walls = value.parse().map_err(|_| bad())?,
            "--clones" => life.clones = value.parse().map_err(|_| bad())?,
            "--recruit" => life.recruit = value.parse().map_err(|_| bad())?,
            "--persist" => life.persist = value.parse().map_err(|_| bad())?,
            "--jitter" => life.jitter = value.parse().map_err(|_| bad())?,
            "--cap" => life.cap = Some(value.parse().map_err(|_| bad())?),
            _ => return Err(format!("unknown flag {flag}")),
        }
    }
    if life.clones == 0 || n == 0 {
        return Err("--clones and --seeds must be at least 1".into());
    }
    let seeds: Vec<u64> = (from..from + n).collect();
    let touches_block = JUDGED.is_some_and(|b| seeds.iter().any(|s| b.contains(s)));
    if touches_block && life != Life::PINNED {
        return Err(
            "the judging block runs only the pinned life (D159): drop the overrides".into(),
        );
    }
    Ok(Args { seeds, life })
}

fn at_least(x: Option<f64>, mark: f64) -> bool {
    x.is_some_and(|x| x >= mark)
}

/// Mark 1, per seed.
fn bump_passes(w: &Walled) -> bool {
    at_least(w.bump_one, PASS_ONE)
}

/// Mark 2, per seed.
fn world_passes(m: &Marks) -> bool {
    at_least(m.one, PASS_ONE) && at_least(m.two, PASS_TWO) && at_least(m.after_stare, PASS_LONG)
}

/// Marks 3 and 4: held if the top is at most the bar, decayed if the
/// bottom is above it.
fn drop_verdict(i: &Interval) -> &'static str {
    if i.hi <= HELD_DROP {
        "held"
    } else if i.lo > HELD_DROP {
        "decayed"
    } else {
        "unclear"
    }
}

fn opt(x: Option<f64>) -> String {
    x.map_or("  -  ".into(), |x| format!("{x:.3}"))
}

fn show(i: &Interval) -> String {
    format!("{:+.3} [{:+.3}, {:+.3}]", i.mid, i.lo, i.hi)
}

fn row(seed: u64, w: &Walled) {
    println!(
        "{seed:>5}  {}  {} {} {}  {} {} {}  {:.3} {:.3}  {:.3} {:.3}  {}  {:6.1}",
        opt(w.bump_one),
        opt(w.end_c.one),
        opt(w.end_c.two),
        opt(w.end_c.after_stare),
        opt(w.end_b.one),
        opt(w.end_b.two),
        opt(w.end_b.after_stare),
        w.turning[0],
        w.turning[1],
        w.walking[0],
        w.walking[1],
        opt(w.false_touch),
        w.bumps_per_1000,
    );
}

const HEADER: &str = " seed   bump1  C one   two  stare5  B one   two  stare5  turnB turnC  walkB walkC  false  bumps/1k";

fn judge(a: &Args, results: &[Walled]) -> Result<(), JudgeError> {
    let n = results.len();
    let bumps = results.iter().filter(|w| bump_passes(w)).count();
    let world = results.iter().filter(|w| world_passes(&w.end_c)).count();
    let m1 = Interval::share(bumps, n)?;
    let m2 = Interval::share(world, n)?;
    let turning: Vec<f64> = results
        .iter()
        .map(|w| w.turning[0] - w.turning[1])
        .collect();
    let walking: Vec<f64> = results
        .iter()
        .map(|w| w.walking[0] - w.walking[1])
        .collect();
    let m3 = Interval::mean(&turning)?;
    let m4 = Interval::mean(&walking)?;
    let (v1, v2) = (m1.at_least(PASS_SHARE), m2.at_least(PASS_SHARE));
    let (v3, v4) = (drop_verdict(&m3), drop_verdict(&m4));
    println!(
        "1 bump one-ahead:  {bumps}/{n} pass, share {}  (bottom >= {PASS_SHARE}): {v1}",
        show(&m1)
    );
    println!(
        "2 walls world:     {world}/{n} pass, share {}  (bottom >= {PASS_SHARE}): {v2}",
        show(&m2)
    );
    println!(
        "3 turning drop:    {}  (held if top <= {HELD_DROP}): {v3}",
        show(&m3)
    );
    println!(
        "4 walking drop:    {}  (held if top <= {HELD_DROP}): {v4}",
        show(&m4)
    );
    let judged = JUDGED
        .is_some_and(|block| a.seeds.len() == 200 && a.seeds.iter().all(|s| block.contains(s)));
    if !judged {
        println!("reading: none (not the judging block {JUDGED:?})");
        return Ok(());
    }
    let reading = match (v1, v2, v3, v4) {
        (Verdict::Missed, ..) | (_, Verdict::Missed, ..) => "walls not learned",
        (_, _, "decayed", _) | (_, _, _, "decayed") => {
            "learned at the cost of earlier skills (feeds #1165)"
        }
        (Verdict::Met, Verdict::Met, "held", "held") => {
            "walls learned without losing walking or turning"
        }
        _ => "unclear: no reading",
    };
    println!("reading: {reading}");
    Ok(())
}

fn execute(a: &Args) -> Result<(), String> {
    println!(
        "{:?}, seeds {:?}..={:?}",
        a.life,
        a.seeds.first(),
        a.seeds.last()
    );
    println!("{HEADER}");
    let results = live_seeds(&a.life, &a.seeds);
    for (seed, w) in a.seeds.iter().zip(&results) {
        row(*seed, w);
    }
    judge(a, &results).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match parse(&args).and_then(|a| execute(&a)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    #[test]
    fn judging_block_refuses_overrides() {
        let bad = parse(&args(&[
            "--from", "3501", "--seeds", "200", "--walls", "2000000",
        ]));
        assert!(bad.is_err());
        let edge = parse(&args(&["--from", "3700", "--seeds", "1", "--clones", "8"]));
        assert!(edge.is_err());
    }

    #[test]
    fn judging_block_and_spent_seeds_accept_their_runs() {
        let judged = parse(&args(&["--from", "3501", "--seeds", "200"])).unwrap();
        assert_eq!(judged.life, Life::PINNED);
        assert!(
            parse(&args(&[
                "--from", "201", "--seeds", "10", "--walls", "2000000"
            ]))
            .is_ok()
        );
    }
}
