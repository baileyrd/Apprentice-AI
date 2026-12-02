# Gate: active memory decides what reaches the diary

Nano's memory design has three tiers in a loop: **active memory** (small,
what is in mind now) → **short-term** (the diary) → **long-term** (the maps
and patterns, written in sleep). Long-term memory's predictions flow back
into active memory and decide what is "surprising" enough to be kept.

Today there is no gate. Every square in view, every step, goes into the
diary: nine sightings a step, most of them a wall or floor it has seen a
hundred times. The diary fills in 64 steps and forces a nap, and sleep
replays all of it.

This phase is the first slice of the network phase, on today's tables. The
hidden-layer network comes in a later slice and will sit behind the same
gate.

## Words used here

- **"Surprise"**: prediction error. For one sighting, the squared
  difference between what memory predicted for the square and what was
  seen, as in every phase since phase 1. It is how the idea might show up
  in code, not a claim that the apprentice feels anything.
- **Long-term's guess** for a square: what patterns expect of it, or else
  what the map in use holds. It is the guess before anything seen since the
  last sleep.

## The change

- **Active memory.** Every sighting goes into active memory first: a
  small store of the squares seen most recently (18, two views' worth),
  each with its working belief. When it is full the oldest square drops
  out. It answers predictions first. Sleep clears it.
- **The gate.** A sighting is written into the diary only if one of these
  holds:
  - long-term memory does not know the square yet;
  - it is "surprising": its error against long-term's guess is above a
    threshold;
  - it is at stake: a square it ate from, still waiting to grow back
    (patterns about regrowth learn from these).
- **Confirmations.** A sighting that is not written still leaves a trace
  in short-term memory: "this square held". In sleep a confirmed square is
  rehearsed (it does not fade, and grows stiffer) without being replayed.
- Everything else is as before: the diary answers before the map, fills,
  forces a nap when full, and is replayed into the map in sleep.

The gate is a setting of the memory (`Recall::gate`), off by default, so
every earlier test gives the same numbers as before. The test below turns
it on.

## Test

Two lives, each run twice from the same seed, gate off and gate on:

1. **The language test's life, with no mentor** (as in PR #14): four
   upbringing worlds of 1,000 steps, bush and barren in turn, then a new
   bush world (4,000 steps) and, from a second upbringing, a new barren
   world (2,000 steps).
2. **The home test** (as in PR #11): 3,000 steps at home, then 300 steps
   in home as it left it, home with one wall moved, or each of three
   strangers.

## Rules fixed before any run

Tuning on seeds 101–110 only (the threshold and active memory's size).
Judged once on seeds 1–100 and 111–210, each rule paired seed by seed,
read from the 90% interval as met, missed or unclear with
`apprentice::judge` (the method of PR #18).

1. **The diary carries much less.** In the new bush world, sightings
   written into the diary: typical change at most −50% against gate off.
2. **Fewer naps.** In the new bush world, naps forced by a full diary:
   typical change at most −30%.
3. **What is new still gets through.** Over the new bush world, of the
   sightings where long-term's most likely kind is not what was seen, the
   share written into the diary, per seed; the median over seeds is at
   least 0.95.
4. **No regressions** (typical change against gate off at most +10%
   each): sleeps in the new bush world, sleeps in the new barren world,
   false hopes in the new barren world, and wrong answers in the home
   test (out of five trials per seed, read after 100 steps).

Reported but not judged: the same numbers on the whole upbringing, and
the home test's answers after 300 steps.

My guess before running: rules 1 and 2 met by a wide margin, since in a
known world nearly every sighting is a confirmation. Rule 3 met almost by
construction. Rule 4 is the real question: fewer replays per sleep mean
the general patterns learn from fewer sightings of squares that did not
change, which could tilt them toward "things change", and confirmations
stiffen a square once per sleep instead of once per sighting, so known
squares may fade differently.

## Tuning (seeds 101–110)

The first tuning run turned up a flaw in the design above, fixed before
judging. With only "surprising" sightings replayed, the general patterns
learned mostly from squares that changed, so they came to expect change:
an empty square seen 4–7 steps ago was given an 8–9% chance of being food
(0–4% with the gate off), and up to 43% after 128 steps. **Change:**
confirmations now also teach the patterns they confirm. Short-term memory
keeps a tally per pattern (state, age group, word, what was seen), not an
entry per sighting, and sleep replays the tally before the diary. That
brought the patterns back near gate-off levels.

Then, with the tally: threshold 0.05, 0.1 and 0.2; active memory of 9, 18
and 36 squares. All met rules 1–3; bush sleeps on 10 seeds ranged from
−29% to +42%, all unclear. Chosen: **threshold 0.05, 18 squares**, the
best bush sleeps. A threshold of 0 writes everything and gives exactly
the gate-off numbers, and gate off gives exactly PR #14's numbers (checked
on seeds 1–4).

## Results (seeds 1–100 and 111–210, one run)

`cargo run --release --bin gate -- --judge` prints the verdicts
([judging.txt](judging.txt)) and writes [gate.csv](gate.csv).

| Rule | Result | Verdict |
|---|---|---|
| 1. Diary carries much less (≤ −50%) | −88% [−88%, −87%] | **met** |
| 2. Fewer naps (≤ −30%) | −90% [−91%, −89%] | **met** |
| 3. Unexpected sightings written (median ≥ 0.95) | 1.000 | **met** |
| 4. No regressions (each ≤ +10%) | | **missed** |
| – bush sleeps | +24% [+10%, +40%] | missed |
| – barren sleeps | −49% [−51%, −47%] | met |
| – barren false hopes | +39% [+11%, +74%] | missed |
| – home-test wrong answers (100 steps) | −14% [−17%, −10%] | met |

Numbers are the typical change against gate off, with the 90% interval in
brackets. Reported only: in the upbringing, diary writes −80%, naps −92%,
sleeps −27%; home-test wrong answers after 300 steps −9%.

## What it shows

- **The gate does its job.** In a world it has started to know, nearly
  nine sightings in ten were confirmations, and nothing unexpected was
  dropped. The diary fills about ten times more slowly, so naps almost
  stop (50.7 → 4.1 per bush world, on average).
- **It evens lives out rather than improving them.** Bush sleeps, by how
  the seed did with the gate off:

  | Gate-off bush sleeps | Seeds | Off (mean) | On (mean) | Typical change |
  |---|--:|--:|--:|--:|
  | 0–5 | 68 | 3.3 | 12.8 | +158% |
  | 6–15 | 77 | 9.2 | 16.3 | +44% |
  | 16–40 | 25 | 26.7 | 19.8 | −30% |
  | over 40 | 30 | 97.7 | 33.6 | −74% |

  The mean falls (22.7 → 18.1) but the typical seed does worse, so the
  rule is missed. Lives that went well get worse, and lives that went
  badly get much better.
- **The false-hope miss comes from eating more.** In the barren world it
  eats three times as often (30.9 → 94.0 meals on average) and wastes far
  fewer tries on squares it ate from (futile returns 24.2 → 4.6), so more
  eaten squares come back into view. Per meal, false hopes fall from 0.71
  to 0.28. The gate-off apprentice starves in barren worlds (about one
  sleep every 35 steps); with the gate it sleeps half as often. The rule
  counted false hopes, not false hopes per meal, so it stands as missed.
- **Likely cause of both, unchecked:** the map now learns mostly in the
  long sleeps, not in naps every 64 steps. Where quick updating pays (a
  good life in a bush world, learning where bushes are) that costs; where
  stale beliefs hurt (expecting a barren world's eaten squares to regrow),
  learning less often from fewer, surprising sightings seems to help. The
  next card in Nano's design, sleep with a replay budget chosen by
  "surprise" and stakes, is where to test this.

The gate stays off by default (`Recall::gate: None`), so no earlier result
changes.

## Re-judging (2026-12), card #1161: marks fixed before running

Nano chose to judge the gate once more on current main instead of
deleting it (Q7, D70). Since PR #19 the patterns became a network (D5),
revisit 1/128 became the default (D21) and the excuse was deleted
(`Excuse::Never`, D25). `apprentice::life::lives` builds both arms from
`Recall::default()` and `Drives::default()`, so these come in on their
own. With the network, PR #24 saw the gate with fewer bush sleeps than
the default (12.8 against 14.2, docs/fair-mix), but it was never judged
on today's defaults. Marks, seeds and reading are D71.

- **OFF**: current main, `Recall::default()` (gate `None`).
- **ON**: the same with the gate at PR #19's tuning: threshold 0.05,
  active memory of 18 squares, diary capacity unchanged.

Same lives as above (no-mentor language life, then the home test), paired
by seed, 90% intervals from `apprentice::judge` (D12), raw paired
difference beside every percentage. Judged once on 200 fresh seeds
2301–2500 (D71). Smoke on 101–102 (spent, PR #19's tuning seeds). No
tuning: threshold and span stay as tuned in PR #19.

    cargo run --release --bin gate -- --seeds 2 --from 101            # smoke
    cargo run --release --bin gate -- --judge --range 2301-2500       # the one judging run

`--range` takes a comma list of inclusive ranges, as revisit's `--seeds`
does (D67). `--judge` with no `--range` still means 1–100 and 111–210, so
PR #19's numbers above still reproduce. `--seeds N --from S` are
unchanged.

Marks (ON against OFF):

1. **Bush sleeps** (headline, D24): in the new bush world, typical change
   at most +10%. This is the mark the gate missed in PR #19 (+24%).
2. **No other regressions**, typical change at most +10% each: sleeps in
   the new barren world, and home-test wrong answers after 100 steps (out
   of five trials per seed).
3. **Home-test hard limit** (D15, locked by D69): raw paired difference in
   home-test wrong answers after 100 steps, ON − OFF, upper end of the 90%
   interval at most +0.25.
4. **Check that the gate does its job**: as PR #19's rule 3, of the
   sightings where long-term's most likely kind is not what was seen, the
   share written to the diary, median over seeds at least 0.95.

Reported, not judged: diary writes and naps in the bush world (the
gate's purpose), barren false hopes (D23: reported, never a mark), meals
and futile returns in both worlds, the upbringing's writes, naps and
sleeps, home-test wrong answers after 300 steps.

Reading:

- **All four met**: recommend to Nano turning the gate on by default, in
  its own PR, only with his OK (D1).
- **Mark 1 or mark 3 missed**: the gate fails bush learning (D24) or the
  home-test limit (D15). Recommend deleting it (Q7's option a: own PR,
  byte-identical outputs with it off before and after, last commit with
  it recorded), with Nano's OK (D1).
- **Mark 2 missed, marks 1 and 3 met**: state the miss plainly; the gate
  stays off. Offer Nano the choice of deleting it or keeping it off as an
  experiment setting. Recommend deleting it.
- **Some unclear, none missed**: not enough to turn it on. It stays off,
  and the result is reported as unclear. This was the one more judging
  run: no re-run on new seeds without Nano. Offer delete or keep off;
  recommend deleting it.
- **Mark 4 missed**: the gate is dropping what is new, which is a bug.
  Stop, and do not read marks 1–3 as evidence until it is found.

This run turns nothing on and deletes nothing.

## Re-judging results (seeds 2301–2500, one run)

Run once on GitHub by the `judge` workflow (PR #63, head 6a1167c, run
46959387249): `cargo run --release --bin gate -- --judge --range
2301-2500`. Output in [rejudge-judging.txt](rejudge-judging.txt) and
[rejudge.csv](rejudge.csv).

| Mark | ON vs OFF | Raw difference (means OFF → ON) | Verdict |
|---|---|---|---|
| 1. Bush sleeps ≤ +10% | +69% [+62%, +77%] | +5.05 [+4.50, +5.60] (6.9 → 12.0) | **missed** |
| 2a. Barren sleeps ≤ +10% | +283% [+266%, +302%] | +17.4 [+16.8, +17.9] (6.1 → 23.4) | **missed** |
| 2b. Home-test wrong (100 steps) ≤ +10% | −6% [−11%, −1%] | −0.10 [−0.19, +0.00] (0.37 → 0.28) | **met** |
| 3. Home-test limit, raw upper 90% ≤ +0.25 | | upper +0.00 | **met** |
| 4. Unexpected sightings written, median ≥ 0.95 | | 1.000 [1.000, 1.000] | **met** |

Reported only: bush diary writes −87% (36,000 → 4,880), bush naps −92%,
barren false hopes 1.8 → 33.5, bush meals −3% (294 → 285), barren meals
−23% (143 → 109), upbringing sleeps +89%.

The gate still does its job (it writes every surprise, mark 4) and cuts
the diary by seven-eighths, but on today's defaults it costs sleep:
+73% in the new bush world and nearly four times as many in the new
barren world. The barren cost is new since PR #19, when it cut barren
sleeps; the cause is unchecked (revisit 1/128 is the obvious change
since then, not tested here). Reading (D71): mark 1
missed, so the recommendation was to delete the gate (own PR, outputs
byte-identical with it off, last commit recorded), with Nano's OK. Nano
chose instead to keep it as an experiment setting (D73): the code stays
as is, off by default, and Q7 is closed with these results on record.
Turning it on or deleting it later needs his OK in its own PR (D1).
