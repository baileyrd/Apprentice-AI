# Reward-gated fast learner (mushroom-body pattern)

Card #1600, fourth build card of `docs/brain`. Nano approved it with #1597–#1601
(D45) and then ruled "implement 1600 regardless" (D49): it is built whatever
the comparison below finds. Design D62–D64. It needs only #1597's reward
signal (`neuromod`, D46). Nothing here flips a
default (D1, D30). Wiring into `Apprentice`, default off behind the routing
table, came later: docs/routing § Mushroom route (D74 step 4, D86).

## Step 1: what the existing value learning already does

The note comes first and says what is already there.

`Apprentice::feel` keeps a `Valence`: one learned energy change for entering
each kind of square, one for eating at each kind, and one for resting. Each
moves by a delta rule, `slot += rate × (felt − slot)`, on the energy the
apprentice actually felt after the action, with rate 0.2. The planner then
weighs a square by the world model's belief of which kinds it holds.

- **It already learns what is rewarding**, per kind, from felt outcomes, and
  it learns fast (a few meals). The card's "learns what follows what, so it
  builds a map" describes the world model and the clone learner, not
  valence. Valence is a reward learner.
- **It cannot learn that this particular cue or view is rewarding.** Its
  slots are keyed on four kinds of square, so two inputs of one kind share a
  slot, and nothing it learns about one can differ from the other. It has no
  code for "this input" to key on.
- **It cannot tell look-alike inputs apart**, for the same reason, and it
  reaches the planner only through the model's belief of kinds.
- **A table keyed on a clean cue id already does what a sparse code does**
  (the oracle arm below). The mushroom adds nothing when the world hands over
  an exact identity, or when kinds are enough. What it adds is *getting*
  such an identity from a noisy percept: a sparse, mostly non-overlapping
  code that makes look-alikes separable, plus a one-shot, reward-gated
  update that touches only the units that were active.
- **Fact-check note** (docs/brain): fly reward learning mostly *depresses*
  synapses in valence-specific compartments, so the update below depresses
  weights instead of growing them.

## The learner (`src/mushroom.rs`)

- **Code.** Each of N Kenyon units reads `fan_in` random features of the
  percept with random signs. Only the `k` units with the largest response are
  active (winner-take-all), so inputs that look alike stay apart and most
  units are silent.
- **Readouts.** Two nonnegative output neurons per unit, *approach* and
  *avoid*, each starting at 1. Its drive is `(approach − avoid) /
  (approach + avoid)` summed over active units, in [−1, 1]. It approaches
  when the drive beats a threshold.
- **Update.** Gated by `Signals.reward`: with reward 0 nothing changes, bit
  for bit. A positive reward depresses the *avoid* weights of the active
  units; a negative reward depresses their *approach* weights. Each change is
  the shared rule `neuromod::learn` with trace = the weight, so it is
  `w −= rate × gain × |reward| × w`, clamped at 0. Local: it uses only the
  unit's own activity, its own weight and the broadcast reward. No backprop.
  Silent gain is exactly 1.0 (D47).

## The task (a standalone cue choice, D62)

No existing world has a reward and look-alike cues, so the task lives in
`mushroom.rs`, as staging's noise world does, and touches nothing else.
Two prototypes, **R** and **L**, share 6 of 8 features and differ on 2
(`facing::FEATURES`); each presentation is a prototype plus Gaussian noise
of standard deviation `facing::NOISE` (0.3). Both are the same kind.

**One experience**: R is shown, approached and rewarded (+1). Then learning
is frozen and each cue is shown 20 times. **Separation S** = approach rate on
R minus approach rate on L. Chance and "learned nothing" are 0 (untrained,
every arm's drive is 0, which never beats a positive threshold); the ideal
is 1.

Arms, on the same seeds and presentations:
- **A** the current rule: a delta rule on a slot keyed on kind (R and L
  share it), its natural input.
- **B** a dense local delta readout on the raw 8 features: isolates what
  sparsity adds.
- **C** the mushroom.
- **O** a delta rule keyed on the true cue id: a ceiling, not an arm to beat.

Every arm learns the one experience with rate 1 (one shot, so no arm is
handicapped by a slow rate) and approaches when its drive beats its own
threshold, chosen on the tuning seeds.

## Tuning (spent seeds 201–210)

C: N ∈ {500, 2000, 5000}, active share ∈ {1%, 5%}, fan-in ∈ {2, 3, 4}. Pick
the setting with the highest mean S on the tuning seeds, ties to the smaller
N. Every arm's approach threshold ∈ {0.25, 0.5, 0.75, 0.9} is picked the same
way, so the controls get their best case too.

## Marks (pinned before any run)

Judged once on 200 fresh seeds, **1701–1900** (the next fresh block is 1901+),
paired seed by seed, 90% intervals (`apprentice::judge`). Raw differences are
reported next to each interval.

1. **It separates.** Mean S of C: met if the lower end is ≥ 0.60, missed if
   the upper end is < 0.60.
2. **More than the current rule.** C − A, paired: met if the lower end is ≥
   +0.40, missed if the upper end is < +0.40.
3. **More than a dense local readout.** C − B, paired: met if the lower end
   is ≥ +0.15, missed if the upper end is < +0.15. It is reported either way,
   and a miss is stated plainly (D49).
4. **Nothing else changes.** Existing bins print the same bytes on spent
   seeds against PR #57's head.

Unit tests: only active units change; reward 0 leaves every weight bit-
identical; weights stay in [0, 1]; gain is exactly 1.0 when silent; the
same seed gives the same result.

Reported, not marked: S of O; code overlap of R against L and of two
presentations of R; a gate-shut control (reward 0 leaves S at 0).

## Tuning result (disclosed, spent seeds 201–210)

Pinned rule applied. C: 5,000 units, 250 active (5%), fan-in 3, threshold
0.25 (mean S 0.595). Thresholds: A 0.25 (S 0.000), B 0.75 (S 0.260), O 0.25
(S 1.000). The full grid is printed by `mushroom --tune`.

## Results

Judged once on 200 fresh seeds, 1701–1900 (now spent; next fresh block 1901+).

| Mark | Result | Verdict |
|---|---|---|
| 1. C separates (S ≥ 0.60) | S 0.592 [0.560, 0.623] | **unclear** (lower end below 0.60, upper end above) |
| 2. C − A (≥ +0.40) | +0.592 [+0.560, +0.623]; raw S 0.000 → 0.592 | **met** |
| 3. C − B (≥ +0.15) | +0.202 [+0.174, +0.229]; raw S 0.390 → 0.592 | **met** |
| 4. Byte-identity | see below | **met** |

Reported: oracle S 1.000; mushroom approach rate 0.876 on R and 0.285 on L;
code overlap R–L 0.322, R–R 0.522.

What it shows:
- **The current rule cannot do this task at all** (S 0.000): R and L share
  a kind, so one experience moves both alike. Mark 2 is met by construction
  of the task, which step 1 predicted.
- **Sparsity helps over a dense local readout** by +0.20 raw (0.39 to 0.59),
  not by a large margin.
- **It is far from the oracle** (0.59 against 1.00). Noise (0.3) makes the
  code for one cue overlap its own repeat only 0.52, so about 29% of L
  presentations still look like R. The point estimate (0.592) is below the 0.60 bar, but 0.60 lies inside the 90% interval, so the verdict is unclear, not missed.
  Nothing was retuned after judging.

**Byte-identity:** met. Against PR #57's head, `cmp` shows the same output
for `facing --eprop --ring --stage walking` seeds 1–5, `hold --stage walking
--judge` seeds 101–102 and `home` seed 1–3; `tests/golden.rs` passes.
