# Transfer: what knowledge carries into a new world

Card #1219, design D114–D118. This is the standing harness that rung 3 is
judged with. Bin `carry`, module `src/carry.rs`.

The older bin `transfer` (PR #9, patterns on or off, docs/patterns) is a
different test. It is unchanged, and its outputs stay byte-identical (D30).

Lessons (PR #8) did not transfer, because what the apprentice knew was mostly
one world's map. Patterns keyed on change and age did anticipate regrowth in
new worlds (PR #9). This harness measures, per seed, how much an upbringing
helps in a world the apprentice has never seen, and which learned store
carries that help. Adaptation, meaning the steps it takes to recover, is the
project's success measure. The apprentice is never told which world it is in
(D16).

Nothing here is a verdict. The baseline is reporting only, on spent seeds.
Later cards (#511, #513, #1221) judge against this harness on fresh seeds,
with marks they pin in their own docs.

## The life (D114)

A **plan** is: the upbringing config, K, steps per world, the unseen config,
unseen steps, and the unseen seed offset (`carry::Plan::new`). Later cards
name their own unseen world through it. Only the baseline plan is pinned
here:

- **Upbringing:** K = 4 worlds, all `life::bushes()`, 1,000 steps each, with
  world i on seed + 100·i. Bushes regrow in place, and hazards and walls use
  the defaults. The worlds share rules but not layouts.
- **Unseen world:** `bushes()` on seed + 6,000, for 6,000 steps. Its first
  4,000 steps are the same world as the shared life's bush test.
- **Minds:** today's default apprentice, `Setting::from(Recall::default())`
  with the felt mushroom on (D94), and mind seed = seed.

## Arms (D115)

One wipe at the start of the unseen world, after the K worlds:

| Arm | Wiped | Code |
|---|---|---|
| **E** experienced | nothing | |
| **P** patterns | the patterns network, as at birth | `model_mut().forget_patterns()` |
| **M** maps | the catalog of maps, fast beliefs, diary, active memory, doubt | `model_mut().forget_maps(..)` |
| **V** own values | valence, volatility, last seen, surprise, words heard and meanings, neuromod, crier | `forget_own_values()` |
| **U** mushroom | the felt-taught mushroom region, rewired as at birth | `forget_mushroom()` |
| **F** full reset | P + M + V + U on the same apprentice (the control) | |
| **N** newborn | a fresh apprentice, straight into the unseen world | `Setting::mind(seed)` |

`forget_values()`, which decline uses, is now `forget_own_values()` followed
by `forget_mushroom()`, with its behaviour unchanged.

The letters **W** (words) and **C** (concepts) are reserved. Concepts do not
exist yet. Words fill only when a mentor or peer speaks, and nobody speaks in
this life (D4), so a W arm would equal E. The first card that raises a life
with words splits `forget_words()` out of V and adds W.

Raised arms each raise the mind again from scratch. The apprentice cannot be
copied, and raising is deterministic, so every raised arm starts from the
same mind.

## Measures, unseen world only (D116)

- **Meals in the first 1,000 steps.** This is the main number, and higher is
  better.
- **Settle step**, where lower is better:
  - r(s) is the number of sleeps in steps s+1 … s+1,000, for s = 0, 100, …,
    5,000.
  - The final level L is sleeps in steps 4,001–6,000, divided by 2.
  - The band is L ± max(2, 0.25·L).
  - The settle step is the smallest s such that every r(s′) with s′ ≥ s lies
    in the band.
  - If r(5,000) lies outside the band, the settle step is 6,000 and `settled`
    is 0.
- **First-sight surprise**, where lower is better. The first time each square
  comes into view, take `model::error(predict(square − start), actual cell)`.
  This is read before that view is sensed, as false hopes are, and includes
  the squares in view at the start. Report the mean over all first sightings,
  each square once, and their count. The code reads it in the step loop's
  `before` hook, which is the same moment as D116's "stop at 0".
- **Also:** sleeps in the first 1,000 steps, the final level L per 1,000,
  sleeps over the whole world, and meals over the whole world.

All of these are read by watching the mind, so they do not change the life it
lives.

## Report (D117)

For each measure and each arm X in P, M, V, U and F, the report compares X
against N and against E, paired seed by seed. It shows the typical change
(`Interval::change`, 90% interval) and, beside it, the raw difference X − base
(`Interval::mean`). It also shows E against N, which is the transfer itself,
and each arm's own mean.

**Share lost** is (X − E)/(N − E) on seed means. A value of 0 means wiping
that store lost nothing that experience gave, and 1 means it brought the
apprentice back to a newborn. It is printed as n/a when transfer does not
show on that measure.

Files:

- `carry.csv` has one row per seed per arm: `seed,arm,meals_first_1k,
  settle_step,settled,surprise_first_sight,first_sights,sleeps_first_1k,
  sleeps_final_per_1k,sleeps,meals`.
- `carry_raised.csv` has `seed,world,sleeps,meals` for the K upbringing
  worlds, which are the same for every raised arm.

A later card pairs its candidate against these columns with
`apprentice::judge`.

## How to read it (D118), fixed before the baseline run

These are descriptive readings, not marks:

- **Experience transfers** on a measure if E − N's raw interval lies wholly
  on the better side of 0.
- **The control holds** if F − N's raw interval contains 0.
- **A store carries** the transfer on a measure if its share lost is at least
  0.5 and its X − E raw interval excludes 0.
- **A store contributes** if its share lost is at least 0.25.
- Shares need not add to 1. Nothing is read for a store on a measure where
  transfer does not show.

Q30 is open. The settle band and the main number were picked before anyone
saw how noisy bush-world sleeps are. A later card may re-pin them from this
baseline, through a new D# row, before any judging card pins its marks.

## Seeds (D118)

- **Baseline:** spent 1–200, the main block (D14).
- **Smoke:** spent 101–102.
- No fresh seeds are spent.

## Run

```sh
cargo run --release --bin carry -- --seeds 1-200 --out runs/carry
cargo run --release --bin carry -- --report runs/carry/carry.csv   # report only
```

On 4 cores this takes about 1.5 hours, so the baseline runs on GitHub from
the PR (`judge` label, `.github/judge/run.sh`). The same run first checks
byte identity: `decline` and `transfer` must match main 77cc882 exactly.

## Smoke (spent 101–102, 2 seeds, no reading)

This only shows that the harness runs. Two seeds read nothing:

- Meals in the first 1,000 steps: E 63.0, N 46.0, U 52.5, F 46.5.
- Settle step: E 400, N 1,050.
- All 14 lives settled.
- About 195 first sights per life.

## Baseline (spent 1–200)

Judge run [47812531355](https://github.com/baileyrd/Apprentice-AI/actions/runs/47812531355)
on head ede5400. The same run checked byte identity first: `decline` (stdout
and decline.csv) and `transfer` (stdout and CSV) match main 77cc882.

`results.txt` is the printed report, and `carry.csv` and `carry_raised.csv`
are the per-seed data. Reporting only, no verdict.

That run's report (`results.txt`) has no comparison for whole-world
`sleeps`; the measure was added to the bin afterwards (Codex review).
`results_derived.txt` is the full report including it, **derived** from the
run's committed `carry.csv` by `carry --report docs/transfer/carry.csv`
(same code and `judge` formulas, no life re-run). Apart from its first line
and the added `sleeps` block, it is byte-identical to `results.txt`.

Upbringing, mean per world (bush worlds 1–4):

| World | Sleeps | Meals |
|---|---|---|
| 1 | 9.3 | 48.5 |
| 2 | 4.7 | 61.3 |
| 3 | 4.5 | 63.9 |
| 4 | 4.4 | 65.4 |

### Means in the unseen world

| Measure | E | P | M | V | U | F | N |
|---|---|---|---|---|---|---|---|
| Meals, first 1k (main) | 66.3 | 66.5 | 68.0 | 64.9 | 55.5 | 49.0 | 49.5 |
| Settle step | 457 | 484 | 328 | 583 | 546 | 820 | 832 |
| Sleeps, first 1k | 4.34 | 4.26 | 3.42 | 5.22 | 5.55 | 9.12 | 8.96 |
| Sleeps, whole world (derived) | 8.36 | 8.12 | 7.07 | 9.03 | 9.66 | 13.61 | 13.31 |
| Meals, whole world | 440.1 | 441.1 | 442.5 | 439.8 | 425.1 | 419.2 | 419.7 |
| First-sight surprise | 0.67 | 0.66 | 0.69 | 0.67 | 0.67 | 0.65 | 0.65 |
| Sleeps per 1k, final | 0.83 | 0.74 | 0.75 | 0.76 | 0.77 | 0.75 | 0.73 |

Settled: 200/200 in every arm except V (198/200).

### Share lost, (X − E)/(N − E)

Raw X − E with its 90% interval is in brackets.

| Measure | P | M | V | U |
|---|---|---|---|---|
| Meals, first 1k | −1% (+0.23 [−0.25, +0.71]) | −10% (+1.72 [+1.28, +2.16]) | 9% (−1.44 [−1.86, −1.01]) | **64%** (−10.78 [−11.23, −10.33]) |
| Settle step | 7% (+27 [−73, +127]) | −34% (−129 [−242, −16]) | **34%** (+126 [+8, +244]) | 24% (+90 [−24, +203]) |
| Sleeps, first 1k | −2% (−0.08 [−0.32, +0.16]) | −20% (−0.93 [−1.16, −0.70]) | 19% (+0.88 [+0.66, +1.09]) | **26%** (+1.21 [+1.00, +1.41]) |
| Sleeps, whole world (derived) | −5% (−0.24 [−0.61, +0.13]) | −26% (−1.29 [−1.64, −0.95]) | 13% (+0.67 [+0.30, +1.03]) | **26%** (+1.31 [+0.93, +1.68]) |
| Meals, whole world | −4% (+0.92 [−0.13, +1.96]) | −11% (+2.31 [+1.48, +3.15]) | 2% (−0.33 [−1.34, +0.69]) | **73%** (−15.04 [−15.89, −14.18]) |

F loses 97–106% on every measure where transfer shows (106% on whole-world sleeps).

### Read by the rules fixed above (descriptive, not marks)

**Experience transfers** on five measures. Each line gives E − N raw with its
90% interval:

- meals in the first 1k: +16.8 [+16.3, +17.4]
- settle step: −376 [−495, −256]
- sleeps in the first 1k: −4.6 [−4.9, −4.4]
- whole-world sleeps: −4.96 [−5.41, −4.50]
- whole-world meals: +20.5 [+19.1, +21.8]

It does not show on first-sight surprise (E is slightly *worse*, +0.02
[+0.01, +0.03]) or on the final sleep level (+0.10 [+0.02, +0.19]). After
about 4,000 steps the newborn has caught up.

**The control holds** on four of the five: F − N contains 0 for the settle
step, sleeps in the first 1k, whole-world sleeps and whole-world meals. On
meals in the first 1k it misses narrowly: −0.45 [−0.82, −0.08]. A wiped
apprentice keeps its clock and its random-number stream, so it is not quite
a newborn. The miss is 3% of the 16.8-meal transfer.

**Stores:**

- **The mushroom (U) carries** the meal transfer: 64% of meals in the first
  1k and 73% of whole-world meals. It **contributes** to sleeps in the first
  1k and whole-world sleeps (26% each).
- **Own values (V) contribute** to the settle step (34%).
- **Patterns (P) carry nothing** on any measure: every share is within ±7%
  and every X − E interval contains 0, except the final level, where there
  is no transfer to read.
- **Maps (M) have negative shares**: wiping them *helps* in a new world.
  Meals in the first 1k go up by 1.7, the settle step drops by 129, and
  whole-world sleeps drop by 1.3. Old maps mislead in a new layout.

**Where the gap goes:** U and V together account for less than half of
the sleep gap (39% of whole-world sleeps, 45% of sleeps in the first 1k),
and M works against it. The rest shows only when everything is wiped
together, in F, so the stores do not act independently. Which pairs of
stores interact is not checked here.

### What it suggests, not checked

- The PR #9 finding that patterns carry regrowth across worlds (anticipation
  0.84 against 0.12) predates the felt mushroom (D94). Today the mushroom,
  keyed on the 3×3 arrangement, seems to do that job instead, and patterns
  add nothing over it here.
- Maps are the "one world's map" that stopped lessons transferring (PR #8),
  and here they cost the apprentice.
- First-sight surprise is flat (0.65–0.69 in every arm). It probably cannot
  show transfer in a world whose layout is new by design.
- The main number and the settle band are open to re-pinning (Q30): meals in
  the first 1k separate E from N with a tight interval, and the settle step
  is noisier (±120).
