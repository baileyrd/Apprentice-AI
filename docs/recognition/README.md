# Recognising a world: stronger evidence before going back

## Rules fixed before any run

These were written before any run, tuning seeds included. Settings may be
tuned on seeds 101–110 against these rules; the final check is one run on
seeds 1–10. The apprentice is never told which world it is in, and gets no
cue for it; it can only compare what it senses with its own maps.

A **mix-up** is a seed where, in the A/B/A test, the apprentice spends more
than 100 of its 3,000 steps in world B using the map it made in world A.

1. **Coming back to A.** Median relearn savings (second A time / first A
   time) are at most 0.30, from 0.46.
2. **Fewer mix-ups.** At most 2 of 10 seeds, from 4.
3. **No regression.** Every earlier rule still holds:
   - B still gets learned in 10 of 10 seeds;
   - the patterns rules (anticipation ≥ 0.5 and ≥ 0.2 above without;
     bush-world sleeps with patterns ≤ 10% above without);
   - re-mapping moved walls when fed in the bush world, ≥ 9 of 10;
   - phase 2 wall test, median ≤ 798 steps.

## The change

Before, when the map in use stopped fitting, it went back to any old map
whose running error was under the misfit line. That running error rests on
about 50 sightings (5 or 6 steps), and in a stretch of open ground almost any
map fits. So a few steps in world B that happened to look like A were enough
to go back to A's map, and B's sightings were then written into A's map.

Now an old map is recalled only if it fits **and** its running error is at
least 0.15 lower than the active map's (`Recall::margin`). A near tie is not
evidence. Nothing else changed. It still gets no label or cue for the world;
it only compares its own maps with what it senses.

**Tuning, disclosed.** On seeds 101–110 I tried two ideas: waiting for the
active map to misfit for 100 or 300 sightings before any recall, and the
margin (0.05 to 0.25). Waiting slowed the return to A (savings 0.50 at 300).
The margin alone took spare-seed mix-ups from 3 to 0 and savings from 0.25
to 0.14, for any margin from 0.1 to 0.25. I picked 0.15, the middle of that
range, and dropped the wait.

Reproduce:

```sh
cargo run --release --bin relearn -- --out docs/recognition/relearn
cargo run --release --bin transfer -- --out docs/recognition
cargo run --release --bin adapt -- --change walls --bushes --out docs/recognition/walls-bushes
cargo run --release --bin adapt -- --change walls --out docs/recognition/walls
```

## Results (seeds 1–10, one run)

| Rule | Before | After | Met? |
|---|--:|--:|---|
| 1. Median relearn savings ≤ 0.30 | 0.46 | 0.37 | **no** |
| 2. Mix-ups ≤ 2 of 10 | 4 | 3 | **no** |
| 3. B learned in 10 of 10 | 10 | 10 | yes |
| 3. Anticipation ≥ 0.5 and ≥ 0.2 above without | 0.93 vs 0.12 | 0.77 vs 0.13 | yes |
| 3. Bush-world sleeps ≤ 10% above without | 10.5 vs 38.5 | 10.5 vs 38.5 | yes |
| 3. Walls re-mapped when fed, bush world, ≥ 9 of 10 | 10 (222 steps) | 10 (333 steps) | yes |
| 3. Phase 2 wall test, median ≤ 798 steps | 427 | 427 | yes |

Steps spent in world B on A's map, per seed (more than 100 is a mix-up):

| Seed | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Before | | | | 234 | 3000 | 707 | | 2998 | | |
| After | 71 | 36 | 34 | **186** | **3000** | **142** | 36 | 35 | 35 | 35 |

Per-seed numbers are in [relearn/relearn.csv](relearn/relearn.csv) (column
`mixed_up`), [transfer.csv](transfer.csv), and the `walls` folders.

## What it means

- **Going back on weak evidence was a real cause, and the margin helps.**
  Seed 8 no longer goes back to A's map in B (2,998 steps before, 35 now).
  Seeds 4 and 6 still go back, but briefly: 186 and 142 steps, against 234
  and 707. Median savings fell from 0.46 to 0.37, though the median time
  back to A barely moved (48 steps against 42): the gain is in the per-seed
  ratios. Both headline rules still missed.
- **Seed 5 is a different failure.** It spends all 3,000 B steps on A's map:
  it never decides B is a new world at all, because A's map keeps fitting
  well enough. Stronger evidence for going back cannot fix that; it needs
  better evidence for "this is somewhere new".
- **The spare seeds flattered the fix.** On 101–110 it removed every
  mix-up. On 1–10 it removed one of four.
- **One cost.** Re-mapping moved walls in the bush world now takes 333 steps
  against 222. Still 10 of 10, well within the rule.

## Landmarks

Card #511, rows D166–D169. Pinned here before any run (D13). Off by default
(`Recall::landmarks: None`); with it off every output is byte-identical (D30).

**The piece.** Each map keeps, per square it has sighted while active, `n`
sightings and `c` of them that differed from the previous sighting of that
square. Stability `s = 1 − c/n`; weight `w = 1 + gain · s · min(n, cap)/cap`.
A map's fit (the running error the `misfit` line and `margin` compare)
becomes a `w`-weighted running mean over the squares in view. Nothing reads
what a square holds, and nothing says which world it is (D7, D8, D16). The
earlier hard filter (docs/home § Tuning) met none of the home rules; this
weights instead of dropping.

**Marks.** One candidate (the tuned `gain`, `cap`) against the same code
off, paired per seed, 90% intervals (docs/judging), met only if the whole
interval is on the right side.

1. **M1, home test (hard limit, D15).** Wrong answers per home test after
   100 steps, raw on − off, upper end ≤ +0.25. Reported beside it: wrong
   after 300 steps and the three home rules. A gain is read as the whole
   interval below 0, never required.
2. **M2, adaptation.** #1219 carry harness, arm E in the unseen world, meals
   in the first 1,000 steps, typical change, lower end ≥ −5%.
3. **M3, bush sleeps.** Bush test meals lower end ≥ −5%; bush test sleeps
   upper end ≤ +5% (the better direction for each).

Met only if M1, M2 and M3 all hold. A miss means fix the piece, not drop it
(D151); the marks are never recast.

**Tuning.** `gain` ∈ {1, 2, 4} × `cap` ∈ {4, 8, 16}, spent seeds 101–110,
smoke on 101–102, picked by M1 first, never by M2 or M3. Every row is
disclosed below before judging. Judging: block 4501–4700, allocated by
Nano's OK on 2026-12-09 and spent once the run starts (D14); one candidate
(gain 2, cap 8), one run, in 8 shards of 25 seeds merged by `--merge`.

Reproduce: `cargo run --release --bin landmarks -- --grid` (tuning),
`--seeds 4501-4700 --gain 2 --cap 8` (judging; on GitHub, the `judge` label).

### Tuning, disclosed (spent seeds 101–110, home test only, D169)

Wrong answers per home test after 100 steps, mean over 10 seeds; off = 0.600.
Raw on − off, 90% interval.

| gain | cap | wrong@100 | on − off |
|--:|--:|--:|---|
| 1 | 4 | 0.700 | +0.100 [−0.195, +0.395] |
| 1 | 8 | 0.400 | −0.200 [−0.610, +0.210] |
| 1 | 16 | 0.400 | −0.200 [−0.610, +0.210] |
| 2 | 4 | 0.200 | −0.400 [−0.903, +0.103] |
| 2 | 8 | 0.200 | −0.400 [−0.903, +0.103] |
| 2 | 16 | 0.400 | −0.200 [−0.610, +0.210] |
| 4 | 4 | 0.400 | −0.200 [−0.419, +0.019] |
| 4 | 8 | 0.400 | −0.200 [−0.419, +0.019] |
| 4 | 16 | 0.400 | −0.200 [−0.419, +0.019] |

Pick by M1 first: gain 2 with cap 4 and cap 8 tie. The tie was not pinned;
I took cap 8, the design default (D166). **Candidate: gain 2, cap 8.** All
but one cell stay inside the D15 limit; nothing here is a verdict (ten seeds,
spent, tuning only).

Smoke of the candidate on the same spent seeds (full `landmarks` run, 101–110;
not a verdict, these seeds shaped the pick): M1 −0.400 [−0.903, +0.103];
wrong@300 −0.200 [−0.610, +0.210]; M2 carry E meals first 1k +0.8%
[−2.4%, +4.2%] (67.8 → 68.3); M3 (per 1,000 steps) bush meals +0.5%
[−0.3%, +1.3%], bush sleeps −8.8% [−16.0%, −1.1%] (1.12 → 0.90). Home rules
off → on: at 100 steps home 9 → 10 of 10, changed 9 → 9, strangers 26 → 29 of
30; at 300 steps strangers 26 → 29, changed 10 → 9. Carry settle step E 160 →
110, P 250 → 170, M 80 → 80; meals P 69.2 → 67.0, M 69.1 → 69.1. (An earlier
smoke on 4,000-step totals gave sleeps −12.6%; the per-1k rates are the pinned
measure.) Judging on 4501–4700 is started from the `judge` label; results are added below.

### Judging results (seeds 4501–4700, one run, GitHub run 48343923153)

Landmarks on (gain 2, cap 8) against the same code off, paired per seed, 200
seeds, 8 shards merged by `landmarks --merge`. **All three marks met (D172).**

| Mark | Result | Met? |
|---|---|---|
| M1 home wrong@100, raw on − off, upper ≤ +0.25 | +0.000 [−0.061, +0.061] (0.420 → 0.420) | met |
| M2 carry E meals first 1k, lower ≥ −5% | +0.4% [−0.1%, +1.0%] (66.3 → 66.6) | met |
| M3 bush meals per 1k, lower ≥ −5% | +0.3% [+0.1%, +0.5%] | met |
| M3 bush sleeps per 1k, upper ≤ +5% | −3.2% [−5.8%, −0.5%] (1.62 → 1.53) | met |

Reported, not judged: wrong@300 −0.040 [−0.106, +0.026]. Home rules, off → on,
at 100 steps: home 199 → 199 of 200, changed home 180 → 189 of 200,
strangers 537 → 528 of 600; at 300 steps: changed 178 → 191, strangers
537 → 532. Carry settle step E 390 → 448, P 452 → 376, M 350 → 420; meals P
66.1 → 66.0, M 67.5 → 67.6.

Reading: nothing breaks. The home test total is unchanged at 100 steps,
because the landmark weighting trades about nine more changed homes
recognised for about nine more strangers taken for home. The one clear gain
is a small fall in bush sleeps. Per D151 the piece is not a candidate on
trial, so it can be offered on by default in its own PR; that needs Nano's OK
(D1) and the home test limit holds (M1 upper +0.061). The stranger trade is
worth his eye before he decides.
