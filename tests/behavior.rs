use serde_json::Value;
use std::process::{Command, Output};

fn run(scenario: &str, cmd: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_behavior"))
        .args([scenario, "smoke", "--"])
        .args(cmd)
        .env("TRIAL_PRIVATE", "hidden")
        .output()
        .unwrap()
}

fn rows(output: &Output) -> Vec<Value> {
    std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn wire_is_blind_and_negative_control_is_censored() {
    for scenario in ["return", "moved-food"] {
        let out = run(scenario, &["python3", "examples/plug/rest_v1.py"]);
        assert!(out.status.success(), "{:?}", out);
        let report = rows(&out);
        for row in &report[1..3] {
            let phases = row["trial"]["phases"].as_array().unwrap();
            assert_eq!(phases.len(), if scenario == "return" { 4 } else { 3 });
            for p in phases {
                assert_eq!(p["summary"]["steps"], 256);
                assert_eq!(p["right_censored"], true);
                assert_eq!(p["first_meal_step"], Value::Null);
            }
            let n = phases.len();
            assert_eq!(phases[n - 2]["summary"], phases[n - 1]["summary"]);
        }
        assert_eq!(report[3]["result"]["verdict"], "missed");
    }
}

#[test]
fn external_replay_is_byte_exact() {
    for scenario in ["return", "moved-food"] {
        let cmd = ["python3", "examples/plug/random_agent.py"];
        let a = run(scenario, &cmd);
        let b = run(scenario, &cmd);
        assert!(a.status.success() && b.status.success());
        assert_eq!(a.stdout, b.stdout);
    }
}

#[test]
fn failures_keep_the_partial_window_and_withhold_the_verdict() {
    let bad = r#"input()
print('{"act":"Rest"}', flush=True)
input()
input()
print('bad', flush=True)"#;
    for cmd in [vec!["python3", "-c", bad], vec!["/missing/agent"]] {
        let out = run("return", &cmd);
        assert!(!out.status.success());
        let report = rows(&out);
        assert_eq!(report[3]["result"]["status"], "incomplete");
        assert!(report[3]["result"]["verdict"].is_null());
        for row in &report[1..3] {
            let t = &row["trial"];
            assert!(t["error"].is_string());
            if cmd.len() > 1 {
                assert_eq!(t["phases"][0]["summary"]["steps"], 1);
                assert_eq!(t["phases"][0]["right_censored"], false);
            } else {
                assert_eq!(t["phases"], serde_json::json!([]));
            }
        }
    }
}
