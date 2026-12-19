#!/usr/bin/env bash
# Card #1185 measurement run (Nano: "go", 2026-12-18; card #1722 order: judging is
# measurement, not permission, D151). Wired as run.sh for this PR only; main keeps
# net_fix's. Step 2 prior (weight 0.5, floor 0, docs/hippo) on vs off, 8 shards of
# 25 on seeds 4701-4900, spent once this runs. BLOCK may be overridden by env.
set -euo pipefail
BLOCK="${BLOCK:-4701}"  # Nano's go, 2026-12-18: 4701-4900, spent once this runs
SHARD="${SHARD:?SHARD (0-7) is set by the workflow}"
FROM=$((BLOCK + 25 * SHARD))
cargo build --release --bin hippo_prior
mkdir -p "runs/shard-$SHARD"
./target/release/hippo_prior --long --from "$FROM" --seeds 25 --weight 0.5 --floor 0 \
  --out "runs/shard-$SHARD" | tee "runs/shard-$SHARD/hippo_prior.txt"
