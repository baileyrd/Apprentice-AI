#!/usr/bin/env bash
# The long run for this branch's PR. Add the `judge` label to the PR to run
# it once on GitHub (long runs go there). Output: the `judge` artifact
# (stdout plus runs/).
#
# Card #1184 attribution (D152): REPORT ONLY, no verdict, no fresh seeds.
# Reruns the already-judged, spent seeds 3301-3500 in walking to separate
# look merging from the longer life. The judged run is 47820201201 (head
# f31d79f; D130, D131) and its artifact stays the record.
#   B: merging on (0.5), 400,000 steps
#   C: merging off,      800,000 steps
#   D: merging on (0.5), 800,000 steps (must reproduce the judged walking row)
set -euo pipefail
cargo build --release --bin hold
mkdir -p runs
H=./target/release/hold
S="--stage walking --from 3301 --seeds 200"
$H $S --merge 0.5 --steps 400000 --csv runs/b_merge_400k.csv > runs/b_merge_400k.txt &
b=$!
$H $S --steps 800000 --csv runs/c_off_800k.csv > runs/c_off_800k.txt &
c=$!
$H $S --merge 0.5 --steps 800000 --csv runs/d_merge_800k.csv > runs/d_merge_800k.txt &
d=$!
wait "$b"
wait "$c"
wait "$d"
for f in b_merge_400k c_off_800k d_merge_800k; do echo "== $f"; cat "runs/$f.txt"; done
