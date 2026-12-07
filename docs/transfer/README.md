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

Pending the GitHub run.
