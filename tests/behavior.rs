use serde_json::Value;
use std::process::{Command, Output};

fn run(scenario: &str, split: &str, cmd: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_behavior"))
        .args([scenario, split, "--"])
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
        let out = run(scenario, "smoke", &["python3", "examples/plug/rest_v1.py"]);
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
        assert_eq!(report[3]["result"]["verdict"], Value::Null);
    }
}

#[test]
fn external_replay_is_byte_exact() {
    for scenario in ["return", "moved-food"] {
        let cmd = ["python3", "examples/plug/random_agent.py"];
        let a = run(scenario, "smoke", &cmd);
        let b = run(scenario, "smoke", &cmd);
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
        let out = run("return", "smoke", &cmd);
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

#[test]
fn nonlearning_fixture_receives_only_diagnostic_estimates() {
    for split in ["smoke", "tune"] {
        let out = run(
            "return",
            split,
            &["python3", "examples/plug/random_agent.py"],
        );
        assert!(out.status.success());
        let report = rows(&out);
        let plan = &report[0];
        let result = &report.last().unwrap()["result"];
        assert_eq!(plan["schema"], 2);
        assert_eq!(plan["evaluation"], "diagnostic");
        assert_eq!(result["evaluation"], "diagnostic");
        assert_eq!(result["status"], "complete");
        assert_eq!(result.get("verdict"), Some(&Value::Null));
        assert_eq!(result["interval90"].as_array().unwrap().len(), 2);
        if split == "smoke" {
            assert!(
                result["interval90"][0].as_f64().unwrap() > plan["minimum_gain"].as_f64().unwrap()
            );
        }
    }
}
