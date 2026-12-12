#!/usr/bin/env bash
# Reads every shard's prior.csv under runs/ together (D190, judged once), on
# the same BLOCK the shards used; the exact seed set is checked.
set -euo pipefail
: "${BLOCK:?no seed block is allocated (D190)}"
echo "candidate $(git rev-parse HEAD 2>/dev/null || echo unknown) block $BLOCK-$((BLOCK + 199))"
cargo build --release --bin prior
./target/release/prior --merge runs --expect "$BLOCK-$((BLOCK + 199))" | tee runs/report.txt
