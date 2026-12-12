//! The judge scripts must not simulate without an allocated seed block
//! (D190): a plain label run (only `SHARD`) stops before `cargo` is called.
//! Synthetic: `cargo` is a stub that records its calls.

use std::fs;
use std::path::Path;
use std::process::Command;

fn run(script: &str, env: &[(&str, &str)]) -> (bool, String) {
    let dir = std::env::temp_dir().join(format!("judge-stub-{script}-{}", env.len()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    let log = dir.join("calls");
    let stub = dir.join("cargo");
    fs::write(
        &stub,
        format!("#!/bin/sh\necho \"$@\" >> {}\n", log.display()),
    )
    .expect("stub");
    Command::new("chmod")
        .arg("+x")
        .arg(&stub)
        .status()
        .expect("chmod");
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut cmd = Command::new("bash");
    cmd.arg(root.join(".github/judge").join(script))
        .current_dir(&dir)
        .env("PATH", path)
        .env_remove("BLOCK");
    cmd.envs(env.iter().copied());
    let ok = cmd.output().expect("bash").status.success();
    (ok, fs::read_to_string(&log).unwrap_or_default())
}

#[test]
fn a_label_run_without_a_block_simulates_nothing() {
    for script in ["run.sh", "report.sh"] {
        let (ok, calls) = run(script, &[("SHARD", "0")]);
        assert!(!ok, "{script} must fail without BLOCK");
        assert!(calls.is_empty(), "{script} called cargo: {calls}");
    }
}

#[test]
fn an_allocated_block_reaches_the_build() {
    let (_, calls) = run("run.sh", &[("SHARD", "1"), ("BLOCK", "9000")]);
    assert!(calls.starts_with("build --release --bin prior"), "{calls}");
}
