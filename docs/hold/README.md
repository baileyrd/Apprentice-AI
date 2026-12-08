# Hold: keeping a fact across steps (card #633)

Status: approach approved by Nano (2026-11-05). Re-judge with look merging
pinned in § Re-judge with look merging (card #1184). Marks below were pinned
before any run (D13); design rows are D36–D39. The learning rule changed after
tuning showed the approved one fails (see § Changes before judging); Nano
approved the change before judging (D40).

## The problem

The facing track (docs/facing) ended at one wall: when the world needs a fact
the current percept doesn't carry (heading in matching, place in walking),
every online local learner stops at 0.75–0.87 one-ahead, while a GRU trained
offline by BPTT reaches 1.00. What the local learners lack is a state they keep
and rewrite with each move.

## The learner: clones (local, online)

A small learned map of hidden states, in the spirit of clone-structured
cognitive graphs (a hidden Markov model learned online).

- **Looks.** A fixed set of look prototypes learned by competitive learning:
  the nearest prototype moves toward the percept. Local. (As built: recruited
  by a distance threshold, uncapped; see § Changes before judging.)
- **Clones.** Each look gets the same fixed number of hidden states (clones),
  generous and disclosed, never set to the world's true count (D7, D36).
- **Belief.** A distribution over clones, carried from step to step by the
  fired motor's transition weights `T[m]`, then sharpened by how well each
  clone's look matches what it sees. Normalising across units is lateral
  inhibition.
- **Learning.** `T[m][i][j]` grows by belief in `i` before the step × belief
  in `j` after it (Hebbian), each row normalised by its own sum. No error is
  sent back through units or time; one online pass, no replay.
- **Prediction.** Next percept = (belief moved by `T[m]`) × look prototypes.

Why it might work where e-prop didn't: the fact is held explicitly as which
clone is believed, and moves rewrite it through learned transitions. Two
clones of one dark look can stand for "dark, centre behind me" and "dark,
centre to my left". Ruled local by the expert (QA.md § Learners); not a
non-local learner, so Q11 is untouched.

## Changes before judging, disclosed

Everything in this section ran on tuning seeds 201–210 only.

**The approved rule fails.** A spike (Python, discrete views, not committed)
of the rule above, forward credit only, gave matching 0.77 median one-ahead
(0.76–0.84 over prior and clone settings). Cause: forward credit can't split
clones. Once one clone has taken both north and south, every later step
reinforces the mix, and nothing that comes after can undo it.

**Fixed-lag smoothing works but isn't local.** Passing credit back through the
transition weights over the last L steps gave matching 0.99 (L = 4–10) and
walking 0.91–0.92 (L = 10, 100,000 steps). That is credit flowing through
other units over later steps, so it is not used (QA.md § Learners; using it
would be Q11, Nano's call).

**View-change credit (proposed instead, ruled local):**

- A step that keeps the view is learned at once, as before.
- A step that changes the view leaves a tag on each synapse `i → j` into the
  new view's clones: belief in `i` before × `T[m][i][j]`.
- When the view next changes, each clone `j` scores its own forecast of that
  change from its own outgoing weights (`Σ_k T[m'][j][k]` over the clones `k`
  of the view it then sees). The tag becomes a count change in proportion,
  normalised.
- This assumes a clone persists while the view doesn't change. It is a
  synapse-local tag times a unit-local signal, the same three-factor shape as
  e-prop. No signal passes through other units.
- Spike: matching 1.00 on 10/10 seeds; walking 0.97–0.99 at 400,000 steps.

**Also needed and disclosed (D39):**

- **Persistence prior.** Counts start at `persist` on every clone's own
  transition, for every motor (no motor is labelled still), plus random counts
  up to `jitter` to break symmetry. Without the prior, matching stays at 0.81.
- **Views.** A view is (look prototype, active ring unit). Looks are
  recruited when no prototype is within squared distance `recruit`; otherwise
  the nearest moves to the running mean of what it has matched. The ring is
  noise-free one-hot, so its active unit is read exactly. There is no cap on
  looks.

**Tuning (Rust, `hold`, seeds 201–210; 400,000 walking steps).** Seeds
passing, then median one-ahead:

| Setting changed | Matching | Walking |
|---|---|---|
| none (clones 16, recruit 4, persist 1, jitter 0.001) | 10/10, 1.00 | 10/10, 0.99 |
| clones 8 | 10/10, 1.00 | 10/10, 0.99 |
| clones 32 | 10/10, 1.00 | 9/10, 0.97 |
| recruit 3 | 8/10, 1.00 | 0/10, 0.82 |
| recruit 5 | 10/10, 1.00 | 10/10, 0.99 |
| recruit 6 | 10/10, 1.00 | 10/10, 0.99 |
| persist 0.3 | 10/10, 1.00 | 8/10, 0.98 |
| persist 3 | 10/10, 1.00 | 10/10, 0.98 |
| jitter 0.0001 | 10/10, 1.00 | 10/10, 0.99 |
| jitter 0.01 | 10/10, 1.00 | 0/10, 0.94 |

Turning (8,000 steps) passes 10/10 at the starting settings.

**Picked: clones 16, recruit 5, persist 1, jitter 0.001.** Recruit 5 is the
middle of the passing range 4–6. Below that range, noisy glances recruit
spurious looks (recruit 3 collapses walking). Fragile spots, stated before
judging:

- Jitter must stay small. At 0.01, early random counts outweigh learning and
  walking fails.
- A weak prior (0.3) loses 2 of 10 walking seeds.

Walking: clones' centre-direction probe 0.98 (GRU 0.90 in docs/facing).

## Worlds

From `src/facing.rs`, unchanged:

1. **Matching without the ring**, 20,000 steps: heading must be held.
2. **Walking + ring**, 400,000 steps: place must be held.
3. **Turning**, 8,000 steps: sanity row.

## Marks (pinned)

Per world, on judging seeds 701–900 (200 seeds), one run:

1. **Absolute.** A seed passes if one-ahead ≥ 95%, two-ahead ≥ 90% and after
   stares ≥ 5 ≥ 90% (scoring as docs/facing). Share of passing seeds
   `Interval::share(..).at_least(0.95)`: met only if the whole 90% interval is
   at or above 0.95 (about 196/200 or better).
2. **Paired.** Wrong one-ahead predictions over the last 100 scored steps,
   clones vs the best earlier local learner on the same seed (gated context
   for matching, gated e-prop for walking). `Interval::change(..).at_most(-0.5)`:
   met if the whole interval is at or below −50%. Raw difference reported
   beside the %.
3. **Leak check.** No-memory control on matching: median one-ahead ≤ 80%,
   else stop and find the leak.

Reading: #633 is met if marks 1 and 2 are met in both worlds 1 and 2. Any
miss or unclear is reported as such; if clones miss, Q11 goes to Nano (D35).

Reported, not judged: turning row, GRU+BPTT ceiling, heading and
centre-direction probes read off the belief (frozen in the second half).

## Seeds (D37)

Tune on 201–210 (done, above); smoke on 101–102; judge once on 701–900:
`cargo run --release --bin hold -- --stage matching|walking|turning --judge
--from 701 --seeds 200`, plus `facing --stage walking --gru --from 701
--seeds 200` for the ceiling. Afterwards 701–900 are spent; next
fresh 901–1000, then 1401+.

## Layout (D38)

`src/clones.rs`, plugged into `src/facing.rs` like `EpropLearner`; bin
`cargo run --release --bin hold -- --from F --seeds N`. Existing facing
outputs stay byte-identical (D30). Off everywhere else; using it in the grid
apprentice would be a D1 change.

## Results (judged once, seeds 701–900, commit c479d3b)

Medians over 200 seeds; accuracy over the last 100 scored steps; probes frozen
for the second half.

| World | Learner | One-ahead | Two-ahead | After stares ≥ 5 | Heading probe | Centre-direction probe | Seeds passing |
|---|---|---|---|---|---|---|---|
| Matching, no ring | clones | 1.00 | 1.00 | 1.00 | 1.00 | — | 200/200 |
| | gated context | 0.76 | 0.75 | 0.75 | 0.56 | — | 0/200 |
| | no memory | 0.74 | 0.74 | 0.75 | 0.69 | — | 0/200 |
| Walking + ring | clones | 0.99 | 0.98 | 0.98 | 1.00 | 0.97 | 194/200 |
| | gated e-prop | 0.86 | 0.84 | 0.86 | 0.90 | 0.50 | 0/200 |
| | GRU+BPTT (ceiling) | 1.00 | 1.00 | 1.00 | — | 0.89 | 200/200 |
| Turning (sanity) | clones | 1.00 | 1.00 | 1.00 | 1.00 | — | 200/200 |
| | gated context | 1.00 | 1.00 | 1.00 | 0.59 | — | 200/200 |

**Marks:**

| World | 1. Seeds passing (bottom ≥ 0.95) | 2. Fewer wrong (top ≤ −50%) | 3. Leak |
|---|---|---|---|
| Matching | **met**: 200/200, [0.987, 1.000] | **met**: −96% [−96%, −96%]; raw 24.61 → 0.00 wrong per 100 (−24.61) | no leak (0.74) |
| Walking | **unclear**: 194/200, [0.943, 0.984] | **met**: −87% [−88%, −86%]; raw 14.63 → 1.43 wrong per 100 (−13.21) | — |

**Reading: #633 is not met as pinned.** Matching is met. Walking meets mark 2
but is unclear on mark 1. This is not a miss, so Q11 does not come up.

- **The six walking seeds that failed.** Five sit at 0.94 one-ahead, one
  wrong prediction short of 0.95 in a 100-step window: 713, 732, 735, 745
  and 884. Their two-ahead is 0.92–0.94 and after-stare 0.93–0.98. Seed 809
  is a real failure: one-ahead 0.82, centre-direction probe 0.60. Cause:
  see § Seed 809 diagnosis (a twin look prototype in 809 and 732; window
  noise in the other four).
- **What the clones hold.** Heading is read off the belief at 1.00 in
  matching, where every earlier local learner read it at about 0.5 on the
  look-alike boxes. Where the centre lies is read at 0.97 in walking (GRU
  0.89, gated e-prop 0.50). The compass place probe reads 0.96 against the
  GRU's 0.38, so the clones keep place on the compass as well as relative to
  heading.
- **Turning** is a sanity row and isn't judged. Both learners make no
  mistakes, so the paired mark has nothing to measure.

Seeds 701–900 are now spent; next fresh 901–1000, then 1401+.

## Seed 809 diagnosis (card #1163, spent seeds, no verdict)

Diagnosis only. Seeds 701–900 are spent, so nothing here re-judges the
marks above, and the pinned marks don't change. Every number comes from
replaying PR #48's walking settings (clones 16, recruit 5, persist 1,
jitter 0.001, 400,000 steps) on main at 6026ee9. The replay reproduces
`hold` exactly: 809 at 0.82, and 713, 732, 735, 745 and 884 at 0.94. The
instrumented replay was scratch code and isn't committed; it read the
learner's looks, views and belief at every step.

**Where the errors are.** In the eight seeds broken down (the six that
failed, and 701 and 702 that passed), the wrong one-ahead predictions over
the last 100,000 steps are all of one kind: a turn made
while standing in a side box, mistaking the centre for the dark beyond the
plus, or the other way round. That is the fact the clones must hold (which
side box it stands in). Turns in the centre and steps forward make no
mistakes. Within a visit to a side box, the first two turns are never
wrong; mistakes start after that and reach about 5% per turn after six or
more turns (seeds 701, 713). The place fact blurs a little with each turn
of a long visit.

**Two causes, not one.**

| Seeds | Cause | Evidence |
|---|---|---|
| 809 (0.82), 732 (0.94) | **A twin look.** One true look got two prototypes, so its glances are split between two views by noise, and the view flickers while nothing changes. | The only 2 of 200 seeds with 6 looks (the world has 5). View changes on still steps over the last 100,000 steps: 809 21,972, 732 5,042; every other seed 0–4. Wrong rate over the last 100,000 steps: 809 12.3%, 732 6.0%, the 198 others at most 3.5%. |
| 713, 735, 745, 884 (0.94) | **Window noise.** Nothing is broken: a 100-step window of a seed that is wrong about 2% of the time sometimes holds 6 mistakes. | Wrong rate over the last 100,000 steps 2.2%, 2.2%, 2.5%, 2.2%, inside the 198 clean seeds' spread (median 1.6%, top tenth from 2.3%, highest 3.5%). Taking each clean seed's own rate, 2.4 seeds are expected to show 6 or more wrong in the last 100 scored steps; 4 did. Run on to 800,000 steps, the four score 0.97, 1.00, 0.98 and 0.97 one-ahead. |

**How 809 broke.** It learned the world well: 1.5% wrong over steps
200,000–240,000. At step 234,742 one dark glance came out 5.16 (squared
distance) from the dark prototype, past `recruit` (5) from every prototype,
so it recruited a sixth look. A glance that noisy has a chance of about
1.5 in a billion under the world's Gaussian noise; a check of 400 million
glances from the same random-number generator matched the theoretical tail
(5.4 × 10⁻⁵ above 3, 5.1 × 10⁻⁷ above 4), so it is bad luck, not a
generator flaw. The new prototype then won the occasional dark glance and,
as a running mean, moved onto the dark look (0.13 away by the end). From
step 257,203 its views (one per ring unit) existed, and the wrong rate went
to 7.8% over 240,000–280,000 and about 12% after that.

**How 732 broke.** Early on, at step 24, a noisy centre glance was 5.02 from
the centre prototype made the step before from one glance. The centre got
two prototypes, both ending 0.06 from the true look. Its wrong rate falls
from 17.9% but levels off at 6.0%.

**Why a twin breaks the clones.** View-change credit assumes a clone
persists while the view doesn't change. With twins, a glance in the same
place matches either prototype by noise, so standing still looks like a
view change; the belief is moved by transitions the clones never learned
reliably, and which side box it stands in is lost. The twin prototypes never
merge: each is the running mean of the glances it wins, so both settle on
the same true look and split it for good. About one twin is to be expected per 200 seeds (a fresh prototype is a single noisy glance, and
two glances of one look are more than 5 apart about 5 times in 10,000),
which fits 2 of 200.

**Clone usage.** No view ran out of clones: the 16 per view are far more
than the at most 3 side boxes that share one dark view. Extra views from
single odd glances (13–15 views in 85 seeds, against the world's 12) do no
harm: median wrong rate 1.6% with 12 views, 1.5–1.6% with 13–14, 1.1%
with 15.

**Still learning at 400,000 steps.** Wrong rates still fall in every clean
seed: in 713, 13.1% over the first 40,000 steps, 2.1% over the last 40,000,
and 1.7% over steps 700,000–800,000.

**Proposed fix, for #1184 (not built here): look merging.** After the matched
look prototype moves, if it is within squared distance `merge` of another
look prototype, the younger look is retired. Its count folds into the older
one (count-weighted mean), later glances can only match the older one, and
each of its views is aliased to the older look's view with the same ring
unit (or relabelled to the older look if that view doesn't exist yet). The
aliased-away clones stay as unused columns; no transition counts are moved.
The expert ruled it local (QA.md § Learners, 2026-12-07): it compares two
look units' own prototypes, the comparison nearest-prototype competition
already makes, and touches no transition row.

- Off by default (`merge` None), so PR #48's settings and staging's memory
  region stay byte-identical (D30, D38). On anywhere else is a D1 change.
- Tuning, spent seeds only, no verdict: `merge` in {0.5, 1, 2} (true looks
  are at least 8 apart; twins settle under 0.2). Check that 732 and 809
  recover, and that 201–210 and the other 198 seeds of 701–900 stay
  byte-identical (merge never fires there).
- Whether adding it to the learner Nano approved (D40) needs his OK is
  #1184's first step.
- It does not touch the leftover centre-vs-dark mistakes on long side-box
  visits that every seed makes. Those still fall with training; at the
  current rates about 2–3 seeds in 200 will miss the 100-step window by
  chance even with no twins, so a re-judge with the same marks and 400,000
  steps would sit close to the line (mark 1 needs about 196 of 200). That
  is a question for #1184's marks (steps, window), not something this card
  changes.

## Re-judge with look merging (card #1184; D130, D131)

**Code not merged (Nano, 2026-12-08).** This section records results only.
The look-merging learner code (`clones::Settings::merge`, `hold --merge` and
`--csv`, the GRU batching in `facing`) stays unmerged on PR #84, branch
`claude/project-thread-jwz179` at 8a57957; the runs below were made from that
branch (heads f31d79f and 3383195). Nano held it because the attribution
rerun can't isolate how much of the gain came from look merging (no
merging-off run at 400,000 steps). Nothing on main has `merge`.

Status: marks pinned here before any run on the judging block (D13). Nano
OK'd adding look merging to the learner he approved and spending 3301–3500
once (D131, decision card 2026-12-07). One candidate, judged once.

**The candidate.** The D40 clone learner (clones 16, recruit 5, persist 1,
jitter 0.001) with look merging at `merge` 0.5. Look merging, in
`src/clones.rs` (`Settings::merge`, off as `None` everywhere else):

- After the matched look prototype moves, if another live look lies within
  squared distance `merge`, the younger of the two is retired into the older:
  the older's prototype becomes the count-weighted mean of the two, and the
  counts add.
- A retired look is never matched again. Each of its views is relabelled to
  the older look with the same ring unit if the older look has no such view
  yet; otherwise it stays on the retired look, where no percept reaches it,
  and its clones go unused.
- No transition count is moved or rewritten. Ruled local (QA.md § Learners,
  #1163 entry): it compares two look units' own prototypes, as
  nearest-prototype competition already does.

It targets the one real failure cause #1163 found, a twin look (§ Seed 809
diagnosis). It does not touch the centre-vs-dark mistakes on long side-box
visits that every seed makes; those still fall with training, which is why
walking now runs longer (below).

**Tuning (spent seeds 201–210 and 701–900, no verdict; D130).** `merge` in
{0.5, 1, 2}, walking 400,000 steps as PR #48. Pick rule (D130): the smallest
value where 732 and 809 both fall to a wrong one-ahead rate of 3.5% or less
over the last 100,000 steps (the highest clean seed in § Seed 809 diagnosis),
and every other seed of 201–210 and 701–900 is unchanged. Wrong rate is
one-ahead over the last 25,000 scored steps (a scored step every 4 steps on
average, mean stare 3), which reproduces #1163's numbers with merging off.
"Unchanged" means the whole life scores the same in every field (one-, two-,
after-stare and all probes, over all scored steps) with merging on and off.
732 and 809 were picked out by the diagnosis, so their recovery is a tuning
check, not evidence.

Wrong one-ahead over the last 100,000 steps, then the 100-step-window
scores `hold` judges (one-, two-ahead, after stares ≥ 5):

| `merge` | 732 wrong | 809 wrong | 732 window | 809 window | Other 208 seeds |
|---|---|---|---|---|---|
| off (PR #48) | 6.0% | 12.3% | 0.94 / 0.92 / 0.93 | 0.82 / 0.80 / 0.89 | — |
| 0.5 | 2.3% | 1.1% | 0.97 / 0.96 / 0.98 | 0.99 / 0.99 / 0.99 | unchanged |
| 1 | 2.3% | 1.1% | — | — | unchanged |
| 2 | 1.2% | 1.1% | — | — | unchanged |

Every value passes; merging fires only on 732 and 809.

Matching (20,000 steps) and turning (8,000) on 201–210 stay 10/10 at every
value. With `merge` off, `hold` (matching and turning, `--judge`), `walls`
and `staged_grid` print the same bytes as main at 77cc882.

**Picked: `merge` 0.5**, the smallest passing value (D130). True looks are
at least 8 apart, so 0.5 sits far below any real pair.

**Marks (pinned, D130; D36's, unchanged).** Per world, on 3301–3500 (200
seeds), one run:

1. **Absolute.** A seed passes if one-ahead ≥ 95%, two-ahead ≥ 90% and after
   stares ≥ 5 ≥ 90%, scored as docs/facing (last 100 scored steps; the
   long-stare mark over the second half). `Interval::share(..).at_least(0.95)`:
   met only if the whole 90% interval is at or above 0.95.
2. **Paired.** Wrong one-ahead over the last 100 scored steps, candidate vs
   gated context (matching) and gated e-prop (walking) on the same seed.
   `Interval::change(..).at_most(-0.5)`: met if the whole interval is at or
   below −50%. Raw difference beside the %.
3. **Leak check.** No-memory control on matching: median one-ahead ≤ 80%,
   else stop and find the leak.

Lengths: **walking 800,000 steps** (was 400,000; fixed, not tuned), matching
20,000, turning 8,000 (sanity row, not judged). Walking baselines and the
GRU+BPTT ceiling run 800,000 steps too. Why 800,000: at 400,000 a learner
with no twins sits on mark 1's line (about 2.4 of 200 clean seeds miss the
100-step window by chance), it is still learning there, and the four
window-noise seeds score 0.97–1.00 at 800,000 (§ Seed 809 diagnosis).

Reading: #633 is met if marks 1 and 2 are met in both matching and walking.
Any miss or unclear is reported as such; a miss with this local learner sends
Q11 to Nano (D35). A pass does not turn merging on anywhere else (D1).

Reported, not judged: GRU+BPTT ceiling (walking), probes, turning row.
Walking marks at step 400,000 are not reported: the harness scores only at
the end of a life.

**Run.** `.github/judge/run.sh`, started once by the `judge` label on the PR
(long runs go on GitHub):

```
hold --stage matching --judge --from 3301 --seeds 200 --merge 0.5
hold --stage walking  --judge --from 3301 --seeds 200 --merge 0.5 --steps 800000
hold --stage turning  --judge --from 3301 --seeds 200 --merge 0.5
facing --stage walking --gru --from 3301 --seeds 200 --steps 800000
```

First attempt (run 47818896262, head b17998b): the runner ran out of memory
about 4 minutes in, when 200 GRU lives of 800,000 steps started at once (BPTT
holds about 300 MB per life), and was shut down before anything was uploaded.
No result from it was seen. `facing` now runs GRU lives 8 at a time (same
output bytes), and the run is started again on the same commit's settings.

Smoke: the same on 101–102 with short lives. Afterwards 3301–3500 are spent;
#1164 keeps 3501–3700 (D108).

### Re-judge results (judged once, seeds 3301–3500, run 47820201201, head f31d79f)

Medians over 200 seeds; accuracy over the last 100 scored steps; walking
800,000 steps, matching 20,000, turning 8,000; candidate `merge` 0.5.

| World | Learner | One-ahead | Two-ahead | After stares ≥ 5 | Heading probe | Centre-direction probe | Seeds passing |
|---|---|---|---|---|---|---|---|
| Matching | clones + merging | 1.00 | 1.00 | 1.00 | 1.00 | — | 200/200 |
| | gated context | 0.76 | 0.76 | 0.75 | 0.54 | — | 0/200 |
| | no memory | 0.75 | 0.75 | 0.75 | 0.68 | — | 0/200 |
| Walking + ring | clones + merging | 0.99 | 0.99 | 0.99 | 1.00 | 0.99 | 200/200 |
| | gated e-prop | 0.86 | 0.85 | 0.86 | 0.89 | 0.50 | 0/200 |
| | GRU+BPTT (ceiling) | 1.00 | 1.00 | 1.00 | — | 0.76 | 195/200 |
| Turning (sanity) | clones + merging | 1.00 | 1.00 | 1.00 | 1.00 | — | 200/200 |
| | gated context | 1.00 | 1.00 | 1.00 | 0.58 | — | 200/200 |

**Marks:**

| World | 1. Seeds passing (bottom ≥ 0.95) | 2. Fewer wrong (top ≤ −50%) | 3. Leak |
|---|---|---|---|
| Matching | **met**: 200/200, [0.987, 1.000] | **met**: −96% [−96%, −96%]; raw 24.52 → 0.00 wrong per 100 (−24.52) | no leak (0.75) |
| Walking | **met**: 200/200, [0.987, 1.000] | **met**: −89% [−90%, −88%]; raw 14.48 → 0.95 wrong per 100 (−13.53) | — |

**Reading: #633 is met.** Marks 1 and 2 are met in both worlds, with a local
learner, so Q11 does not come up. The candidate is the D40 clone learner with
look merging at 0.5 (D131); merging stays off by default everywhere else, and
using the clone learner in the grid apprentice is still a D1 change.

- Every walking seed passes, where 194/200 did at 400,000 steps without
  merging. Which of the two changes (merging, or the longer life) carried it
  is not separated by this run: one candidate per run (D13).
- The GRU ceiling misses 5 seeds (3305, 3326, 3333, 3347, 3351) and reads
  centre direction at 0.76; the clones read it at 0.99.
- Turning is a sanity row: both learners make no mistakes, so the paired mark
  has nothing to measure.

Seeds 3301–3500 are now spent; #1164 keeps 3501–3700 (D108).

### Attribution: look merging vs the longer life (report only, D152)

Designed after the verdict, because the judged run changed two things at
once (merging on, walking 400,000 → 800,000 steps). No verdict, no marks, no
intervals, no fresh seeds: it reruns the spent, judged walking lives on
3301–3500 and the § Re-judge results above stand as judged (run 47820201201).

Arms (clone learner, D40 settings, walking with the ring; `hold --csv` writes
per-seed scores): **B** merging 0.5 at 400,000; **C** merging off at 800,000;
**D** merging 0.5 at 800,000, which must reproduce the judged walking row
exactly, or nothing else is reported (checked by hand; the script checks only that arms exit cleanly). Merging off at 400,000 is not run.

Reported per arm: seeds passing D36's per-seed marks (missed seeds listed),
wrong one-ahead per last 100 scored steps (mean and median), and medians of
one-, two-ahead and after stares ≥ 5. Seeds whose scores differ between C
and D are listed, with pass/fail for each in both. That is a proxy for where
merging acted: no merge event is logged, so a merge that changed no score
would not show.

**Results (run 47921968426, head 3383195; report only).** The reproduction
gate holds, checked by hand after the run: D's printed `clones` walking row
matches the judged one in run 47820201201 byte for byte (200/200, same
medians). The judged artifact has no per-seed scores, so per-seed identity
with the judged lives is not checked. `.github/judge/run.sh` itself checks
only that each arm exits cleanly; it does not compare D with the judged run.

Archives (GitHub Actions artifacts, both expire 2027-03-07 UTC; no durable
copy exists elsewhere):

- Judged run: [run 47820201201, artifact `judge`](https://github.com/baileyrd/Apprentice-AI/actions/runs/47820201201/artifacts/16086798749),
  SHA-256 `ce5a6c6d057785ad285689c6d46c156183a9ce37f4deb6e5944777e37c233f7b`.
- This report-only run: [run 47921968426, artifact `judge`](https://github.com/baileyrd/Apprentice-AI/actions/runs/47921968426/artifacts/16115736771),
  SHA-256 `5eb56658ca4353ef2ea9aac948c72e7240e92a916f12906091943ae15389fccc`.

| Arm | Merging | Steps | Seeds passing | Wrong per last 100, mean (median) | One / two / after stares (medians) |
|---|---|---|---|---|---|
| B | 0.5 | 400,000 | 198/200 (missed 3306, 3324) | 1.55 (1) | 0.99 / 0.98 / 0.98 |
| C | off | 800,000 | 200/200 | 0.95 (1) | 0.99 / 0.99 / 0.99 |
| D | 0.5 | 800,000 | 200/200 | 0.95 (1) | 0.99 / 0.99 / 0.99 |

- **Scores differ between C and D on 2 of 200 seeds** (3474, 3477). That
  is not a direct count of merges, which the run doesn't log; it only shows
  where merging changed a score. Both seeds pass in C and in D with the same
  wrong count (1 and 0). On 3474 the place probe moves 0.93 → 0.95 and after
  stares moves in the fourth decimal; on 3477 two-ahead moves 0.99 → 1.00 and
  after stares in the fourth decimal. No seed in this block fails without
  merging at 800,000, so merging had nothing to rescue here (about 1 seed in
  200 is expected to grow a twin look, § Seed 809 diagnosis).
- **The longer life carried the walking result on these seeds.** With
  merging on, 400,000 steps miss 2 seeds (3306, 3324, both 0.94 one-ahead,
  the window-noise kind) and 800,000 pass them (0.99).
- **What this can't say.** Merging off at 400,000 was not run, so the
  interaction is not identified and the original change (PR #48 → judged) is
  not split into parts. C vs D is merging's effect at 800,000; B vs D is
  length's effect with merging on. Merging's value rests on the spent-seed
  tuning (732 and 809 recover), not on this block.

## Re-judge main's learner at 800,000 steps (card #1184; D154, D155)

Status: pinned here before any run on 4101–4300 (D13). Nano OK'd this run
and the seeds on 2026-12-08 (D154, answering Q34). One candidate, judged once.

**The candidate.** Main's D40 clone learner, unchanged (clones 16, recruit 5,
persist 1, jitter 0.001), with no look merging (main has no merge option;
PR #84 closed unmerged).

**Disclosed before the run.** On spent 3301–3500, D152's arm C (this same
learner, merging off, 800,000 steps) passed 200/200 (§ Attribution). That was
a report on spent seeds, not a verdict, and it is why this run was chosen.

**Marks (D36's, as in D130, unchanged).** Per world, on 4101–4300 (200
seeds), one run:

1. **Absolute.** A seed passes if one-ahead ≥ 95%, two-ahead ≥ 90% and after
   stares ≥ 5 ≥ 90% (last 100 scored steps; the long-stare mark over the
   second half). `Interval::share(..).at_least(0.95)`.
2. **Paired.** Wrong one-ahead over the last 100 scored steps vs gated
   context (matching) and gated e-prop (walking), same seeds.
   `Interval::change(..).at_most(-0.5)`; raw difference beside the %.
3. **Leak check.** No-memory control on matching: median one-ahead ≤ 80%.

Lengths: walking with the ring 800,000 steps, matching 20,000, turning 8,000
(sanity row, not judged). Baselines and the GRU+BPTT ceiling run on the same
seeds and lengths; the ceiling is reported, not judged.

**Harness changes for the run (D155), code only, no learner change.** `hold`'s
walking e-prop baseline lives as long as `--steps` (on main it was fixed at
400,000), and `facing --gru` runs lives 8 at a time to avoid the out-of-memory
failure of run 47818896262 (same output bytes). At default lengths every
output is byte-identical to main.

**Reading.** Met (marks 1 and 2 in both matching and walking): #633 moves to
Done; the learner gate for #1164 and #1165 lifts, each still needing Nano's OK
for its reserved block. Missed with this local learner: Q11 goes to Nano
(D35), #633 stays open. Unclear: ask the expert whether to widen or stop.

**Run.** `.github/judge/run.sh` on the run PR, started once by the `judge`
label: `hold --stage matching|turning --judge --from 4101 --seeds 200`,
`hold --stage walking --judge --from 4101 --seeds 200 --steps 800000`,
`facing --stage walking --gru --from 4101 --seeds 200 --steps 800000`.
Smoke on 101–102. Afterwards 4101–4300 are spent; next fresh 4301+.

### Results (judged once, seeds 4101–4300, run 47966092701, head d40e049)

Read by the marks pinned above, unchanged. Judge run
[47966092701](https://github.com/baileyrd/Apprentice-AI/actions/runs/47966092701)
on PR #89, artifact `judge` (id 16143729344, zip SHA-256
`b14dc69d5103c1e4debe4e1b433b5136f3fe664c7d8e7f0743592f8c1c864e53`, expires
2027-03-08 UTC). Learner: main's D40 clones (16, recruit 5, persist 1,
jitter 0.001), no merging.

| World | 1 seeds passing | 2 fewer wrong (paired) | raw wrong /100 | 3 leak | Verdict |
|---|---|---|---|---|---|
| matching (20,000) | 200/200, +1.000 [+0.987, +1.000] met | −96.1% [−96.1%, −96.0%] met | gated 24.61 → clones 0.00 (−24.61) | no-memory 0.75 ≤ 0.80, no leak | **met** |
| walking + ring (800,000) | 200/200, +1.000 [+0.987, +1.000] met | −88.4% [−89.2%, −87.7%] met | gated e-prop 13.78 → clones 0.91 (−12.88) | — | **met** |
| turning (8,000, sanity) | 200/200 | gated 0.00 → 0.00 | — | — | not judged |

Walking medians: one-ahead 0.99, two-ahead 0.99, after stares 0.99; gated
e-prop passed 0/200. GRU+BPTT ceiling (walking, 800,000, reported, not
judged): 197/200 (misses 4123, 4256, 4257).

**Reading (as pinned): #633 met** with main's learner, in both matching and
walking. Look merging is not needed for this verdict. 4101–4300 are spent;
next fresh 4301+.
