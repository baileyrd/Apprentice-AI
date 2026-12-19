#!/usr/bin/env bash
# Wired as report.sh for this PR only (measurement run, 4701-4900). Reads every
# shard's hippo_prior.csv under runs/ together; fails closed: needs the BLOCK
# the shards used, and the binary accepts exactly that 200-seed set.
set -euo pipefail
BLOCK="${BLOCK:-4701}"
cargo build --release --bin hippo_prior
./target/release/hippo_prior --merge runs --block "$BLOCK" | tee runs/report.txt
