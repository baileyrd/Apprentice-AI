# Fire lesson (card #443): design note, no code

Status: **held**. The gate does not hold (D173): walls are not learned and walking
decayed (D160); the fix is routed through #633 (D151). Seasons is built and read
(D149). Nothing here is built, tuned or judged; no seeds spent (next fresh 4701+).
Q38 asks Nano whether to waive the gate. Until then, hold.

## Gate
Basics mastered = surprise floor reached on food, walls and hazards. Order:
basics, seasons and moving food (D127), fire. Fire builds only when the gate holds
or Nano waives it.

## World (new variant, off by default, byte-identical when off: D30)
- **Warmth**: a raw scalar sense rising as the apprentice nears a fire. No built-in
  meaning, no "fire" label, no world id (D7, D8, D16). Warning comes before harm.
- **Cold nights**: energy drains faster unless warmth is felt. This is the benefit.
- **Burn**: entering a fire square is a sharp energy hit, never fatal (D3).
- **Dynamics**: fire spreads to adjacent grass and dies out, so a remembered safe
  square stops being safe. First one small contained fire, then spreading ones.
- Mentor teaching (the earned word "hot") waits for M4 (D4).

## Target learning
"Stop at the right distance", not "fire bad". Main learner stays local (D2, D33).

## Marks (PROVISIONAL; paired per seed, `apprentice::judge`, 90%)
These are a sketch, not pinned. Before any tuning or judging, a PR must commit full
definitions (D13): early/late windows, how the learned band is measured, the
adaptation recovery criterion, and a threshold and comparator for each mark, with
complete met/missed/unclear rules, so choices cannot be fitted to results.
1. **Band**: distance kept from fire settles into a learned band (spread of
   closest-approach distance shrinks over a life; burns per 1k fall).
2. **Burns**: burns per 1,000 steps fall over a life (late vs early).
3. **Cold**: cold-night energy beats a no-warmth control (same seeds, warmth
   sense zeroed).
4. **Adaptation**: after a fire moves, steps to recover the band (D12 measure).
Raw diffs beside percentages. Mutual exclusivity (D103) is checked when the rules are written. A pass is not a
default-on OK; any flip is its own PR with Nano's OK (D1).

## Plan once the gate holds
Build world variant on spent seeds, tune on a disclosed spent sub-range, judge
once on a fresh block Nano OKs.
