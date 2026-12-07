# Patterns network: long-term patterns held in a network, not a table

The network phase (PR #20) showed that a network cannot beat the map at
predicting the next view: the map remembers places, and in these small
worlds it has seen nearly every square. What the map cannot do is guess a
square it has no reason to know about, for example a bush it ate from 40
steps ago. That guess comes from the **patterns**: the slowest memory,
learned in sleep from every world, keyed on a square's last change and how
long ago it was ("eaten, 32–63 steps ago → food again with chance 0.8").

Today the patterns are a table: one belief per (last change × age group),
8 age groups of doubling length, each entry learned on its own by a delta
rule. Nothing learned about "eaten 16–31 steps ago" carries to "eaten
32–63 steps ago", and the table has no idea what happens between groups.

This slice swaps the table for the PR #20 network, with its hidden layer
and its local, predictive-coding learning (no backprop). It sees the last
change (one-hot), the age group (one-hot) and the age itself (log2(age)/8),
and predicts what the square holds now. Everything else stays: the same
samples from sleep, the same evidence gate (a pattern speaks only after
`pattern_min` samples), and word patterns and trust stay tables.

This is the network as the map's prior where it can matter: the map asks
the patterns what an unseen-lately square holds, and the patterns are now
the network.

## Test

The gate phase's life (PR #19), now shared in `apprentice::life`: four
upbringing worlds of 1,000 steps (bush and barren in turn), then a new
bush world for 4,000 steps; from a second upbringing, a new barren world
for 2,000 steps; and the home test (home, home as left, home with a wall
moved, three strangers). Each seed is lived twice: patterns in a table
(today's apprentice, `Recall::default()`) and patterns in a network. The
active-memory gate is off in both.

## Rules fixed before any run

Tuning on seeds 101–110 only. Judged once on seeds 1–100 and 111–210, each
comparison paired seed by seed, read from the 90% interval as met, missed
or unclear with `apprentice::judge` (the method of PR #18).

1. **It learns sooner.** A network shares what it learns between nearby
   ages and kinds of square, so it should need fewer samples. Sleeps in
   the four upbringing worlds: typical change at most −10%.
2. **It anticipates regrowth at least as well.** Bush-world sleeps: at
   most +10%.
3. **No regressions**, each at most +10%: barren-world sleeps, barren
   false hopes, home-test wrong answers after 100 steps.

Reported but not judged: meals in both worlds, futile returns in the
barren world, home-test wrong answers after 300 steps.

My guess before running: rule 1 unclear (four 1,000-step worlds give the
table plenty of samples already), rule 2 met, rule 3 met for sleeps and the
home test and at risk for false hopes, since a network smooths between age
groups and may blur "stays gone" into "grows back".

## Tuning (seeds 101–110)

Hidden units 8, 16, 32, 64 and 128 at rates 0.02 to 0.3. Small or slow
networks were worse than the table everywhere except false hopes: at 16
units and rate 0.05, upbringing sleeps rose 18% and barren sleeps 12%. They
learn too slowly to keep up with the table's per-entry delta rule. Bigger
and faster closed the gap: upbringing sleeps went from +24% (8 units, 0.02)
to +0% (64 units, 0.2). Past that it stopped helping: 128 units gave the
same, and rate 0.3 became unstable (false hopes up, bush sleeps 36).
**Chosen: 64 hidden units, rate 0.2**, the best bush sleeps (−35%) with
upbringing and barren sleeps level. No setting cut upbringing sleeps, so
rule 1 looked likely to miss before judging.

## Results (seeds 1–100 and 111–210, one run)

`cargo run --release --bin patterns_net -- --judge` prints the verdicts
([judging.txt](judging.txt)) and writes
[patterns_net.csv](patterns_net.csv). About 30 minutes on 4 cores.

| Rule | Result | Verdict |
|---|---|---|
| 1. Upbringing sleeps ≤ −10% | −3% [−5%, −2%] | **missed** |
| 2. Bush sleeps ≤ +10% | −7% [−17%, +6%] | **met** |
| 3a. Barren sleeps ≤ +10% | +3% [+1%, +4%] | **met** |
| 3b. Barren false hopes ≤ +10% | −85% [−88%, −82%] | **met** |
| 3c. Home-test wrong answers (100 steps) ≤ +10% | +13% [+7%, +19%] | **unclear** |

Means, table → network: bush sleeps 22.7 → 14.2, bush meals 246 → 279
(+24%), barren false hopes 21.9 → 1.7, barren futile returns 24.2 → 13.1
(−45%), home-test wrong answers per seed (of 5 trials) 0.3 → 0.6.

## What it shows

- **The network is much better at "stays gone".** False hopes in the
  barren world fall by 85% and futile returns by 45%, and it eats 24% more
  in the bush world. This is the opposite of my guess: I expected
  smoothing between age groups to blur "stays gone" into "grows back". The
  table's weakness here was already known (PR #14/#15: fixed-rate delta
  rule, last world wins). The network shares one set of weights across
  every age and state, so one barren world does not overwrite what bush
  worlds taught; the kind of square and the age both shape its answer.
- **It does not learn sooner.** Upbringing sleeps fall 3%, not 10%. Four
  1,000-step worlds already give the table enough samples, as guessed.
- **The home test got a little worse, cause unchecked.** About one more
  wrong answer per three seeds. The home test judges eaten bushes by
  pattern regrowth (PR #11), so a different regrowth belief changes which
  map fits; which trials flipped is not yet looked at.

## Looking into the home test (after PR #21)

Seeds 1–30 (part of the judging set, so these are diagnoses, not verdicts),
5 trials each, answers read after 100 steps:

- **Every extra wrong answer is a stranger taken for home.** Home and home
  with a wall moved are always answered right, both ways. Over the 200
  judging seeds, strangers taken for home: table 66 of 600, network 110 of
  600.
- **Not a less sure home map.** The network apprentice's home map is a
  little surer (mean top belief 0.978 against 0.962) over the same number
  of squares.
- **Not exploring less.** In strangers it stands still on 6 of 100 steps
  (table 7.8) and sees as many squares (61 against 62).
- **Not sleeping more.** It does run out of energy more often in strangers
  (115 against 68 times over 90 trials), but wrong answers are no more
  common in trials with a sleep than without.
- **Partly the regrowth judging.** A bush it ate from is judged by when it
  should grow back, not by the map (PR #11). Switching that off inside the
  trials only: table 5 wrong, network 9 (from 5 and 14), and each makes
  one mistake on home with a wall moved. About half the gap, on few trials.
  The network's guesses are softer (0.84 food at age 32, table 0.97), so
  a guess about a stranger's square can match what is seen more often.
- **A fix that failed.** Judging map fit only on fresh glances (squares not
  in view the step before) missed far more strangers (3–5 of 10 per
  stranger slot on seeds 101–110, against 1–3), even with "settle" scaled
  down to 75–150; it was reverted.

## Network on by default (PR #22)

`Recall::default()` now holds the patterns in the network (64 units, rate
0.2). The comparison that judges this switch is the one above: today's
default against the network, the same settings, the same seeds, so it was
not run again. Its verdicts stand: false hopes −85%, bush and barren sleeps
level, learns sooner missed, home-test wrong answers +13% (unclear), the
cost being strangers taken for home (about 18% of stranger trials against
11%). `patterns_net` still compares against the table, set explicitly.

Unit tests of patterns in memory now teach 300 meals, not 40: the network
shares what it learns across ages and needs more meals to settle than one
table entry does.

## Rerun after the excuse (card #544, handoff Q6)

The gap above (strangers taken for home 110/600 with the network against
66/600 with the table, seeds 1–100 and 111–210) was measured while eaten
bushes could still be excused by pattern regrowth. The excuse is gone
(PR #37 `Excuse::Never`, PR #40 deleted it), and the defaults have moved
since: revisit on (D21/D72), modulation gain on (`Modulation::TUNED`,
D82) and the felt-taught mushroom on (`Graft::FELT`, D94/D95). Both arms
run on main at 6026ee9 with all of those, through `life::lives` →
`Setting::from(Recall)`; the only difference between them is
`pattern_net` (table: `None`; network: `Some(PatternNet::default())`, 64
units, rate 0.2). Diagnosis only: no default changes here (D1, D5).

`cargo run --release --bin patterns_net -- --range LIST` lives the listed
seeds and, besides the usual report, prints this check and writes
`strangers.csv`. Without `--range` the output is unchanged (D30).

### Rules fixed before any run

Judged once on 200 fresh seeds (D12, D13), paired seed by seed with
`apprentice::judge`, table as base, network as test.

**Mark A, strangers taken for home** (per seed, 0–3 after 100 steps):
typical change (geometric mean of (x+1)/(b+1)), 90% interval.
- *Gap gone* if the upper end is at most +10%.
- *Gap remains* if the lower end is above 0%.
- Otherwise *unclear*.

The raw per-seed difference and its interval are printed beside the %,
but are not a second condition.

Reported only, no verdict: homes missed (of 2) as a guard; D15's raw
check (network − table wrong answers after 100 steps, upper end; D15
binds only default changes, and this card changes none); totals beside
the old 66/600 and 110/600.

What each reading means:
- **Gone**: propose closing #544 and ticking Q6. No default change.
- **Remains**: name the next cause to test, without building a fix here.
  The lead is eaten bushes judged by the network's softer regrowth
  guesses (about half the gap in the PR #21 diagnosis).
- **Unclear**: report it and leave Q6 open. A rerun needs another fresh
  block and Nano's OK.

Seeds: 3101–3300, allocated to this rerun with Nano's OK (D101); spent once
the run starts. Marks recorded as D100.

### Results (judge run 47763510980, head f09c91b, seeds 3101–3300)

Judged once; 3101–3300 are now spent. No re-run.

**Mark A, strangers taken for home**: typical change **+5%, 90%
interval [+1%, +9%]**; raw per seed +0.060 [−0.005, +0.125]. Totals:
table 44/600, network 56/600 (before the excuse went: 66 vs 110). The
gap fell from 44 to 12 strangers in 600.

**The pinned rules overlap here.** The upper end (+9%) is at most +10%,
so *gap gone* holds; the lower end (+1%) is above 0%, so *gap remains*
also holds. The rules above do not say which wins. The bin prints "gap
gone" only because it checks *gone* first; that order was not pinned and
is not a verdict. Read plainly: the network still takes slightly more
strangers for home than the table, a small real residual of about +5%
(12 more in 600), inside the +10% tolerance the *gone* mark allows.
Which reading this counts as (close #544 and tick Q6, or keep Q6 open
and test the regrowth lead) is Nano's call; it is not picked after the
fact here (D13, D102).

Reported only, no verdict:
- Homes missed (of 2): table 7/400, network 12/400; raw +0.025
  [−0.005, +0.055].
- D15 raw check, wrong after 100 steps (network − table): +0.085
  [+0.014, +0.156]; upper end within +0.25. D15 binds only default
  changes, and this card changes none.
- The usual `patterns_net` rules: upbringing sleeps −3% (missed, mark
  ≤ −10%); bush sleeps +0% (met); barren sleeps −11% (met); barren hopes
  −92% (met); home wrong at 100 steps +6% [+2%, +11%] (unclear).

No default change (D1, D5). Lesson for later marks: D103.

**Reading (Nano, D104): gone.** Nano takes the overlap as *gap gone*:
the residual sits inside the +10% tolerance (reported project-thread
selection, "Gone: close #544"). Q6 is ticked. Closing #544 and epic M0
on Mill Board is a separate step, not yet done: #544 is still Ready and
is to be moved after this PR merges. The residual is noted: the network still takes
about +5% more strangers for home than the table (12 more in 600). The
regrowth lead is not tested under #544. No default change.
