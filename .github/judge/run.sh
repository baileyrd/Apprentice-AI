#!/usr/bin/env bash
# The judging run for this branch's PR. Edit this file to start a run on
# GitHub (long runs go there, not in a cloud session). Output: the `judge`
# artifact (stdout plus runs/).
set -euo pipefail
cargo run --release --bin gate -- --judge --range 2301-2500 --out runs/gate-rejudge
