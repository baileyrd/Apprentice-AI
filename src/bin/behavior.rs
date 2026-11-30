//! Paired, reproducible trials of a JSON-lines v1 agent.
use apprentice::behavior::{Scenario, trial};
use apprentice::judge::Interval;
use apprentice::plug::{DEADLINE, Plugged};
use serde::Serialize;
use serde_json::json;
use std::process::ExitCode;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Evaluation {
    Diagnostic,
    HeldOut,
}

impl Evaluation {
    fn verdict(self, interval: &Interval, mark: f64) -> Option<String> {
        match self {
            Self::Diagnostic => None,
            Self::HeldOut => Some(interval.at_least(mark).to_string()),
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [scenario, split, sep, cmd @ ..] = args.as_slice() else {
        return usage();
    };
    if sep != "--" || cmd.is_empty() {
        return usage();
    }
    let scenario = match scenario.as_str() {
        "return" => Scenario::Return,
        "moved-food" => Scenario::MovedFood,
        _ => return usage(),
    };
    let (seeds, evaluation) = match split.as_str() {
        "smoke" => (101..103, Evaluation::Diagnostic),
        "tune" => (201..211, Evaluation::Diagnostic),
        "held-out" => (10001..10201, Evaluation::HeldOut),
        _ => return usage(),
    };
    let agent_seed = 17;
    let steps = 256;
    let mark = 0.10;
    println!(
        "{}",
        json!({"type":"plan","protocol":1,"schema":2,"evaluation":evaluation,"scenario":scenario,"split":split,
        "seed_start":seeds.start,"seed_end_exclusive":seeds.end,"steps_per_phase":steps,"agent_seed":agent_seed,
        "command":cmd,"metric":"paired_meal_change","minimum_gain":mark,
        "unsupported":["map_accuracy","surprise","checkpoint_restore","belief_correction"]})
    );
    let mut complete = true;
    let (mut fresh, mut experienced) = (Vec::new(), Vec::new());
    for seed in seeds {
        let row = trial(scenario, seed, steps, || {
            Plugged::launch_trial(cmd, agent_seed, DEADLINE).map_err(|e| e.to_string())
        });
        if row.error.is_some() {
            complete = false;
        } else {
            for phase in &row.phases {
                match phase.name {
                    "experienced" => experienced.push(phase.summary.meals as f64),
                    "fresh" => fresh.push(phase.summary.meals as f64),
                    _ => (),
                }
            }
        }
        println!("{}", json!({"type":"trial","world_seed":seed,"trial":row}));
    }
    let result = if complete {
        let i = Interval::change(&fresh, &experienced).expect("at least two paired seeds");
        let mean_meal_difference = experienced
            .iter()
            .zip(&fresh)
            .map(|(experienced, fresh)| experienced - fresh)
            .sum::<f64>()
            / fresh.len() as f64;
        json!({"status":"complete","evaluation":evaluation,"mean_meal_difference":mean_meal_difference,"estimate":i.mid,"interval90":[i.lo,i.hi],"verdict":evaluation.verdict(&i, mark)})
    } else {
        json!({"status":"incomplete","evaluation":evaluation,"verdict":null})
    };
    println!("{}", json!({"type":"result","result":result}));
    if complete {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn usage() -> ExitCode {
    eprintln!("usage: behavior return|moved-food smoke|tune|held-out -- PROGRAM [ARGS...]");
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_held_out_data_can_receive_an_acceptance_verdict() {
        let interval = Interval::change(&[2., 2.], &[4., 4.]).unwrap();
        assert_eq!(Evaluation::Diagnostic.verdict(&interval, 0.10), None);
        assert_eq!(
            Evaluation::HeldOut.verdict(&interval, 0.10).as_deref(),
            Some("met")
        );
    }
}
