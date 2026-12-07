#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there). Output: the `judge`
# artifact (stdout plus runs/).
#
# D94/D95 reproduction (felt-taught mushroom on by default, PR #72): spent
# seeds only, no verdict, no fresh seeds. Main's default must be exactly the
# judged M arm, so both judged runs must come back byte for byte against
# their saved outputs (copied from the runs' `judge` artifacts into
# .github/judge/expected/):
# - `mushroom_felt` on 2701-2900: judgment.csv of run 47686846108
# - `mushroom_adapt` on 2901-3100: stdout and judgment.csv of run 47699888739
# The first attempt (run 47721807770) rebuilt both baselines too and hit the
# job's time limit.
set -euo pipefail
cargo build --release --bin mushroom_felt --bin mushroom_adapt
mkdir -p runs
B=./target/release
E=.github/judge/expected
$B/mushroom_felt --range 2701-2900 --out runs/felt > runs/felt.txt & felt=$!
$B/mushroom_adapt --range 2901-3100 --out runs/adapt > runs/adapt.txt & adapt=$!
wait $felt
cmp $E/felt_judgment.csv runs/felt/judgment.csv
echo "felt reproduced: mushroom_felt 2701-2900 judgment.csv identical to run 47686846108"
wait $adapt
cmp $E/adapt_judged.txt runs/adapt.txt
cmp $E/adapt_judgment.csv runs/adapt/judgment.csv
echo "adapt reproduced: mushroom_adapt 2901-3100 stdout and judgment.csv identical to run 47699888739"
