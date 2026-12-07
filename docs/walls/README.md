# Walls: the stage after walking (card #1164)

Status: design and marks pinned before any run (D13). Design rows D96–D99.
Built and tuned on spent seeds only; **not judged**. The judging run waits
until #633 accepts a learner (#1184 reports met) and Nano OKs the fresh
block (D96, D99).

## Why

Nano's order (D10): directions (turning in place) fully, then walking into
those squares, then walls. Bumping costs nothing at first; a cost comes only
once bumps are predicted (D11), so "notice" is separated from "avoid". This
stage is the "notice" half.

## The world (D97)

`Stage::Walls` in `src/facing.rs`; Turning, Matching and Walking stay
byte-identical (D30).

- **Boxes.** As Walking: five boxes in a plus, north and south look alike,
  the centre has its own look, beyond the plus is dark. Ring on.
- **The wall.** One of the two look-alike boxes (north or south), drawn per
  seed from its own rng stream. It keeps its box look: a wall has no look of
  its own and no label (D7, D8). Telling which look-alike box is walled needs
  heading or place, so bump prediction leans on #633's question.
- **Walls down / up.** Down until the walls phase, then up. While up, forward
  from the centre toward the walled box does not move the body, and forward
  from a side box into the dark does not move it either (the edge is a wall
  too). Standing in the walled box when walls go up, it can step back out but
  never in again. While down, forward into the dark does nothing and there is
  no touch (today's Walking).
- **A bump** is a forward that does not move it while walls are up.
- **Touch.** The percept carries extra raw numbers from birth, in every phase
  of this world, so its width never changes: on the step after a bump a
  per-seed random pattern plus the usual noise (0.3), otherwise zeros plus
  noise. Nothing says which motor is forward. The view does not change on a
  bump. Percept = look (8) + touch + ring (4).

## The life (D98)

One life, one learner carried across, ring on:

| Phase | Steps | Driver | Walls |
|---|---|---|---|
| A turning | 20,000 | never fires forward (docs/retention) | down |
| B walking | 400,000 | walking driver (D36's walking length) | down |
| C walls | 400,000 | walking driver | up |

C's length may change only by tuning on spent seeds, disclosed below before
judging.

**Frozen tests** (docs/retention form): a copy of the learner, no learning,
belief restarted on the first percept, one fixed episode from the same world
copy every time. Each is run after B and after C.

- **Turning test:** 2,000 turning-only steps in the centre; score = share of
  turns whose next look was predicted right (nearest look).
- **Walking test:** 2,000 steps with the walking driver, walls up; scored on
  non-stare steps except bumps, look part only.

**Learner (provisional, D96):** the clone learner with view-change credit
(`src/clones.rs`, D40) at docs/hold's settings (clones 16, recruit 5,
persist 1, jitter 0.001), plugged in through `Predictor` as in `hold`. For a
frozen copy, "memory zeroed" means the belief restarts uniform over the
first percept's view, and percepts are matched to known looks without
recruiting or moving any prototype.

## Scoring

As docs/facing: a scored step is a motor firing that is not a still; the
window is the last 100 scored steps. A predicted percept's look part is right
if its nearest true look is the faced look. Its touch part is right if it is
nearer the true touch (bump pattern after a bump, zero otherwise) than the
other. In phase C, one-ahead and two-ahead need both parts right; after
stares ≥ 5 is scored over the second half of C, as docs/facing scores it over
the second half of a life.

## Marks (pinned)

Per seed pass, then share of passing seeds over 200 judging seeds by
`Interval::share(..).at_least(0.95)` (D36 form: met only if the whole 90%
interval is at or above 0.95).

1. **Bump one-ahead.** Over the last 100 bump steps of C, the predicted next
   percept is right (look and touch) on ≥ 95%.
2. **Walls world.** Over the last 100 scored steps of C, touch scored too:
   one-ahead ≥ 95%, two-ahead ≥ 90%, after stares ≥ 5 ≥ 90%.

Retention, paired per seed, mean drop with a 90% interval (docs/retention
form). Drop = test after B − test after C, raw accuracy.

3. **Turning drop.** Held if the interval's top ≤ 0.05; decayed if its bottom
   > 0.05; unclear otherwise.
4. **Walking drop.** Same rule.

**Reading, fixed now:**

- All four met (3 and 4 held): walls learned without losing walking or
  turning.
- 1 or 2 missed: walls not learned.
- 3 or 4 decayed: learned at the cost of earlier skills (feeds #1165).
- Any unclear: say so; no reading.

**Reported, not judged:** false touch rate (predicted touch on scored
non-bump steps of C's last window), bumps per 1,000 steps of C, the
end-of-B walking marks (one-ahead, two-ahead, after stares, last 100 scored
steps of B).

## Later, not run here: bumps avoided (D11, Q22)

Once bump prediction (mark 1) is met, D11 adds a cost to bumping, and the
mark becomes: bumps per 1,000 steps fall with the cost on, paired against
cost off. That needs a chooser that picks motors from its forecasts and the
cost; the facing harness has a random driver and no energy. Whether to build
cost and chooser is Q22, asked with this card's result.

## Seeds (D99)

Tune on spent 201–210, smoke on spent 101–102. Judge once on fresh
3301–3500, reserved not allocated: spent only after #633 accepts a learner
and Nano OKs the block. 3101–3300 are left for #1184, which judges first.

## Layout (D99)

World in `src/facing.rs` (`Stage::Walls`, touch); curriculum in
`src/walls.rs`; bin `cargo run --release --bin walls -- --from F --seeds N`.
