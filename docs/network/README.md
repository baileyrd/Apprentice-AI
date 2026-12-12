# Network: a mind that learns its own features (world physics)

Until now the apprentice's knowledge has been tables: one belief per square
(the maps), and one belief per square state (the patterns). A table knows
only what it was told about each entry, so nothing it learns about one
square carries to another, and in a new world it knows almost nothing.

This phase starts replacing the tables with a **network with hidden
layers** that finds its own features in what the apprentice sees. It still
learns by **predictive coding**: every connection changes by a local rule
(the error at one end times the activity at the other). Nothing is trained
end to end, and there is no backprop. Backprop appears only as a comparison
baseline, as the pre-registered fallback rule allows.

This slice (after the memory gate, PR #19) is **world physics**: from what it sees now (its 3×3 view) and what
it does (one of six actions), the network predicts what it will see next and
how its energy will change. To do that it must discover, without being
told:

- moving shifts the whole view one square the other way;
- moving into a wall does nothing (a **bump**), so the view stays put;
- eating food leaves the square empty and gives energy; stepping on a
  hazard costs energy.

None of this is about a particular place, so if it is learned it should
work at once in a world the apprentice has never seen. That is the test.

In this slice the network only watches. A body with random actions lives
in the world (it covers every action, including walking into walls and
eating where there is nothing), and the network learns from its life. The
apprentice itself, its maps and its sleep are untouched. Later slices plug
the network into the apprentice, behind the active-memory gate: sleep
consolidation into its weights, curiosity as learning progress, and a
readable concept layer on top.

## Words used here

- **"Surprise"**: prediction error. For one step, the squared difference
  between the predicted view and the view that came, per square, as in
  every phase since phase 1. It is how the idea might show up in code, not
  a claim that the apprentice feels anything.
- **Hidden layer**: units between what it sees and what it predicts. No
  one says what each unit should stand for; whatever they stand for, they
  learned.

## The network

- **In** (42 units, held fixed to the senses): the 3×3 view, one unit per
  square per kind of square (9 × 4), and the action (6).
- **Two hidden layers** of units (sizes tuned on seeds 101–110).
- **Out** (37 units): the next view (9 × 4) and the energy change (in
  units of a meal).
- **Predicting.** Each layer predicts the layer above it from its own
  activity. A forward sweep gives the prediction before the next view
  arrives; that is what "surprise" is measured on.
- **Learning (predictive coding).** When the next view arrives, the
  output is held to it, and the hidden units settle for a few rounds to
  reduce every layer's own prediction error: each unit moves to better
  predict the layer above while staying close to what the layer below
  predicted for it. Then each connection moves by its own layer's error
  times the activity feeding it. All updates are local.

## Compared with

All three learn online from the same life, one step at a time.

1. **Today's map** (phase 1's predictive-coding table, the one every
   memory layer since is built on). In the new world it starts as a blank
   map with the prior it learned in the first world, as the memory does
   when it opens a new map. It predicts the next view by looking up the
   squares it expects to stand among next: one step over for a move,
   unless it believes that square is a wall.
2. **No hidden layer.** The same inputs and outputs connected directly,
   learned by a delta rule. It can learn "after moving east, this square
   tends to look like that", but not "this square looks like its east
   neighbour *if* I moved east and *if* that was not a wall".
3. **Backprop.** The same network, trained by the gradient of the output
   error. Allowed only as a comparison.

## Test

For each seed: a world (as in phase 0, food grows back anywhere) where the
body lives 3,000 steps while each learner learns, then a **new world** from
another seed, never seen, where it lives 1,000 more steps and the learners
keep learning.

Steps where the body ran out of energy and woke at its start square are
left out of every measure (the view jumps somewhere else, which no learner
can foresee from the view alone).

## Rules fixed before any run

Tuning on seeds 101–110 only. Judged once on seeds 1–100 and 111–210, each
comparison paired seed by seed, read from the 90% interval as met, missed
or unclear with `apprentice::judge` (the method of PR #18). **New-world
surprise** is the total "surprise" over the first 200 steps in the new
world (a sum, so it behaves like the counts the judging method was built
for).

1. **It carries its knowledge to a new world.** The network's new-world
   surprise is at least 25% below today's map's (typical change ≤ −25%).
2. **The hidden layers matter.** The network's new-world surprise is at
   least 25% below the no-hidden-layer learner's (≤ −25%).
3. **Local learning keeps up with backprop.** The network's new-world
   surprise is at most 10% above backprop's (≤ +10%).
4. **It grows a unit that knows a bump.** In at least 80% of seeds, some
   single hidden unit separates the moves that bump from the moves that go
   through (area under the curve at least 0.9 over the moves of the first
   1,000 new-world steps, unit read before learning from that step). A
   bump depends on both the action and the square in that direction, so
   such a unit has to combine the two; nothing builds it in.

**No regressions.** This slice adds a module and a test program and
changes no existing code path, so every earlier test gives the numbers it
gave on main; checked by the full test suite.

Reported but not judged: surprise in the first world's last 200 steps,
for all four learners (there the map knows every square, so it should
win), and the error of the energy prediction.

My guess before running: rules 1 and 2 met by a wide margin (around −50%),
rule 3 met, and rule 4 the most likely miss, since a random body bumps on
only about one move in five and the unit that handles it may be spread over
several.

## Tuning (seeds 101–110)

- **Plain predictive coding learned no more than no hidden layer.** With
  every layer's error weighted the same, settling lets the hidden units
  soak up most of the output's error, so little is left to teach the
  weights. On a 30,000-step first world, backprop got its surprise down to
  12.7 while the network stayed at 36, the same as no hidden layer.
  **Change:** each hidden layer weighs its own error by a *precision*
  (how firmly it holds to what the layer below predicts). With a high
  precision the output's error is passed down in proportion, and the
  network learns as backprop does, still with only local updates. A unit
  test checks this. Chosen: precision 100.
- **Size and rate.** 16, 32 and 64 hidden units at rates 0.05 and 0.1.
  Chosen: **64 units, rate 0.05**, the lowest new-world surprise for the
  network. A rate of 0.1 would have met rule 2 (−42%), but only because
  that rate makes the no-hidden-layer learner much worse (85.8, up from
  56.1). The network itself did worse at 0.1, so it was not chosen.

## Results (seeds 1–100 and 111–210, one run)

`cargo run --release --bin network -- --judge` prints the verdicts
([judging.txt](judging.txt)) and writes [network.csv](network.csv).

| Rule | Result | Verdict |
|---|---|---|
| 1. Network ≥ 25% below today's map, new world | +758% [+727%, +790%] | **missed** |
| 2. Network ≥ 25% below no hidden layer | −16% [−16%, −15%] | **missed** |
| 3. Network at most 10% above backprop | −0% [−1%, −0%] | **met** |
| 4. A single bump unit in ≥ 80% of seeds | 16 of 200 (8%) | **missed** |

Mean total "surprise" over 200 steps:

| Learner | New world, first 200 steps | First world, last 200 steps |
|---|--:|--:|
| Today's map | 4.5 | 0.2 |
| Network (predictive coding) | 46.3 | 33.6 |
| No hidden layer | 55.0 | 45.5 |
| Backprop | 46.4 | 33.5 |

The network's energy prediction is close: its squared error is 0.005
(in meals²), so it is typically off by about 0.07 of a meal.

## What it shows

- **My first rule was built on a wrong guess.** I expected the map to
  know little in a new world. It knows almost everything almost at once.
  In a 12×12 world, six of the nine squares in the next view are in view
  now, and a wandering body sees the other three within a few steps. The
  map remembers each square it has seen, so it is right about the next
  view almost every time, even in its first 200 steps somewhere new. A
  network that only knows "how the world works", and nothing about
  places, cannot match that. Predicting the next view rewards memory of
  places, not understanding.
- **Hidden layers help, but 3,000 steps is too little.** The network
  beats no hidden layer by 16%, not 25%. With ten times the steps,
  backprop reaches a surprise of 12.7, near what is possible (the squares
  it has not seen yet can only be guessed). So the shape can learn the
  physics; one life of 3,000 random steps is not enough data.
- **Local learning matches backprop**, once each hidden layer has a
  precision. That is the one rule met. It also says the shortfall is
  data and task, not the learning rule.
- **No single "bump" unit.** The best single unit separates bumps from
  moves with an area under the curve of 0.80 on average. The knowledge is
  spread over several units, as I guessed it might be. Reading it will
  need the concept layer, not one unit at a time.
- **Part of what it learns is the first world.** Its surprise is higher in
  the new world (46) than at the end of the first (34), and 800 steps in
  it is still around 40. Some of what it learned is that world's layout
  statistics, not physics.

**Where this points.** The network should not compete with the map on
what the map does well (where things are). It should cover what the map
cannot: squares it has never seen, and what actions do. That means
combining them, with the network as the map's prior, behind the gate.
That is the next slice to plan. Separately, the tests need a body that
lives longer than 3,000 random steps, or one that moves with purpose.

## Prior: the completion net as the map's prior (card #1189)

**Built, tuned on spent seeds, not yet judged.** Decisions D161-D163; judging
waits on Nano's OK for fresh seeds 4301-4500 (Q36). Off by default
(`Recall::completion: None`); off is byte-identical (all golden tests,
including the ignored whole-life one run with `--include-ignored`, pass
against their unchanged hashes; `Traffic`'s Debug shows only the original
counters so the new first-sighting ones stay outside that check).

**What it is.** The map's prior for a square it has never seen is one global
kind distribution. Neither net above can improve on that: the physics net
sees only the 3x3 view, and the patterns net (D5) works on squares already
seen. So a third small head, `src/completion.rs`, reads what the map and
diary believe about a square's eight neighbours (kind distribution plus a
known flag each) and predicts the square's kind. Local predictive-coding
updates only; it learns from each first sighting, the squares it is used
for. It replaces the global prior only where the map knows nothing
(`Source::Unknown`), so the planner's forecast, the apprentice's expectation
of unseen ground, and nothing else, change. Blending by the map's confidence
is a later card. Its map is not wiped when the maps are (`forget_maps`),
like the patterns: general knowledge.

**Rules fixed before any run** (D162; paired per seed, 90% interval from
`apprentice::judge`, met only if the whole interval is on the right side;
arms P = completion on, N = global prior). `cargo run --release --bin prior
-- --list 4301-4500` prints them.

| | Mark | Bar |
|---|---|---|
| a | First-visit loss: log-loss of the believed kind at a square's first sighting in the map in use, per first sighting, bush test world | typical change <= -3% |
| b | Bush test world: sleeps and meals | sleeps <= +10%, meals >= -10% (guards) |
| c | Home test (D15) | raw wrong per test, upper 90% <= +0.25 |
| d | Baseline sleeps: barren test and raised worlds | <= +10% each |
| e | Byte identity with it off, seeds 101-102 | exact |

The worlds are iid (12% walls, 5% hazards, 5 food, outside the grid is wall),
so only borders and neighbour structure can help; the bar in (a) is
modest on purpose. One amendment before any run: (a) was written "first
1,000 steps"; the counter lives in the memory's traffic and covers the whole
4,000-step bush test world, where nearly every first sighting is in the
first hundreds.

**Tuning (spent seeds 101-110, 10 lives per row; every row run).** Picked by
viability (nothing blows up, no guard visibly broken), not by the marked
gap (D138 pattern). Ten seeds are noisy: intervals are wide.

| Rate | Hidden | (a) first-visit loss | (b) bush sleeps | (d) barren sleeps | (c) home wrong, raw |
|--:|--:|--|--|--|--|
| 0.1 (2 seeds only) | 16 | +5% [-9%, +22%] | -6% [-47%, +67%] | +29% [-37%, +165%] | +1.50 [+0.68, +2.32] |
| 0.01 | 16 | -5% [-9%, -0%] | +18% [-9%, +54%] | -24% [-42%, -0%] | +0.00 [-0.43, +0.43] |
| **0.03** | **16** | -7% [-10%, -3%] | -11% [-29%, +10%] | -19% [-28%, -9%] | -0.40 [-0.76, -0.04] |
| 0.03 | 8 | -8% [-12%, -3%] | -12% [-32%, +13%] | -11% [-28%, +11%] | +0.00 [-0.49, +0.49] |
| 0.03 | 32 | -5% [-9%, -0%] | +3% [-12%, +21%] | -12% [-28%, +8%] | -0.30 [-0.55, -0.05] |

The first try at rate 0.1 (2 seeds) was visibly worse: an under-trained net
guesses worse than the global prior's base rate, and the home test went
wrong 1.5 more times per test. The rates 0.05 and 0.2 named in D163 were not run: the rate
trend pointed the other way. Chosen: **rate 0.03, 16 hidden units**; the
defaults in code. Meals were within 1% in every row. Expect (a) to be the
hard mark: in an iid world most of the gain is at the edge.

## Prior: judged once on fresh seeds 4301-4500 (D170, D171)

Judge run 48298818155 (PR #95, head 9b63974), `prior --list 4301-4500`,
paired per seed, 90% intervals, bars as pinned above. **No mark missed; the
surprise mark was not met.** Correction (Nano, PR #95): (b) is pinned per
1,000 steps. The first printout used 4,000-step totals (sleeps +5% [+0%,
+11%], unclear; meals unchanged). The table is recomputed from the original
artifact with counts divided by 4 before the paired log ratio; `bin prior`
now prints per 1,000 steps. Barren sleeps (d) are pinned as a count, not
per 1k (per 1k they would read +7.4% [+2.2%, +12.9%], also unclear).

| Mark | Change P vs N | Raw (N -> P) | Verdict |
|---|---|---|---|
| a. first-visit loss, nats per first sighting | -3% [-4%, -1%] | 1.053 -> 1.005 | unclear (bar <= -3%) |
| b. bush meals per 1k | -0.28% [-0.61%, +0.05%] | 72.6 -> 72.4 | met |
| b. bush sleeps per 1k | +3.09% [-0.26%, +6.56%] | 1.60 -> 1.69 | met (bar <= +10%) |
| c. home wrong per test, raw | -0.01 [-0.10, +0.08] | 0.405 -> 0.395 | met (<= +0.25) |
| d. raised sleeps | +3% [+1%, +5%] | 22.1 -> 22.9 | met |
| d. barren sleeps | +9% [+3%, +16%] | 5.40 -> 6.14 | unclear (bar <= +10%) |
| e. byte identity (off) | | | met (goldens unchanged) |

Reading (D151): the net gives a small real gain in what it expects of
unseen squares (the point sits at the bar), as the iid worlds predicted: only
borders carry structure. Barren sleeps drift up, about +0.7 per life,
and its upper end sits above the guard. The piece stays **off**, and no
flip is proposed. A fix, not a drop: the likely cost is a confident wrong
guess on a few squares, which sends the apprentice to look again. Next step
for the card is a variant that blends by the map's confidence (D161's later
card), judged on a new block with Nano's OK.

## Prior: on by default (D190)

Flipped 2026-12-12 on Nano's order, in its own PR (card #1189; brain rule
D151). `Recall::default()` now carries `completion: Some(CompletionNet::
default())`; set `completion: None` for the global prior (the six golden
hashes before the flip come back). `bin prior` pins N as `completion: None`
explicitly and gains `--merge DIR` for shard reports. Measurement is on hold: a block of fresh seeds (5301-5500 reserved, not
authorised) waits on the owner's receipt. The result is a measurement, not a permission: a miss means a fix
(the blend by map confidence), never a drop.
