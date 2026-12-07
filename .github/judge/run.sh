#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Card #544 (handoff Q6): strangers taken for home, network vs table, now
# the excuse is gone. Marks pinned in docs/patterns-net/README.md § Rerun
# after the excuse (D100). Judged once on fresh seeds 3101-3300 (D101).
set -euo pipefail
cargo build --release --bin patterns_net
mkdir -p runs
./target/release/patterns_net --range 3101-3300 --out runs/strangers | tee runs/strangers.txt
