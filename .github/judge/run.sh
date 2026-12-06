#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# Card #1701 step 2 (docs/mushroom-felt, D88), with Nano's OK for fresh
# seeds and Q21 (both 2026-12-06). Step 1 ran on head 55fbabf (judge run 47661096717).
# Mark 5 (the `life::Setting` change): `neuromod_routes` default tuning
# stdout (spent 111-120) identical to main. Fails on any diff.
# Smoke on spent 101-102, then judged once on fresh 2701-2900.
set -euo pipefail
git fetch --depth=1 origin main
git worktree add -q ../main FETCH_HEAD
(cd ../main && cargo build --release --bin neuromod_routes)
cargo build --release --bin neuromod_routes --bin mushroom_felt --bin mushroom_why
mkdir -p runs
# Reported only (D88): the felt-taught mushroom traced on spent 101-110.
./target/release/mushroom_why --felt > runs/why_felt.txt &
why=$!
../main/target/release/neuromod_routes > runs/nr_main.txt &
nr_main=$!
./target/release/neuromod_routes > runs/nr_branch.txt
wait "$nr_main"
diff runs/nr_main.txt runs/nr_branch.txt
echo "mark 5 met: neuromod_routes tuning stdout identical to main ($(git -C ../main rev-parse --short HEAD))"
./target/release/mushroom_felt --range 101-102 --out runs/smoke
./target/release/mushroom_felt --range 2701-2900 --out runs/mushroom-felt
wait "$why"
cat runs/why_felt.txt
