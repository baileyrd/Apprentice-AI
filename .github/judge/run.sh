#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there), in SHARDS parallel jobs of the
# seed block; `report.sh` then reads all shards together. Output: the
# `judge-N` artifacts (stdout plus runs/shard-N/) and the `report` artifact.
#
# Card #1185 step 2 (D180, D181; Nano's OK 2026-12-10): the clone forecast as
# the prior for unseen squares, weight 0.5 floor 0 (picked before judging on
# spent 101-110, docs/hippo § Step 2), judged once on fresh seeds 4701-4900,
# 8 shards of 25. Marks 1-6 pinned in docs/hippo.
set -euo pipefail
SHARD="${SHARD:?SHARD (0-7) is set by the workflow}"
FROM=$((4701 + 25 * SHARD))
cargo build --release --bin hippo_prior
mkdir -p "runs/shard-$SHARD"
./target/release/hippo_prior --long --from "$FROM" --seeds 25 --weight 0.5 --floor 0 \
  --out "runs/shard-$SHARD" | tee "runs/shard-$SHARD/hippo_prior.txt"
