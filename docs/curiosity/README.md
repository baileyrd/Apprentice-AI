# Curiosity as learning progress (card #444)

Design D164 (rescope) and D165 (smallest form); open question Q37 (does a
never-seen block need an exploration bonus beyond staleness). Off by default;
with it off every output is byte-identical (D30; checked: `staged_grid`
stdout and CSVs, main 173e7da vs this branch). A default change is its own
PR with Nano's OK (D1, D151). Nothing here is judged on fresh seeds.

## What is built

- `src/curiosity.rs`: `Progression`. The apprentice's own dead-reckoned frame
  is cut into square blocks (default 4 x 4, no world id, D16). Each viewed
  square's prediction error is charged to *that square's* block and read
  through `staging::Progress` against a base-rate control (what a predictor
  that ignores the square would say: running kind frequencies, +1 smoothing).
  A noise block normalises to about 1 and shows no fall. **Gain** = the fall
  in normalised error between the last two windows, floored at 0
  (`Progress::gain`, read-only; `record` untouched). Per-block windows are 40
  observations, checked every 10.
- `Apprentice::curious(Curiosity)`: the planner's novelty becomes
  `weight * gain(block of target) * (1 - hunger) + staleness`. The entropy
  term is replaced, not added to (it is what keeps noise attractive). The
  gate is the existing `hunger` (0 at or above setpoint 80), so there is no
  new threshold; the one new weight is `Curiosity::weight` (default 5).
- `WorldModel::observe_with` reports each square's error; `observe` is
  unchanged in value and order.
- `bin curiosity`: bush lives with and without progress curiosity, then again
  with a noise fixture (every sensing in one block replaced by a random
  one; the fixture lives in the bin, not in `sim::Config`).
- The neuromod reward tie (#1597) is a later PR under the same card (D165).

## Marks (pinned before any judging run, D13)

Hard, deterministic, in the test suite:
1. Prefers a block it is learning to a noise block (`progress_curiosity_prefers_learnable_to_noise`).
2. Leaves a mastered block: its utility falls to an unseen block's
   (`progress_curiosity_leaves_a_mastered_region`).
3. Switches to food as hunger rises: at hunger 0 the learning block beats
   known food, at hunger 1 food beats it (`hunger_switches_progress_curiosity_to_food`).
4. Off by default and byte-identical when off.

Reported against the revisit-1/128 default as a reference, never a gate
(D151, CLAUDE.md): bush sleeps and meals; steps in the noise block. For the
later judging card, on fresh seeds only with Nano's OK: adapting to a
changed world and not forgetting (docs/changing-world), and the D15 home
test as a hard limit on any default flip (+0.25 wrong, upper 90%, raw).

## Tuning (disclosed; spent seeds 101-110, 3,000 bush steps, reported only)

Weight is the only knob tuned; block 4 and windows 40/10 are first guesses.
Pick rule: the smallest weight tried that does not cost meals more than it
saves noise visits. Means over 10 seeds, reference/progress:

| weight | sleeps | meals | steps in noise block | in its twin block |
|---|---|---|---|---|
| 5 | 11.3 / 12.0 | 192.3 / 190.1 | 595 / 529 (-11%) | 254 / 230 (-9%) |
| 15 | 11.3 / 16.6 | 192.3 / 182.6 | 595 / 505 | 254 / 225 |
| 40 | 11.3 / 19.1 | 192.3 / 177.6 | 595 / 491 | 254 / 239 |

(Rerun after Codex's review of the first push: the control is now each
block's own sighting counts, so sightings elsewhere cannot fake progress;
regression test `sightings_elsewhere_do_not_make_a_stationary_block_look_like_learning`.)

The noise block is the reference's most visited block (not the start's), its
twin the second most. **Weight 5 is kept.** More weight costs more sleeps and meals
and avoids noise only a little better.

## Reading, honestly

On spent seeds the drive avoids the noise block only modestly (-11% of steps,
-9% in the twin too: the drive is not yet noise-specific here) and
costs about 0.7 sleeps and 2.2 meals per 3,000 steps against the revisit
reference. Mark 1 holds at the unit level (the planner's choice); in a real
run the noise block is also visited for staleness and on the way elsewhere.
This is a reference for a fix, not a verdict (D151): the likely levers are
block size, windows, and Q37 (an exploration bonus for never-seen blocks).

## Seeds

Nothing fresh is spent here. #1189 (PR #92) holds 4301-4500 (its Q36). A
#444 judging run, if Nano OKs one, would take **4501+**; none is reserved
until he does.
