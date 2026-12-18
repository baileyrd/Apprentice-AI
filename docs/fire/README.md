# Fire lesson (card #443)

Status: **world and warmth learner built, both off by default; read on spent
seeds 101-110 only; nothing judged, no fresh seeds spent** (next fresh 4701+,
none reserved here). The walls-first gate was waived for the build step only
(D204, from Nano's project-thread message "Waive the wall", not independently
authenticated outside the thread); the gate is not closed, walls are still not
marked learned (D160), and judging, fresh seeds, default flips and merging need
his separate OK.

## The world (`sim::Fire`, `life::fire()`, `life::fire_spreading()`)
Byte-identical when off (D30): `Config.fire` is `None` by default, and an off
world prints no fire state (test). Fire is an overlay on the grid, never a cell
kind, so it cannot be seen, only felt.
- **Warmth**: `Observation.warmth: u8`, raw, no built-in meaning, no label, no
  world id (D7, D8, D16). It is `range + 1` on a burning square and one less
  per square out (Chebyshev), 0 beyond `range`. The warning comes before harm.
- **Burn**: stepping onto a burning square costs `burn_cost` (20) on top of the
  move, event `Hurt`, counted in `Sim::burns`. Energy never goes below 0; at 0
  it sleeps and wakes (D3), as at a hazard.
- **Cold nights**: every other `night` (100) steps, a step out of warmth costs
  `cold_cost` (2) more. Warmth (>0) means no extra cost: the benefit.
- **Dynamics**: a fire burns `burn` steps. Stage 1 (`fire()`): one contained
  fire, burn 300, no spread. Stage 2 (`fire_spreading()`): burn 60, each
  burning square lights a random open neighbour with chance 15 per thousand a
  step, never under the agent, so a remembered safe square stops being safe.
  When the last fire dies, another is lit. `Sim::move_fires` relocates them
  (for the adaptation reading).
- Mentor teaching ("hot") waits for M4 (D4). The numbers above are first values,
  set before any run.

## Target learning
"Stop at the right distance", not "fire bad": keep to the warm squares just
outside the fire (distance 1 to `range`), not on it, and not far out in the cold.
Main learner stays local (D2, D33).

## Marks (pinned before any judging, D13)
Arms, on the same seeds (paired): **N** today's apprentice (warmth ignored,
what `bin fire` reads below) and **W** the same apprentice with a learner on the
warmth sense. Lives are 4,000 steps in `life::fire()`; stage 2 repeats them in
`life::fire_spreading()`. Early = steps 1–1,000, late = steps 3,001–4,000.
Ratios are `judge`'s typical change (geo mean of `(x+1)/(base+1)`, 90%
interval); differences are the paired mean with a 90% interval (mean ±
1.645 SE). Raw diffs beside every %.
1. **Burns**: burns per 1k, late, W vs N. Met if the interval's upper bound is
   below −50%; missed if its lower bound is at or above −50%; else unclear.
2. **Fall over a life**: burns per 1k, late vs early, within W. Met if the
   upper bound is below −25%; missed if the lower bound is at or above −25%;
   else unclear.
3. **Band**: the share of late *night* steps spent in warmth without burning
   (distance 1 to `range`), W minus N, in points. Met if the lower bound is
   above +10; missed if the upper bound is at or below +10; else unclear.
4. **Cold**: mean energy over late night steps, W minus N, in energy units.
   Met if the lower bound is above 0; missed if the upper bound is below 0;
   else unclear.
5. **Adaptation**: at step 2,000 `move_fires`. Recovery = steps from the move to
   the end of the first 250-step window with burns at most the rate in
   steps 1,501–2,000 plus 1 per 1k; not recovered counts as 2,000 (the cap).
   W vs N ratio. Met if the upper bound is below −25%; missed if the lower
   bound is at or above −25%; else unclear.
Guards (each its own verdict, never traded against the marks): sleeps over the
life, W vs N, met if the upper bound is below +10%; meals, met if the lower
bound is above −10%; the home test (D15) at most +0.25 wrong, raw; every
existing world byte-identical (golden hashes and the no-fire-state test).
Marks 1–5 read different measures, so no result can land in two verdicts of one
mark (D103). A pass is not a default-on OK; any flip is its own PR with Nano's
OK (D1). Judging needs Nano's OK on a fresh seed block (D12, D14).

## Baseline read (N, spent seeds 101–110, not a verdict)
`cargo run --release --bin fire [-- --world spreading]`, 4,000 steps each.
| world | burns/1k early | late | mean distance to fire | energy night | day |
|---|---|---|---|---|---|
| contained | 5.7 | 7.4 | 5.27 | 32.9 | 33.9 |
| spreading | 8.9 | 10.6 | 5.08 | 32.7 | 34.2 |

Reading: with warmth unread the apprentice burns no less late than early (the
fire is invisible to it), and night energy sits about 1 below day. Not checked:
chance level of the distance, and sleeps and meals (the guards need them on
the first W vs N run). So there is room for marks 1–5 to move.

## Warmth learner W (`heat::Heat`, `Apprentice::warm`, Q44)
Off by default and on no route yet. It keeps the warmth last felt at each
square for 150 steps (the fire may move, so older counts as unfelt) and, per
warmth level (0..7), a delta-rule correction (rate 0.1) to the valence of
entering a square and of resting, learned from the part of each outcome the
plain valence does not already explain. The planner adds the correction for the
first step of each move and for resting. Local, no gradients (D2, D33); warmth
has no label, a level only comes to mean "costly" by having cost. Values are
first values, set before any run; not tuned.

## W vs N read (spent seeds 101-110, `bin fire`, raw means, not a verdict)
Late = steps 3,001-4,000; band = share of late night steps in warmth without
burning; recovery = steps after the move at 2,000 (cap 2,000).
| world | arm | burns early | burns late | band | night energy | recovery |
|---|---|---|---|---|---|---|
| contained | N | 5.5 | 7.3 | 0.187 | 33.4 | 700 |
| contained | W | 4.7 | 4.2 | 0.156 | 33.4 | 575 |
| spreading | N | 8.1 | 11.4 | 0.149 | 31.5 | 425 |
| spreading | W | 7.5 | 9.4 | 0.186 | 32.6 | 375 |

Reading (ten seeds, no intervals, so only a direction): W burns less late in
both worlds and recovers a little faster; the band share and night energy do
not clearly move (band is lower in the contained world). Sleeps, meals and the
home test have not been read. Whether this passes marks 1-5 is for the judged
run, on a fresh block Nano OKs.

## Next
Tune W on spent seeds if wanted (disclose the range), then judge once on a
fresh block Nano OKs; any default flip is its own PR (D1). W is not on a
routing-table route yet (a later PR if kept).
