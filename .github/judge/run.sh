#!/usr/bin/env bash
# The long run for this branch's PR. Add the `judge` label to the PR to run
# it once on GitHub (long runs go there). Output: the `judge` artifact
# (stdout plus runs/).
#
# Card #1219 transfer harness (D114–D118): reporting only, no verdict, spent
# seeds only.
# 1. Byte identity (D30): `decline` (default seeds 101-140) and `transfer`
#    (seeds 1-10) print and write the same as on main 77cc882, after
#    `forget_values` was split into `forget_own_values` + `forget_mushroom`.
#    decline's calibration.csv is left out: its pooled float sums vary in
#    the last digit from run to run on the same binary (hash-map order).
# 2. The baseline: `carry` on spent 1-200 (D118).
set -euo pipefail
base=77cc882fbe8f0a86ac892ee21d824fcd143e20c8
git fetch --depth=1 origin "$base"
git worktree add -q ../base "$base"
(cd ../base && cargo build --release --bin decline --bin transfer)
cargo build --release --bin decline --bin transfer --bin carry
mkdir -p runs
B=./target/release
O=../base/target/release
pids=()
$O/decline --out runs/decline_base > runs/decline_base.txt & pids+=($!)
$B/decline --out runs/decline_branch > runs/decline_branch.txt & pids+=($!)
$O/transfer --out runs/transfer_base > runs/transfer_base.txt & pids+=($!)
$B/transfer --out runs/transfer_branch > runs/transfer_branch.txt & pids+=($!)
for p in "${pids[@]}"; do wait "$p"; done
diff runs/decline_base.txt runs/decline_branch.txt
diff runs/decline_base/decline.csv runs/decline_branch/decline.csv
diff runs/transfer_base.txt runs/transfer_branch.txt
diff -r runs/transfer_base runs/transfer_branch
echo "byte identity: decline (stdout, decline.csv) and transfer (stdout, csv) match main 77cc882"
$B/carry --seeds 1-200 --out runs/carry | tee runs/carry.txt
echo "carry baseline written: runs/carry.txt, runs/carry/carry.csv, runs/carry/carry_raised.csv"
