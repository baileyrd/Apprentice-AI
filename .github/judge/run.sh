#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# D94/D95 default flip (felt-taught mushroom on by default): reproduction on
# spent seeds only, no verdict, no fresh seeds. The default must be exactly
# the judged M arm, so both judged runs must come back byte for byte:
# - `mushroom_felt` on 2701-2900 against 8ec8c1e (judged in run 47686846108)
# - `mushroom_adapt` on 2901-3100 against 11b6f61 (judged in run 47699888739)
set -euo pipefail
for head in 8ec8c1e0bbfaa62c81f8204e00758a6d233ec7e3 11b6f61; do
  git fetch --depth=50 origin "$head" 2>/dev/null || git fetch origin
done
git worktree add -q ../felt 8ec8c1e0bbfaa62c81f8204e00758a6d233ec7e3
git worktree add -q ../adapt 11b6f61
(cd ../felt && cargo build --release --bin mushroom_felt)
(cd ../adapt && cargo build --release --bin mushroom_adapt)
cargo build --release --bin mushroom_felt --bin mushroom_adapt
mkdir -p runs
B=./target/release
pids=()
../felt/target/release/mushroom_felt --range 2701-2900 --out runs/felt_base > runs/felt_base.txt & pids+=($!)
$B/mushroom_felt --range 2701-2900 --out runs/felt_branch > runs/felt_branch.txt & pids+=($!)
../adapt/target/release/mushroom_adapt --range 2901-3100 --out runs/adapt_base > runs/adapt_base.txt & pids+=($!)
$B/mushroom_adapt --range 2901-3100 --out runs/adapt_branch > runs/adapt_branch.txt & pids+=($!)
for p in "${pids[@]}"; do wait "$p"; done
diff runs/felt_base.txt runs/felt_branch.txt
diff -r runs/felt_base runs/felt_branch
echo "felt reproduced: mushroom_felt 2701-2900 stdout and CSV identical to 8ec8c1e (run 47686846108)"
diff runs/adapt_base.txt runs/adapt_branch.txt
diff -r runs/adapt_base runs/adapt_branch
echo "adapt reproduced: mushroom_adapt 2901-3100 stdout and CSV identical to 11b6f61 (run 47699888739)"
