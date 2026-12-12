#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there), in SHARDS parallel jobs of the
# seed block; `report.sh` then reads all shards together. Output: the
# `judge-N` artifacts (stdout plus runs/shard-N/) and the `report` artifact.
#
# Card #1189 flip (D190; Nano's order 2026-12-12 for the flip only): completion
# net on (default) vs off, marks pinned in docs/network § Prior. No seed block
# is allocated: 5101-5300 is spent (this PR's run 48911427287), 5301-5500 is not allocated here.
# The run needs BLOCK, the block's first seed, set only on Nano's decision;
# the label-only workflow does not set it, so it stops before building.
set -euo pipefail
SHARD="${SHARD:?SHARD (0-7) is set by the workflow}"
BLOCK="${BLOCK:?no seed block is allocated (D190); set BLOCK to its first seed only on the owner decision}"
FROM=$((BLOCK + 25 * SHARD))
echo "candidate $(git rev-parse HEAD 2>/dev/null || echo unknown) block $BLOCK-$((BLOCK + 199)) shard $SHARD"
cargo build --release --bin prior
mkdir -p "runs/shard-$SHARD"
./target/release/prior --list "$FROM-$((FROM + 24))" \
  --out "runs/shard-$SHARD" | tee "runs/shard-$SHARD/prior.txt"
