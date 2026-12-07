//! Does learning to walk erase turning? Runs `apprentice::retention` on
//! each seed and judges the marks in `docs/retention/README.md`.

use std::process::ExitCode;

use apprentice::judge::{Interval, Verdict};
use apprentice::retention::{CloneKept, Kept, Retention, retain_clones_seeds, retain_seeds};
use apprentice::walls::Life;

const USAGE: &str = "\
usage: retention [--clones] [--from SEED] [--seeds N]

Seeds FROM..FROM+N-1 (default 101..102, smoke only; judge on --from 1001
--seeds 200). Prints per-seed results, means, and the two pinned marks.
--clones runs the clone learner through turning, walking and walls
(docs/retention § Clones): smoke 101..102, preview --from 201 --seeds 10;
the judging block is reserved, not allocated (D122).";

const RUN: Retention = Retention {
    turning: 20_000,
    walking: 40_000,
    test: 2_000,
    rate: 0.05,
    stiffness: None,
};
/// Largest drop that still counts as held for the clone learner (M1–M3):
/// the stiffness arm's upper bound (D34, D120).
const CLONE_DROP: f64 = 0.021;
/// Largest drop that still counts as held (mark D).
const DROP: f64 = 0.05;
/// Smallest walking / control weight-distance ratio that counts as
/// touched (mark T).
const TOUCH: f64 = 2.0;

fn parse(args: &[String]) -> Result<Vec<u64>, String> {
    let (mut from, mut n) = (101_u64, 2_u64);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        let v: u64 = value
            .parse()
            .map_err(|_| format!("bad value for {flag}: {value}"))?;
        match flag.as_str() {
            "--from" => from = v,
            "--seeds" => n = v,
            _ => return Err(format!("unknown flag {flag}")),
        }
    }
    Ok((from..from + n).collect())
}

fn run(seeds: &[u64]) -> Result<Vec<Kept>, String> {
    retain_seeds(&RUN, seeds).map_err(|e| e.to_string())
}

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len().max(1) as f64
}

fn execute(seeds: &[u64]) -> Result<(), String> {
    println!("{RUN:?}, seeds {:?}..={:?}", seeds.first(), seeds.last());
    let kept = run(seeds)?;
    println!("seed   before  walked  turned  walk1   |A-0|   |B-A|   |C-A|");
    for (seed, k) in seeds.iter().zip(&kept) {
        println!(
            "{seed:<6} {:>6.3} {:>7.3} {:>7.3} {:>6.3} {:>7.3} {:>7.3} {:>7.3}",
            k.before,
            k.after_walking,
            k.after_turning,
            k.walking_one,
            k.moved_learning,
            k.moved_walking,
            k.moved_turning
        );
    }
    let col = |f: fn(&Kept) -> f64| kept.iter().map(f).collect::<Vec<f64>>();
    println!(
        "means  {:>6.3} {:>7.3} {:>7.3} {:>6.3} {:>7.3} {:>7.3} {:>7.3}",
        mean(&col(|k| k.before)),
        mean(&col(|k| k.after_walking)),
        mean(&col(|k| k.after_turning)),
        mean(&col(|k| k.walking_one)),
        mean(&col(|k| k.moved_learning)),
        mean(&col(|k| k.moved_walking)),
        mean(&col(|k| k.moved_turning)),
    );

    let err = |e: apprentice::judge::JudgeError| e.to_string();
    let drop = Interval::mean(&col(|k| k.before - k.after_walking)).map_err(err)?;
    let control = Interval::mean(&col(|k| k.before - k.after_turning)).map_err(err)?;
    let log_ratio =
        Interval::mean(&col(|k| (k.moved_walking / k.moved_turning).ln())).map_err(err)?;
    let log_share =
        Interval::mean(&col(|k| (k.moved_walking / k.moved_learning).ln())).map_err(err)?;
    let d = drop.at_most(DROP);
    let t = log_ratio.at_least(TOUCH.ln());
    let show = |i: &Interval| format!("{:+.3} [{:+.3}, {:+.3}]", i.mid, i.lo, i.hi);
    let times = |i: &Interval| {
        format!(
            "x{:.2} [x{:.2}, x{:.2}]",
            i.mid.exp(),
            i.lo.exp(),
            i.hi.exp()
        )
    };
    println!(
        "D  drop after walking      {}  held (<= {DROP}): {d}",
        show(&drop)
    );
    println!(
        "T  |B-A| / |C-A|          {}  touched (>= x{TOUCH}): {t}",
        times(&log_ratio)
    );
    println!("   control drop (reported) {}", show(&control));
    println!("   |B-A| / |A-0| (reported) {}", times(&log_share));
    println!(
        "   misses after walking guessing a view the centre never shows (reported) {:.2}",
        mean(&col(|k| k.misplaced))
    );
    let reading = match (d, t) {
        (Verdict::Met, Verdict::Met) => "turning held up: drop consolidation from #707",
        (Verdict::Missed, _) => "turning decayed: consolidation stays on #707",
        (Verdict::Met, _) => "no decay, but walking may not have moved it enough to tell",
        (Verdict::Unclear, _) => "unclear: no reading",
    };
    println!("reading: {reading}");
    Ok(())
}

fn clones(seeds: &[u64]) -> Result<(), String> {
    let life = Life::PINNED;
    println!(
        "clones {life:?}, seeds {:?}..={:?}",
        seeds.first(),
        seeds.last()
    );
    let kept = retain_clones_seeds(&life, seeds);
    println!(
        "seed   turnA  turnB  turnC  K1@B   K1@C  | walkB  walkC  K2    (all: B C K2)    | upB   upC   | views"
    );
    for (seed, k) in seeds.iter().zip(&kept) {
        println!(
            "{seed:<6} {:.3}  {:.3}  {:.3}  {:.3}  {:.3} | {:.3}  {:.3}  {:.3} ({:.3} {:.3} {:.3}) | {:.3} {:.3} | {:?}",
            k.turning[0],
            k.turning[1],
            k.turning[2],
            k.turning_k1[0],
            k.turning_k1[1],
            k.walking[0].kept,
            k.walking[1].kept,
            k.walking_k2.kept,
            k.walking[0].all,
            k.walking[1].all,
            k.walking_k2.all,
            k.walls_up[0],
            k.walls_up[1],
            k.views,
        );
    }
    let col = |f: &dyn Fn(&CloneKept) -> f64| kept.iter().map(f).collect::<Vec<f64>>();
    let err = |e: apprentice::judge::JudgeError| e.to_string();
    let show = |i: &Interval| format!("{:+.3} [{:+.3}, {:+.3}]", i.mid, i.lo, i.hi);
    let drop =
        |name: &str, control: &dyn Fn(&CloneKept) -> f64, life: &dyn Fn(&CloneKept) -> f64| {
            let (c, l) = (col(control), col(life));
            let d: Vec<f64> = c.iter().zip(&l).map(|(c, l)| c - l).collect();
            let i = Interval::mean(&d).map_err(err)?;
            let v = i.at_most(CLONE_DROP);
            println!(
                "{name:<34} control {:.3} life {:.3}  drop {}  held (<= {CLONE_DROP}): {}",
                mean(&c),
                mean(&l),
                show(&i),
                held(v)
            );
            Ok::<Verdict, String>(v)
        };
    let touched = |name: &str, mark: usize| {
        let still = kept.iter().filter(|k| k.moved[mark][1] <= 0.0).count();
        let ratios = col(&|k: &CloneKept| (k.moved[mark][0] / k.moved[mark][1]).ln());
        let life = mean(&col(&|k: &CloneKept| k.moved[mark][0]));
        let control = mean(&col(&|k: &CloneKept| k.moved[mark][1]));
        if still > 0 {
            println!("{name:<34} {still} seed(s) whose control moved nothing: unclear");
            return Ok::<Verdict, String>(Verdict::Unclear);
        }
        let i = Interval::mean(&ratios).map_err(err)?;
        let v = i.at_least(TOUCH.ln());
        println!(
            "{name:<34} life {life:.3} control {control:.3}  x{:.2} [x{:.2}, x{:.2}]  touched (>= x{TOUCH}): {v}",
            i.mid.exp(),
            i.lo.exp(),
            i.hi.exp()
        );
        Ok(v)
    };
    let mass = |name: &str, mark: usize| {
        let share = |who: usize| col(&|k: &CloneKept| k.added[mark][who] / k.held[mark]);
        let (l, c) = (share(0), share(1));
        let (li, ci) = (
            Interval::mean(&l).map_err(err)?,
            Interval::mean(&c).map_err(err)?,
        );
        println!(
            "{name:<34} added life {:.0} control {:.0} (held {:.0}); as share of held: life {} control {}",
            mean(&col(&|k: &CloneKept| k.added[mark][0])),
            mean(&col(&|k: &CloneKept| k.added[mark][1])),
            mean(&col(&|k: &CloneKept| k.held[mark])),
            show(&li),
            show(&ci)
        );
        Ok::<(), String>(())
    };
    let m1 = drop("M1 turning after walking", &|k| k.turning_k1[0], &|k| {
        k.turning[1]
    })?;
    let t1 = touched("   touched (B vs K1@B, from A)", 0)?;
    let m2 = drop(
        "M2 walking after walls (kept)",
        &|k| k.walking_k2.kept,
        &|k| k.walking[1].kept,
    )?;
    let t2 = touched("   touched (C vs K2, from B)", 1)?;
    let m3 = drop("M3 turning after walls", &|k| k.turning_k1[1], &|k| {
        k.turning[2]
    })?;
    let t3 = touched("   touched (C vs K1@C, from A)", 2)?;
    println!("reported, not judged:");
    drop("   M2 all steps", &|k| k.walking_k2.all, &|k| {
        k.walking[1].all
    })?;
    drop("   turning A - B", &|k| k.turning[0], &|k| k.turning[1])?;
    drop("   turning A - C", &|k| k.turning[0], &|k| k.turning[2])?;
    drop("   turning A - K1@C (control)", &|k| k.turning[0], &|k| {
        k.turning_k1[1]
    })?;
    drop("   walking B - C (kept)", &|k| k.walking[0].kept, &|k| {
        k.walking[1].kept
    })?;
    drop(
        "   walking B - K2 (control)",
        &|k| k.walking[0].kept,
        &|k| k.walking_k2.kept,
    )?;
    drop("   walls-up walking B - C", &|k| k.walls_up[0], &|k| {
        k.walls_up[1]
    })?;
    println!("count mass added on the touched rows (reported after the preview, D124):");
    mass("   M1 (B vs K1@B, from A)", 0)?;
    mass("   M2 (C vs K2, from B)", 1)?;
    mass("   M3 (C vs K1@C, from A)", 2)?;
    for (name, d, t) in [("M1", m1, t1), ("M2", m2, t2), ("M3", m3, t3)] {
        println!("reading {name}: {}", clone_reading(d, t));
    }
    Ok(())
}

fn held(v: Verdict) -> &'static str {
    match v {
        Verdict::Met => "held",
        Verdict::Missed => "forgot",
        Verdict::Unclear => "unclear",
    }
}

/// docs/retention § Clones's reading of one mark.
fn clone_reading(drop: Verdict, touched: Verdict) -> &'static str {
    match (drop, touched) {
        (Verdict::Met, Verdict::Met) => "no forgetting",
        (Verdict::Missed, _) => "forgetting: build the stiffness arm (D123)",
        (Verdict::Met, _) => "no evidence: the later stage may barely have trained it",
        (Verdict::Unclear, _) => "unclear: no reading",
    }
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let clone_run = args.iter().any(|a| a == "--clones");
    args.retain(|a| a != "--clones");
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let run = |seeds: Vec<u64>| {
        if clone_run {
            clones(&seeds)
        } else {
            execute(&seeds)
        }
    };
    match parse(&args).and_then(run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}
