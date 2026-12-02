#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
set -euo pipefail
cargo run --release --bin gate -- --judge --range 2301-2500 --out runs/gate-rejudge
