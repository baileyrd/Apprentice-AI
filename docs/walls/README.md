# Walls: the stage after walking (card #1164)

Status: design and marks pinned before any run (D13). Design rows D105–D112, D126, D159.
Built and tuned on spent seeds only; **judged once on fresh 3501–3700: walls
not learned, walking decayed during C** (D160, § Results).
#633 accepted main's D40 clone learner (D156) and Nano OKed a walls block
(2026-12-08T19:27Z, D159); the candidate is that learner, unchanged, at the
life and marks below. On tuning seeds the provisional learner does **not** meet
the walls marks (§ Changes before judging). Edge rule: the edge is a wall
only when walls go up (Q24, D111), Nano's pick on a decision card in the
project thread, 2026-12-07T08:44Z, as reported by the #1164 thread; not
linkable or verifiable from the repo (D112). Mark 2's denominators: reading B
(Q25, D126), Nano's pick on a decision card in the project thread,
2026-12-07T11:47Z, as reported by the #1164 thread; not linkable from the
repo. Open: Q23 (cost and chooser).

## Why

Nano's order (D10): directions (turning in place) fully, then walking into
those squares, then walls. Bumping costs nothing at first; a cost comes only
once bumps are predicted (D11), so "notice" is separated from "avoid". This
stage is the "notice" half.

## The world (D106)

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
- **Touch.** The percept carries 2 extra raw numbers from birth, in every
  phase of this world, so its width never changes: on the step after a bump a
  per-seed random pattern of ±2 (D109) plus the usual noise (0.3), otherwise
  zeros plus noise. Nothing says which motor is forward. The view does not
  change on a bump. Percept = look (8) + touch (2) + ring (4).

## The life (D107)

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

**Learner (provisional, D105):** the clone learner with view-change credit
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
   *Denominators settled: reading B (Q25, D126; Nano's pick 2026-12-07T11:47Z,
   as reported by the #1164 thread; thresholds unchanged, nothing recast;
   was open under D112).* Reading A, this line read literally: all three over the
   last 100 scored steps of C. Reading B, § Scoring above and `src/walls.rs`:
   one-ahead over the last 100 scored steps; two-ahead over the last 100
   two-ahead predictions (scored steps followed directly by another firing);
   after stares ≥ 5 over every such step in C's second half. Pre-run evidence:
   § Scoring in ea42e2f (this file, pinned before any run) names the
   after-stare denominator; docs/facing (65ba17b) and `facing.rs`
   (`tail_rate(&twos, window)`, `tail_rate(&long, long.len())`) score the
   same way. Whether two-ahead's 100 are counted before or after that filter
   was not settled by the record; Nano picked B (D126): two-ahead over the last
   100 two-ahead predictions, counted after filtering. The tuning numbers below
   use B and stand as reported.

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

## Later, not run here: bumps avoided (D11, Q23)

Once bump prediction (mark 1) is met, D11 adds a cost to bumping, and the
mark becomes: bumps per 1,000 steps fall with the cost on, paired against
cost off. That needs a chooser that picks motors from its forecasts and the
cost; the facing harness has a random driver and no energy. Whether to build
cost and chooser is Q23, asked with this card's result.

## Changes before judging, disclosed

Everything here ran on spent tuning seeds 201–210 only, clone learner at
docs/hold's settings (not retuned, D110). Columns: seeds passing mark 1
(bump one-ahead) and mark 2 (walls world), range of bump one-ahead and of C
one-ahead, mean drops (after B − after C) with 90% interval.

**Touch strength (D109).** At ±1 a bump is squared distance 2 from no touch,
under recruit 5, so bump percepts mostly merge into the plain look and touch
is nearly invisible (false touch 0, bump one-ahead 0.37–0.65 at C 400k).
Touch on 8 numbers separates bumps but 16 noisy look numbers make early
prototypes recruit duplicate looks: B one-ahead fell to 0.79–0.90 on 6/10.
**Picked ±2 on 2 numbers** (squared distance 8): B unchanged, one-ahead
0.94–1.00 as at ±1.

**C's length (D110 grid, touch ±2, world as pinned).**

| C steps | Mark 1 | Mark 2 | Bump one-ahead | C one-ahead | Turning drop | Walking drop |
|---|---|---|---|---|---|---|
| 400,000 | 0/10 | 0/10 | 0.37–0.61 | 0.79–0.87 | 0.000 held | +0.061 [+0.048, +0.074] unclear |
| 800,000 | 0/10 | 0/10 | 0.79–0.86 | 0.88–0.98 | 0.000 held | +0.055 [+0.041, +0.069] unclear |
| 1,200,000 | 7/10 | 3/10 | 0.92–0.99 | 0.89–0.97 | 0.000 held | +0.053 [+0.039, +0.067] unclear |
| 2,000,000 | 10/10 | 7/10 | 0.96–1.00 | 0.92–0.99 | 0.000 held | +0.049 [+0.035, +0.064] unclear |

Timing, for Q25 (settled B, D126): the scoring code (`src/walls.rs`, reading B) was written
before any run; it was committed as 9275a06 after the smoke run on 101–102
and while the first tuning batch ran; its scoring functions (`run`,
`marks`, `guess`) are unchanged since.

**Stop rule met (D110): no C up to 2M passes marks 1 and 2 on 10/10, so C
stays at the pinned 400,000 and the result is: the provisional learner does
not meet the walls marks on tuning seeds.** Not a reason to retune it.

What the misses are (C 1.2M, seeds 201–202, last 20,000 steps):

- Bumps at the walled box from the centre are all predicted right.
- About a quarter of misses are bumps from a side box into the dark,
  predicted as "nothing happens": phase B taught dark → dark 400,000 times
  and the learner's counts never forget, so C has to outweigh B.
- About 70% are turns inside a side box with the look wrong: place is lost
  around edge bumps.
- False touch is 0 throughout: it never predicts a bump that isn't one.
- The frozen walking test is worse after C than after B at every C length
  (e.g. 0.97 → 0.92), although it is run with walls up: learning walls costs
  some walking.

**Edge-rule variant (Q24, not adopted, D111).** Making the dark edge a wall with
touch from birth, so only the look-alike box wall is new at C (touch ±2, C
400k): mark 1 7/10 (0.92–1.00), mark 2 4/10 (C one-ahead 0.87–0.96),
walking drop −0.031 [−0.038, −0.023] held. But bumps then happen in B, which
gets harder (B one-ahead 0.85–0.95), and walls come before the walls stage
(D10). Not adopted: Nano kept the edge rule as pinned, walking first,
then walls (D111, 2026-12-07; reported, see Status).

## Results (seeds 3501–3700, D160)

Judge run 48145421441 (PR #91, head 1ce2f43): main's D40 clone learner,
pinned life, marks as pinned (reading B). Judged once; nothing recast.

| Mark | Result | Raw |
|---|---|---|
| 1 bump one-ahead | 0/200, share +0.000 [+0.000, +0.013]: **missed** | mean 0.530 (0.40–0.67) |
| 2 walls world | 0/200, share +0.000 [+0.000, +0.013]: **missed** | C one-ahead 0.830, two-ahead 0.821, after stares 0.812 |
| 3 turning drop | +0.000 [+0.000, +0.000]: **held** | 1.000 after B and after C |
| 4 walking drop | +0.056 [+0.053, +0.058]: **decayed** | 0.978 after B, 0.922 after C |

Reported, not judged: false touch 0.000; bumps per 1,000 C steps 61.1;
end-of-B one-ahead 0.985, two-ahead 0.979, after stares 0.981.

**Reading (D160):** walls not learned (marks 1 and 2 missed). Mark 4's
"decayed" line holds too, but its "learned" contradicts marks 1 and 2, so it
reads in its own terms: walking decayed during C while walls were not
learned; this goes to #1165 as a forgetting result. Tuning seeds 201–210 had
predicted the miss (0/10, § Changes before judging). Next, per D151: fix the
learner as a follow-on to #633 (D105, D110), local only, tuned on spent seeds,
then re-judge walls as pinned on a new block Nano OKs. Q23 (bump cost) stays
parked: D11 adds a cost only once bumps are predicted.

## Forgetting: the row-sum cap (fix after D160, card #1164 follow-on to #633)

Cause of the miss (D160): counts never fade, so B's 400,000 steps of
"dark stays dark" outweigh C. Fix: `Clones::with_cap(cap)`; a transition row
whose count sum passes `cap` is scaled back to it, so recent steps outweigh
old ones. Local, no new signal (D2, D33). `None` (default) is byte-identical
to main; `Life::PINNED` keeps `cap: None`, so nothing about the pinned life
or marks changed. `walls --cap N` sets it.

Tuned on spent seeds only: 201-204 for the first grid, 201-210 for the pick.
Whole life as pinned (C 400,000). Marks 1 and 2 counted per seed as pinned.

| cap | Mark 1 | Mark 2 | Walking drop |
|---|---|---|---|
| none (D160 candidate) | 0/10 | 0/10 | +0.061 unclear |
| 5,000 (4 seeds) | 0/4 | 0/4 | +0.072 decayed |
| 500 (4 seeds) | 0/4 | 0/4 | not summarised |
| 200 | 10/10 | 6/10 | +0.031 held |
| 130 | 10/10 | 7/10 | +0.029 held |
| **100 (pick)** | **10/10** | **8/10** | **+0.027 [+0.020, +0.034] held** |
| 80 | 10/10 | 7/10 | +0.032 held |
| 60 | 6/10 | 3/10 | +0.055 unclear |

Turning drop 0.000 held throughout. Mark 2's two failures at cap 100 (seeds
204, 206) have one-ahead 0.93/0.92 over a 100-step window, i.e. sampling
noise around the bar, not a systematic miss; no more tuning was done (the
dial is flat from 80 to 200). This is not a verdict: judging needs a fresh
block and Nano's OK (D13, D14).

## Seeds (D108)

Tune on spent 201–210, smoke on spent 101–102. Judge once on fresh
3501–3700 (D108, D159; Nano's OK 2026-12-08), spent once the judge run
starts. `src/bin/walls.rs` prints a reading only for that block.

## Layout (D108)

World in `src/facing.rs` (`Stage::Walls`, touch); curriculum in
`src/walls.rs`; bin `cargo run --release --bin walls -- --from F --seeds N`.
