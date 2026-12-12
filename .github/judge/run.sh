#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there), in SHARDS parallel jobs of the
# seed block; `report.sh` then reads all shards together. Output: the
# `judge-N` artifacts (stdout plus runs/shard-N/) and the `report` artifact.
#
# Card #1189 flip (D189; Nano's order 2026-12-12, seed use for measurement
# pre-approved): completion net on (default) vs off, marks pinned in
# docs/network § Prior, fresh seeds 5101-5300 in 8 shards of 25.
set -euo pipefail
SHARD="${SHARD:?SHARD (0-7) is set by the workflow}"
FROM=$((5101 + 25 * SHARD))
cargo build --release --bin prior
mkdir -p "runs/shard-$SHARD"
./target/release/prior --list "$FROM-$((FROM + 24))" \
  --out "runs/shard-$SHARD" | tee "runs/shard-$SHARD/prior.txt"
