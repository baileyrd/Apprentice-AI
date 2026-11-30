//! Paired, reproducible trials of a JSON-lines v1 agent.
use apprentice::behavior::{Scenario, trial};
use apprentice::judge::Interval;
use apprentice::plug::{DEADLINE, Plugged};
use serde_json::json;
use std::process::ExitCode;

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
    let seeds = match split.as_str() {
        "smoke" => 101..103,
        "tune" => 201..211,
        "held-out" => 10001..10201,
        _ => return usage(),
    };
    let agent_seed = 17;
    let steps = 256;
    let mark = 0.10;
    println!(
        "{}",
        json!({"type":"plan","protocol":1,"schema":1,"scenario":scenario,"split":split,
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
        json!({"status":"complete","mean_meal_difference":mean_meal_difference,"estimate":i.mid,"interval90":[i.lo,i.hi],"verdict":i.at_least(mark).to_string()})
    } else {
        json!({"status":"incomplete","verdict":null})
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
