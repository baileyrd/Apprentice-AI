#!/usr/bin/env bash
# The long run for this branch's PR. Add the `judge` label to the PR to run
# it once on GitHub (long runs go there). Output: the `judge` artifact
# (stdout plus runs/).
#
# Card #1708 seasons world (D133–D139): tuning only, spent seeds only, no
# verdict.
# 1. Byte identity (D30): `carry` on 101-102 prints and writes the same as
#    on PR #81's head ede5400 (the seasons watcher plumbing changes nothing),
#    and `transfer` (seeds 1-10) the same as on main 9ed3d1c (Config gains a
#    skipped-if-absent field).
# 2. Tuning (D138): `seasons` on spent 101-110 at season lengths 150, 250,
#    400.
set -euo pipefail
carry_base=ede540066623567aaa351072485834391b7a5f94
main_base=9ed3d1c2a32ae555f485efa649c006318db4e591
git fetch --depth=1 origin "$carry_base" "$main_base"
git worktree add -q ../carry_base "$carry_base"
git worktree add -q ../main_base "$main_base"
(cd ../carry_base && cargo build --release --bin carry)
(cd ../main_base && cargo build --release --bin transfer)
cargo build --release --bin carry --bin transfer --bin seasons
mkdir -p runs
B=./target/release
../carry_base/target/release/carry --seeds 101-102 --out runs/carry_base > runs/carry_base.txt
$B/carry --seeds 101-102 --out runs/carry_branch > runs/carry_branch.txt
../main_base/target/release/transfer --out runs/transfer_base > runs/transfer_base.txt
$B/transfer --out runs/transfer_branch > runs/transfer_branch.txt
diff runs/carry_base.txt runs/carry_branch.txt
diff -r runs/carry_base runs/carry_branch
diff runs/transfer_base.txt runs/transfer_branch.txt
diff -r runs/transfer_base runs/transfer_branch
echo "byte identity: carry (101-102) matches ede5400, transfer matches main 9ed3d1c"
for length in 150 250 400; do
  $B/seasons --seeds 101-110 --length "$length" --out "runs/seasons_$length" | tee "runs/seasons_$length.txt"
done
