#!/usr/bin/env bash
# The judging run for this branch's PR. Add the `judge` label to the PR to
# run it once on GitHub (long runs go there), in SHARDS parallel jobs of the
# seed block; `report.sh` then reads all shards together. Output: the
# `judge-N` artifacts (stdout plus runs/shard-N/) and the `report` artifact.
#
# Card #511 (D166-D169; Nano's OK 2026-12-09): landmarks gain 2, cap 8 (tuned
# on spent 101-110, docs/recognition § Landmarks), judged once on fresh seeds
# 4501-4700, split into 8 shards of 25. Marks pinned in docs/recognition.
set -euo pipefail
SHARD="${SHARD:?SHARD (0-7) is set by the workflow}"
FROM=$((4501 + 25 * SHARD))
cargo build --release --bin landmarks
mkdir -p "runs/shard-$SHARD"
./target/release/landmarks --seeds "$FROM-$((FROM + 24))" --gain 2 --cap 8 \
  --out "runs/shard-$SHARD" | tee "runs/shard-$SHARD/landmarks.txt"
