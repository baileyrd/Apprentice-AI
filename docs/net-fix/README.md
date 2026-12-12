# Fixing network replay (card #1722)

Nano's order (2026-12-11, brain rule D151): `net_replay` is not parked. Fix it,
then turn it on. This PR is the fix, **off by default and byte-identical**;
the flip is its own PR (D1).

## Why it missed (docs/sleep-net, docs/fair-mix)

Teaching the patterns' network a *budget* of the day's most surprising
entries lost nothing at home and halved barren sleeps, but raised bush sleeps
(+41%) and barren false hopes (+1,986%). Two causes, found in earlier work:

1. **Surprises are mostly changes**, so a network fed surprises learns "it
   changes". A fair split (`fair_mix`: budget shared between changes and
   non-changes in the day's proportions) fixed false hopes (66 -> 2).
2. **A budget starves regrowth.** The network learns a fixed step per sample,
   so seeing a third of the samples means learning a third as fast. Fair mix
   left bush sleeps up (+126%).

## The fix

`Recall::net_boost: Option<f64>` (default `None`). With a network budget,
each taught sample of a group (changes, non-changes) learns `group size /
group taught` times as hard (importance weighting), at most the cap, and
never below 1. Rehearsed samples and confirmations keep the plain rate.
`Recall::fixed_net()` is the tuned setting: budget 200, rehearsal 64,
`fair_mix` on, `net_boost` 1.25.

## Tuning (spent seeds 101-110 only; means, A = today's default)

| Setting | bush taught | bush sleeps | barren sleeps | barren hopes | home wrong@100 |
|---|---|---|---|---|---|
| A | 35,911 | 4.5 | 4.8 | 4.3 | 0.6 |
| fair, budget 144 | 13,675 | 6.8 | 3.7 | 11.1 | 0.6 |
| + boost 2 | 14,565 | 14.6 | 5.7 | 22.4 | 0.3 |
| + boost 4 (or 8, 16) | 25,965 | 118.9 | 73.7 | 3.7 | 0.3 |
| + boost 1.25 | 13,536 | 5.1 | 4.8 | 8.6 | 0.3 |
| fair, budget 216 | 18,166 | 5.6 | 5.2 | 4.6 | 0.5 |
| **budget 200 + boost 1.25** | **17,128** | **5.0** | **4.1** | **4.7** | **0.2** |
| budget 216 + boost 1.25 | 18,106 | 5.1 | 5.0 | 5.1 | 0.6 |
| budget 200, rehearsal 96, boost 1.25 | 19,227 | 5.7 | 3.8 | 6.3 | 0.4 |

What it shows: a boost is a rate, and the network is near the edge of
stability at rate 0.2 with firm hidden units: from about 2x it overshoots and
the life collapses (bush sleeps 119, meals halved). The fix is mostly *more
samples* (budget 200 keeps work at about -52%) with a small boost for the rest.
Ten seeds are few; the judging run decides.

## Marks, pinned before any judging run (D13)

Fixed setting F against today's default A, paired seed by seed,
`apprentice::judge` (90% interval; met only if all of it is on the right
side), on a fresh seed block that **has not been chosen**: see Status.

1. **Less work.** Patterns taught in the bush world: at most -50% (typical change).
2. **Sleeps do not rise.** Bush sleeps and barren sleeps, each at most +10%.
3. **Home test is a hard limit (D15).** Wrong answers after 100 steps: raw
   mean difference upper bound at most +0.25.

Reported, not judged: bush and barren meals, barren false hopes (marks
reward meals and sleeps, never penalise false hopes, Nano 2026-10-30), raised sleeps.

This is measurement, not permission (D151): a pass or a miss does not by itself
flip the default; a miss means fix the piece.

## Run

`cargo run --release --bin net_fix -- --seeds 101-110` (tuning; prints the marks
on those seeds), `--merge DIR` reads shard CSVs.

`--merge DIR --seeds LIST` reads shard CSVs strictly: exact header, finite
metrics, a known arm, and exactly the planned seeds each with one A and one F
(tested on synthetic fixtures only).

## Status

Not judged. A judge run was started on 5101-5300 and stopped (Nano's review
comment on PR #104): that block overlaps the completed #103 judge run
48911427287, so it is **not fresh**, and it has no verified approval. Shards
0, 1, 3, 5, 6, 7 had finished and shards 2 and 4 were cancelled; no result was
read or used, none will be re-run, and the block is treated as spent. The judge
scripts and label were removed from this PR. A new block needs Nano's OK.
