//! Does a fresh apprentice learn that crying brings help, and do its cries
//! come to say which need? Raises each seed three times (attentive
//! caregiver, one who never comes, one deaf to the variant) and judges the
//! marks pinned in docs/caregiver/README.md.

use std::process::ExitCode;
use std::thread;

use apprentice::apprentice::{Apprentice, CryDrive, Drives};
use apprentice::caregiver::{self, Arm, Report};
use apprentice::judge::Interval;
use apprentice::life::{BUSH_STEPS, bushes};
use apprentice::memory::{Memory, Recall};
use apprentice::model::Rates;

const USAGE: &str = "\
usage: caregiver [--from SEED] [--seeds N] [--and SEED] [--urge U] [--judge]

Seeds FROM..FROM+N-1 (default 101..102, smoke; tune on --from 101 --seeds 10),
plus, with --and, a second block of N seeds from SEED (judged as one set).
Raises each seed for 4,000 bush-world steps under each arm and prints, per
arm, the last quarter's cry rate on needy steps, bits shared by need and
cry variant, wait for help, sleeps and energy. With --judge, judges the
pinned marks (judge once on 901-1000 and 1401-1500).";

const ARMS: [Arm; 3] = [Arm::Attentive, Arm::Ignoring, Arm::Blind];

struct Args {
    from: u64,
    seeds: u64,
    also: Option<u64>,
    urge: f64,
    judge: bool,
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        from: 101,
        seeds: 2,
        also: None,
        urge: CryDrive::default().urge,
        judge: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--from" => a.from = value()?.parse().map_err(|e| format!("--from: {e}"))?,
            "--seeds" => a.seeds = value()?.parse().map_err(|e| format!("--seeds: {e}"))?,
            "--and" => a.also = Some(value()?.parse().map_err(|e| format!("--and: {e}"))?),
            "--urge" => a.urge = value()?.parse().map_err(|e| format!("--urge: {e}"))?,
            "--judge" => a.judge = true,
            _ => return Err(format!("unknown flag {flag}")),
        }
    }
    Ok(a)
}

/// One seed's reports, one per arm.
fn raise(seed: u64, urge: f64) -> Result<[Report; 3], String> {
    let drive = CryDrive {
        urge,
        ..CryDrive::default()
    };
    let mut out = [Report::default(); 3];
    for (slot, arm) in out.iter_mut().zip(ARMS) {
        let mut mind = Apprentice::with_model(
            Drives::default(),
            Memory::new(Rates::default(), Recall::default()),
            seed,
        )
        .crying(drive);
        let moments = caregiver::raise(&mut mind, bushes(), seed, BUSH_STEPS, arm)
            .map_err(|e| format!("seed {seed}: {e}"))?;
        *slot = caregiver::report(&moments);
    }
    Ok(out)
}

fn run(a: &Args) -> Result<Vec<(u64, [Report; 3])>, String> {
    let mut seeds: Vec<u64> = (a.from..a.from + a.seeds).collect();
    if let Some(also) = a.also {
        seeds.extend(also..also + a.seeds);
    }
    let workers = thread::available_parallelism().map_or(4, |n| n.get());
    let chunk = seeds.len().div_ceil(workers).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = seeds
            .chunks(chunk)
            .map(|part| {
                s.spawn(move || {
                    part.iter()
                        .map(|&seed| raise(seed, a.urge).map(|r| (seed, r)))
                        .collect::<Result<Vec<_>, String>>()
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

fn mean(xs: impl Iterator<Item = f64>) -> f64 {
    let v: Vec<f64> = xs.filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        f64::NAN
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

fn print(rows: &[(u64, [Report; 3])]) {
    println!("seed  arm        cries needy  rate   bits   wait  sleeps fed  energy  life");
    for (seed, reports) in rows {
        for (arm, r) in ARMS.iter().zip(reports) {
            println!(
                "{seed:<5} {:<10} {:>5} {:>5} {:>5.3} {:>6.3} {:>6.1} {:>5} {:>4} {:>6.1} {:>5}",
                format!("{arm:?}"),
                r.cries,
                r.needy,
                r.cry_rate,
                r.bits,
                r.wait,
                r.sleeps,
                r.fed,
                r.mean_energy,
                r.life_cries
            );
        }
    }
    println!("means:");
    for (i, arm) in ARMS.iter().enumerate() {
        let col = |f: fn(&Report) -> f64| mean(rows.iter().map(|(_, r)| f(&r[i])));
        println!(
            "      {:<10} rate {:.3}  bits {:.3}  wait {:.1}  sleeps {:.1}  fed {:.1}  energy {:.1}",
            format!("{arm:?}"),
            col(|r| r.cry_rate),
            col(|r| r.bits),
            col(|r| r.wait),
            col(|r| f64::from(r.sleeps)),
            col(|r| f64::from(r.fed)),
            col(|r| r.mean_energy),
        );
    }
}

fn judge(rows: &[(u64, [Report; 3])]) -> Result<(), String> {
    let needy_cries = |r: &Report| r.cry_rate * f64::from(r.needy);
    let attentive: Vec<f64> = rows
        .iter()
        .map(|(_, r)| needy_cries(&r[0]).round())
        .collect();
    let ignoring: Vec<f64> = rows
        .iter()
        .map(|(_, r)| needy_cries(&r[1]).round())
        .collect();
    let one = Interval::change(&ignoring, &attentive).map_err(|e| e.to_string())?;
    let raw = mean(attentive.iter().copied()) - mean(ignoring.iter().copied());
    println!(
        "1a needy-step cry count (D55 pins the rate, not evaluated), attentive vs ignoring: change {:+.3} [{:+.3}, {:+.3}] \
         (lower > 0): {}; raw mean {:.1} -> {:.1} ({raw:+.1})",
        one.mid,
        one.lo,
        one.hi,
        verdict(one.lo > 0.0, one.hi < 0.0),
        mean(ignoring.iter().copied()),
        mean(attentive.iter().copied()),
    );
    let gain: Vec<f64> = rows.iter().map(|(_, r)| r[0].bits - r[2].bits).collect();
    let two = Interval::mean(&gain).map_err(|e| e.to_string())?;
    println!(
        "2 bits shared by need and variant, attentive - blind: {:+.4} [{:+.4}, {:+.4}] \
         (lower > 0): {}; raw {:.4} -> {:.4}",
        two.mid,
        two.lo,
        two.hi,
        verdict(two.lo > 0.0, two.hi < 0.0),
        mean(rows.iter().map(|(_, r)| r[2].bits)),
        mean(rows.iter().map(|(_, r)| r[0].bits)),
    );
    Ok(())
}

fn verdict(met: bool, missed: bool) -> &'static str {
    match (met, missed) {
        (true, _) => "met",
        (_, true) => "missed",
        _ => "unclear",
    }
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
