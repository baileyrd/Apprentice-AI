#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Card #1164 (D108; Nano's OK 2026-12-08): the walls stage, main's D40 clone
# learner at the pinned life, judged once on fresh seeds 3501-3700. Marks
# pinned in docs/walls § Marks (reading B, D126).
set -euo pipefail
cargo build --release --bin walls
mkdir -p runs
./target/release/walls --from 3501 --seeds 200 > runs/walls.txt
cat runs/walls.txt
