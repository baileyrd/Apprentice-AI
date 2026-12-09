#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Card #1189 (D162, D163, D170; Nano's OK 2026-12-09): the completion-net
# prior (P) against today's global prior (N), judged once on fresh seeds
# 4301-4500. Marks pinned in docs/network/README.md § Prior.
set -euo pipefail
cargo build --release --bin prior
mkdir -p runs
./target/release/prior --list 4301-4500 --out runs/prior > runs/prior.txt
cat runs/prior.txt
