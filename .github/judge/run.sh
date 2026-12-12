#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there), in SHARDS parallel jobs of the
# seed block; `report.sh` then reads all shards together. Output: the
# `judge-N` artifacts (stdout plus runs/shard-N/) and the `report` artifact.
#
# Replay budget flip (D189; Nano's order 2026-12-11, measurement not
# permission, D151): `sleep` arms A (whole diary) vs B (budget 144, today's
# default) and C vs D with the gate, judged once on fresh seeds 5101-5300,
# split into 8 shards of 25. Rules pinned in docs/sleep/README.md.
set -euo pipefail
SHARD="${SHARD:?SHARD (0-7) is set by the workflow}"
FROM=$((5101 + 25 * SHARD))
cargo build --release --bin sleep
mkdir -p "runs/shard-$SHARD"
./target/release/sleep --seeds 25 --from "$FROM" --out "runs/shard-$SHARD" \
  | tee "runs/shard-$SHARD/sleep.txt"
