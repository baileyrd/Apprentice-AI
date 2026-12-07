# Seasons and moving food (card #1708)

Status: design and marks pinned before any run (D13). Design rows
D133–D139, open question Q33. Built, smoked and tuned on spent seeds only;
**not judged**. Judging waits for Nano's OK on a fresh block (D137, D138).
The world is off in every default life (D1, D30). Picked in #1223 (D127,
docs/next-world).

## Why

A place map wins in today's worlds: what was where stays true. Here food
moves on a schedule that is the same in every world, so once it has moved,
remembering where it was stops paying, and only a rule ("next, food is one
band south") keeps the apprentice fed. The transfer harness (#1219,
docs/transfer) can then tell a learned rule from a memorised map.

## The world (D133, D134)

`sim::Config` gains `seasons: Option<Seasons>`, skipped in JSON when absent,
so every existing world and output is byte-identical (D30); a world without
seasons takes no extra rng draw and no new code path.

- The grid's rows are cut into `bands` equal horizontal bands: band i is rows
  [i·h/bands, (i+1)·h/bands). Food grows only in the season's band.
- At t = 0 the grid is generated as before, then its food is cleared and
  `food_count` food is sown on empty band-0 squares; the wake square is drawn
  from empty squares after that, so it never holds food.
- Every `length` steps the season turns: the band moves one south (y+1), the
  bottom band wrapping to the top. All food in the old band, grown and
  regrowing, withers; the new band gets `food_count` food on random empty
  squares inside it, never under the agent, drawn fresh from the world's rng
  (as many as fit if room is short). Within a season bushes regrow in place.
- Same rule (south, length, bands, band 0 at t = 0) in every world; layout,
  wake square and bush spots differ per seed. No season, band, clock or world
  id is an input (D7, D8, D16).
- `life::seasons()` = `life::bushes()` (12x12, 5 food, bush delay 30) plus 3
  bands of 4 rows and a 250-step season: 4 turns per 1,000-step world.

## Measures (D135)

`seasons::Tracker` watches any agent from the world and its steps alone.

- **Anticipation latency**: per turn, steps from the turn to the first meal
  in the new band, capped at the season's length. A meal on the turning step
  was in the old band and does not count. A turn on the world's last step is
  not counted (it was never lived).
- **Ready share**: share of turns at which the agent stood in the new band or
  one row from it (no wrap). Descriptive only; reported beside its chance
  level (rows that count / 12: 0.50 for the middle band, 0.42 at the edges).
- Meals, sleeps and the #1219 measures (D116) per arm.

The marked readings use turns that begin in the first 1,000 steps of the
unseen world (3 turns at length 250), as D116's main window does.

## Harness (D136)

`seasons::plan(world)` = `carry::Plan::new(world, 4, 1000, world, 6000,
6000)`: four seasons worlds of 1,000 steps (seeds +0, +100, +200, +300), then
an unseen seasons world on seed + 6,000 for 6,000 steps. All seven arms of
docs/transfer: E experienced, P patterns wiped, M maps wiped, V own values
wiped, U mushroom wiped, F all four, N newborn. `carry::row_watched` adds one
watcher per arm; the #1219 baseline plan and its outputs are unchanged.

Caveat (Q33): bands are the same rows in every world. Maps are keyed by
place relative to the wake square, and wake squares differ per seed, so a
carried map can hold at most a smeared band prior; M reads how much it
carries.

Bin: `cargo run --release --bin seasons -- --seeds 101-110 --length 250
--out runs/seasons`. Prints each arm, the marks (a preview unless the seeds
are the judging block, which is unset), and the viability check; writes
`seasons.csv` (one row per seed and arm; CSV only, D141).

## Marks (D137), pinned before any run

Judged once on 200 fresh seeds after Nano OKs the block, by docs/judging:
paired typical change, 90% interval, met only when the whole interval is on
the right side. Unseen seasons world, first 1,000 steps:

- **(a) transfer exists**: E vs N meals, typical change ≥ +10%.
- **(b) anticipation**: E vs N anticipation latency, typical change ≤ −10%.
- **(c) rule not map**: M vs E meals within ±10%: met if the whole interval
  lies inside [−10%, +10%], missed if wholly outside on one side, else
  unclear.

**Reading.** (a) alone does not show a seasonal rule (eating and hazard
skills carry in bushes worlds too; quote the #1219 baseline beside it). A
seasonal rule is read only from (b) met; (a) and (c) met as well means
something besides the map carries it. (a) or (b) missed: today's apprentice
holds no seasonal rule yet. That is a result, not a cue to change the world
or the marks. No default change follows from any outcome.

## Tuning (D138, yardstick corrected by D140)

One knob: season length ∈ {150, 250, 400}, on spent 101–110 (smoke on
101–102). Picked by viability, never by the marked gap: a length is viable
if a newborn's mean sleeps per 1,000 steps in the unseen seasons world is at
most **2×** a newborn's in the unseen `life::bushes()` world (same seeds
101–110, same 6,000 steps, same seed offset). Keep 250 if viable, else the
shortest longer length that is; if none is, keep 250 and report "for a
newborn the seasons world is more than twice as hard as bushes at every
tested length". Learner settings are not tuned.

**Disclosure.** D138 first pinned the yardstick as a newborn in
`life::barren()`. That world regrows eaten food at once elsewhere
(`Regrowth::Anywhere`), so it is an easy world, not a starving one (D24).
D140 replaced it after the 101–102 smoke had been seen (seasons newborn
10.92 sleeps/1k, barren newborn 3.92, no bushes figure yet) and before any
101–110 tuning row was read. The GitHub grid was started under D138's line;
its barren line is context only. The bushes yardstick on 101–110 was run
locally (newborn, Recall::default()): **1.83 sleeps/1k**, so the line is
3.67; barren newborn 3.37 (context).

### Smoke, 101–102, length 250

| arm | meals 1k | latency 1k | ready 1k | sleeps/1k |
|---|---|---|---|---|
| E | 52.0 | 18.3 | 0.50 | 8.58 |
| P | 49.5 | 45.0 | 0.17 | 9.50 |
| M | 46.5 | 55.0 | 0.50 | 9.50 |
| V | 47.0 | 33.7 | 0.50 | 10.00 |
| U | 46.0 | 31.5 | 0.50 | 9.00 |
| F | 41.5 | 21.7 | 0.17 | 9.83 |
| N | 42.5 | 28.0 | 0.00 | 10.92 |

Two seeds only; not a reading.

### Tuning grid, 101–110

Pending (GitHub run).
