# Seasons and moving food (card #1708)

Status: judged once on fresh 3901–4100 (D144, D149): (a) met, (b) unclear,
(c) met. **No seasonal rule shown**; see § Verdict. Design rows D133–D149;
Q33 closed (D149).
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

Judge run 47825889725 (head e5ba7b2). Byte identity held first: `carry` on
101–102 matches PR #81's head ede5400 and `transfer` matches main 9ed3d1c.
The run printed D138's barren line (3.37); D140's line is the one read.

| length | newborn sleeps/1k | D140 line (2 × 1.83) | viable |
|---|---|---|---|
| 150 | 9.82 | 3.67 | no |
| 250 | 8.93 | 3.67 | no |
| 400 | 6.65 | 3.67 | no |

**Pick: 250 kept** (D140's fallback). For a newborn the seasons world is
more than twice as hard as bushes at every tested length.

Arms at 250 (means over 10 seeds; first 1,000 steps of the unseen world):

| arm | meals 1k | latency 1k | ready 1k | sleeps/1k | meals vs E |
|---|---|---|---|---|---|
| E | 57.2 | 24.3 | 0.43 | 7.17 | |
| P | 58.4 | 26.3 | 0.27 | 7.65 | +2% [−2%, +6%] |
| M | 57.3 | 30.2 | 0.37 | 7.75 | −0% [−6%, +5%] |
| V | 54.9 | 25.0 | 0.47 | 8.03 | −4% [−8%, −0%] |
| U | 48.3 | 32.0 | 0.40 | 7.43 | −15% [−19%, −12%] |
| F | 42.5 | 28.9 | 0.30 | 8.65 | −25% [−31%, −20%] |
| N | 42.8 | 34.7 | 0.30 | 8.93 | −25% [−29%, −20%] |

Ready chance level 0.45. Marks previewed on these spent seeds (not a
verdict): at 250, (a) +33% [+25%, +41%], (b) −29% [−44%, −9%], (c) −0%
[−6%, +5%]; at 150, (a) +41%, (b) −36% [−48%, −21%], (c) −1% [−7%, +5%];
at 400, (a) +31%, (b) −6% [−53%, +87%], (c) +4% [−1%, +9%].

**What tuning showed (descriptive).** Wiping the maps or the patterns
costs no meals; wiping the mushroom (U, the view-to-eat values) costs
about 60% of the E–N gap, and all four together (F) cost all of it. So
what carries into the unseen world is a view-level eating skill, not a
place map, and no arm stands ready for the next band above chance. The
latency gain (b) is within that reading: a better eater finds the new
band's food sooner without expecting it. So if (b) is met on fresh seeds, it
may be measuring eating skill rather than a seasonal rule; this caveat goes
beside any verdict, not into the marks (D13, D142). Proposed judging block:
3901–4100, reserved until Nano OKs it (D143).

## Verdict (fresh 3901–4100, judged once)

Judge run [47845399191](https://github.com/baileyrd/Apprentice-AI/actions/runs/47845399191)
on head 19f41b6, season length 250, Nano's OK (D144). `judged/results.txt`
is the printed report; `judged/seasons.csv` is one row per seed and arm.

| arm | meals 1k | latency 1k | ready 1k | sleeps/1k | meals vs E |
|---|---|---|---|---|---|
| E | 56.6 | 31.2 | 0.37 | 7.66 | |
| P | 57.5 | 27.5 | 0.39 | 7.68 | +2% [+0%, +3%] |
| M | 57.3 | 31.0 | 0.32 | 7.54 | +1% [+0%, +2%] |
| V | 54.5 | 32.2 | 0.34 | 7.85 | −3% [−5%, −2%] |
| U | 45.2 | 36.8 | 0.34 | 8.28 | −20% [−21%, −18%] |
| F | 42.5 | 33.7 | 0.34 | 8.60 | −24% [−25%, −23%] |
| N | 42.4 | 35.1 | 0.31 | 8.65 | −24% [−26%, −23%] |

Ready chance level 0.45.

- **(a) transfer exists**: E vs N meals +32% [+30%, +34%], raw +14.20
  [+13.45, +14.94]: **met**. Beside it, the #1219 bushes baseline (spent
  1–200, docs/transfer): E − N +16.8 [+16.3, +17.4], E 66.3 vs N 49.5.
- **(b) anticipation**: E vs N latency −14% [−21%, −6%], raw −3.94 [−6.47,
  −1.41]: **unclear** (the interval crosses −10%).
- **(c) rule not map**: M vs E meals +1% [+0%, +2%], raw +0.72 [+0.07,
  +1.37]: **met**.

**Reading (D137, D149).** A seasonal rule is read only from (b) met, so **today's
apprentice shows no seasonal rule yet**. That is a result, not a cue to
change the world or the marks. (a) and (c) say experience carries and the
map does not carry it. The stores agree with the bushes baseline: the
mushroom (U) carries 80% of the meal gap here (64% in bushes), and no arm
stands ready for the next band above chance (0.31–0.39 vs 0.45). What
carries is the view-level eating skill that already carries in bushes
worlds. The latency caveat (D142) stands: the small latency gain is what a
better eater gets without expecting the band. The viability line is
reported too: newborn 8.65 sleeps/1k vs line 4.24 (2 × bushes newborn
2.12): not viable (barren 3.01, context only). No default changes (D1).
Seeds 3901–4100 are now spent; next fresh 4101+ (D149).

Tuning preview at 250 (spent 101–110, not a verdict, D142): (a) +33% [+25%,
+41%], (b) −29% [−44%, −9%], (c) −0% [−6%, +5%]; see § Tuning.
