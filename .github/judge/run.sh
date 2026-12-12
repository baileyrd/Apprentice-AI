#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there), in SHARDS parallel jobs of the
# seed block; `report.sh` then reads all shards together. Output: the
# `judge-N` artifacts (stdout plus runs/shard-N/) and the `report` artifact.
#
# Card #1722 (net_replay fix, D189-D191): `Recall::fixed_net` against today's
# default, judged once on fresh seeds 5101-5300 in 8 shards of 25. Marks
# pinned in docs/net-fix before any run.
set -euo pipefail
SHARD="${SHARD:?SHARD (0-7) is set by the workflow}"
FROM=$((5101 + 25 * SHARD))
cargo build --release --bin net_fix
mkdir -p "runs/shard-$SHARD"
./target/release/net_fix --seeds "$FROM-$((FROM + 24))" \
  --out "runs/shard-$SHARD" | tee "runs/shard-$SHARD/net_fix.txt"
