# Retention: does learning to walk erase turning?

Card #707 proposed consolidation between stages, in case learning a new
stage overwrites the last one. The facing track never measured that: each
stage was trained from scratch. This is the cheap check first (Nano,
2026-11-03). If turning holds up, consolidation is dropped and only replay
practice stays on the card.

Marks are pinned here before any run.

## Set-up

One world and one body throughout: the walking five-box world with the
innate heading ring (`Stage::Walking`, 4 motors), so the motors, looks and
percept stay the same across phases and only the experience changes.

- **Learner.** The facing PC learner with context units
  (`Memory::Context`), rate 0.05, unchanged.
- **Phase A, turning (20,000 steps).** The driver never fires the forward
  motor, so it turns and stares in the centre. With the ring this is the
  matching stage, which every learner passed.
- **Phase B, walking (40,000 steps).** The normal walking driver, forward
  included. Its stall at about 0.8 one-ahead is known.
- **Control C (40,000 steps).** From the same end-of-A learner, more
  turning instead of walking.
- **Turning test.** A frozen copy of the learner (no learning, memory
  zeroed at the start) predicts the view after each turn on one fixed
  2,000-step turning-only episode in the centre: the same world copy,
  noise and driver every time it is run. Score = share of turns predicted
  right (nearest look). Run after A, after B, and after C.
- **Weight change.** L2 distance over every weight and bias of the net:
  `|B − A|` (walking), `|C − A|` (control), and `|A − start|` (what
  learning turning took).

## Marks (pinned)

Seeds 1001–1200, paired seed by seed, 90% intervals (`apprentice::judge`).
No tuning: every setting comes from the facing track. Smoke runs on 101–102
only.

1. **Decay (D).** Drop = turning test after A − turning test after B, raw
   accuracy, mean over seeds. **Held** if the interval's top is ≤ 0.05;
   **decayed** if its bottom is > 0.05; unclear otherwise. Why 0.05: the
   facing pass bar is ≥ 95% one-ahead, so a 5-point drop is enough to take
   a passing learner out of it.
2. **Touched (T).** Ratio = `|B − A|` / `|C − A|` per seed, typical value
   as the geometric mean with a 90% interval on its log. **Touched** if the
   interval's bottom is ≥ 2 (walking moved the weights at least twice as
   far as more turning did); **untouched** if its top is < 2; unclear
   otherwise. Nano's point: walking stalls, so it might barely move the
   learner, and then no decay would mean nothing.

Reading, fixed now:

- D held and T touched: turning held up. Drop consolidation from #707.
- D decayed: forgetting is real here; consolidation stays on the card.
- D held and T untouched or unclear: no decay, but walking may not have
  moved it enough to tell. Not evidence either way.
- D unclear: say so; no reading.

Reported only, not judged: control drop (after A − after C), walking's
one-ahead at the end of B, and `|B − A|` / `|A − start|`.

Run: `cargo run --release --bin retention -- --from 1001 --seeds 200`.

## Results (seeds 1001–1200): turning decayed

Run once at the commit that added the harness; smoke on 101–102 only
(drop +0.045 there, n = 2).

| | Mean | 90% interval | Mark | Verdict |
|---|---|---|---|---|
| D: drop after walking | +0.150 | [+0.133, +0.166] | held if top ≤ 0.05 | **missed: decayed** |
| T: \|B − A\| / \|C − A\| | ×3.56 | [×3.51, ×3.61] | touched if bottom ≥ 2 | **met: touched** |

**Reading: forgetting is real here, so consolidation stays on #707.**

- Turning test: 1.000 after A (199 of 200 seeds perfect), 0.850 after
  walking (median 0.875, 10th percentile 0.640, worst 0.287), 1.000 after
  more turning. 69 of 200 seeds still score ≥ 0.95 after walking.
- The control loses nothing (−0.000 [−0.000, +0.000]), so the drop comes
  from walking, not from more training.
- Walking moved the weights about as far as learning turning did (|B − A| /
  |A − start| ×0.97), and 3.6× as far as more turning. Walking one-ahead at
  the end of B: 0.80, as in the facing track.
- **What the misses are** (reported only; added after the smoke run, which
  changes no mark): 78% of the misses after walking predict a view the
  centre never shows, either a side box's back wall (the centre box) or the
  dark. A side box's look is seen only from the centre, so what it sees
  already says where it stands. Learning the side-box turns
  (turn → dark) leaks into the centre's turns through weights the two
  share (motor and ring inputs). This is interference, not a failure to
  hold a fact across steps.

## Clones: does the clone learner forget? (card #1165)

Status: design and marks pinned before any run (D13). Design rows
D119–D123, Q31 open. Judging waits until #633 accepts a learner (#1184
met) and Nano OKs the fresh block (D122), as walls does (D105).

The e-prop net above leaked: walking erased 0.150 of turning through shared
weights, and per-weight stiffness cut that to +0.017 [+0.012, +0.021]
(docs/stiffness, D34). The clone learner (`src/clones.rs`, D40) keeps
separate transition counts per motor and view, so it may not leak. This
measures it, across all three stages so far.

### Set-up (D119)

- **World.** `Stage::Walls` throughout (one percept width: look 8, touch 2,
  ring 4). Walls down in A and B, up in C (D106, D111).
- **Learner.** The clone learner at docs/hold's settings: clones 16,
  recruit 5, persist 1, jitter 0.001. Nothing tuned (D110).
- **Life L.** A turning 20,000 → B walking 400,000 → C walls 400,000:
  docs/walls's life (D107), same seed derivation, so its after-B and after-C
  turning and walls-up walking tests reproduce `walls` on the same seed.
- **Controls**, forked copies of the same learner, own driver seeds, so L is
  unchanged by them:
  - **K1**: after A, 800,000 more turning. Tested at 420,000 total steps
    (same as L after B) and at 820,000 (same as L after C).
  - **K2**: after B, 400,000 more walking, walls down (820,000 total, same
    as L after C).
- **Frozen tests** (a copy, belief restarted on the first percept, no
  learning, one fixed 2,000-step episode from the same world copy every
  time, docs/walls's form):
  - **Turning test:** docs/walls's, unchanged (centre, never forward; share
    of turns whose next look is predicted right).
  - **Walking test, walls down:** the walking world as B taught it, walking
    driver, non-stare firings, look part only. Scored two ways (D121):
    **kept** leaves out firings that would be bumps if walls were up
    (forward from the centre into the walled box, forward from a side box
    into the dark), which C rightly overturns; **all** scores every firing.
  - docs/walls's walls-up walking test is reported beside it.
- **Weights moved.** The row-normalised transition counts (count / row
  sum, what the predictor reads) over the rows and columns of clones that
  existed at the fork point, only the motors the earlier stage's driver
  fired (turning: every motor but forward; walking: all), L2 distance from
  the fork point.

### Marks (pinned, D120)

200 fresh seeds, paired seed by seed, 90% intervals (`apprentice::judge`),
raw accuracies beside. Each drop = control − life at equal total steps:

1. **M1, turning after walking.** turn(K1 at 420k) − turn(L after B).
2. **M2, walking after walls.** walk-kept(K2) − walk-kept(L after C). The
   all-steps drop is reported with its own interval and verdict under the
   same rule (Q31 open: Nano may want all steps judged).
3. **M3, turning after walls.** turn(K1 at 820k) − turn(L after C).

Each: **held** if the interval's top ≤ 0.021, **forgot** if its bottom
> 0.021, unclear otherwise. 0.021 is the stiffness arm's upper bound (D34),
as the card asks.

**Touched**, one per mark (mark T's form): ratio = how far the later stage
moved the earlier stage's weights / how far the control moved them, from
the same fork point. M1: L after B vs K1 at 420k, from L after A. M2: L
after C vs K2, from L after B. M3: L after C vs K1 at 820k, from L after
A. Geometric mean with a 90% interval on its log; **touched** if the bottom
≥ 2, untouched if the top < 2, unclear otherwise. A seed whose control moved
nothing is reported and makes that touched mark unclear.

**Reading, per mark, fixed now:**

- Held and touched: no forgetting.
- Forgot: forgetting; build the stiffness arm (D123) and judge it.
- Held and untouched or unclear: no evidence (the later stage may barely
  have trained it).
- Drop unclear: say so; no reading.

Reported, not judged: the plain drops (after A − after B, after A − after
C, after B − after C), the control drops (after A − K1, after B − K2), the
walls-up walking tests, views known after each stage.

### Seeds (D122)

Smoke on spent 101–102. Preview on spent 201–210: nothing is tuned there; it
only decides whether the stiffness arm is built, and tunes its λ if so.
Judge once on 200 fresh seeds, reserved, not allocated: the 200 after
#1164's block (3701–3900 if #1184 takes 3301–3500 and #1164 3501–3700). If
#633 accepts a different learner or walking length (#1184, D113), the
preview is redone with it and disclosed before judging.

### Stiffness arm, only if it forgets (D123)

During each later stage, every count increment on a transition row (clone,
motor) is scaled by 1 / (1 + λ · Ω_i / Ω̄): Ω_i = count mass that row
gathered in the earlier stages (prior excluded), Ω̄ = mean Ω over rows,
both frozen at the later stage's start. Ruled local (QA.md § Learners).
λ = 0 is the plain learner; off by default. If built: λ ∈ {1, 3, 10, 30} on
201–210, docs/stiffness's pick rule, one λ judged.

Run: `cargo run --release --bin retention -- --clones --from F --seeds N`.

### Preview (spent 201–210), not a verdict

Run at this harness's commit, nothing tuned; smoke on 101–102 agrees. Means
over 10 seeds with 90% intervals; a preview, not a judging run (D122).

| Mark | Control | Life | Drop | Rule | Touched (life / control) |
|---|---|---|---|---|---|
| M1 turning after walking | 1.000 | 1.000 | +0.000 [+0.000, +0.000] | held | ×0.55 [×0.53, ×0.57] untouched |
| M2 walking after walls, kept | 0.985 | 0.975 | +0.011 [+0.007, +0.014] | held | ×3.05 [×2.94, ×3.16] touched |
| M3 turning after walls | 1.000 | 1.000 | +0.000 [+0.000, +0.000] | held | ×0.84 [×0.81, ×0.86] untouched |

Pinned readings on this preview: M1 and M3 no evidence, M2 no forgetting.
No forgetting is seen anywhere, so the stiffness arm is not built (D123).

- Turning test 1.000 on all 10 seeds after A, after B and after C.
- M2 all steps: +0.011 [+0.007, +0.015], held, so Q31 does not change the
  preview.
- Plain drops: walking after B − after C (kept) +0.005 [+0.002, +0.008];
  the walls-up walking test (docs/walls's) +0.061 [+0.048, +0.074], as in
  docs/walls's tuning; that test scores the walls world, place lost around
  bumps included.
- Views known after A / B / C: 4 / 12–14 / 17–20.

### Reported after the preview (D124)

Added after the preview, reported only, never changes a reading: count mass
each later stage added on the touched rows (same rows, columns, motors;
the persist prior excluded, jitter ≤ 0.001 per entry left in), life vs
control from the same fork, and as a share of what those rows held at the
fork.

| Mark | Added, life | Added, control | Held at fork | Share, life | Share, control |
|---|---|---|---|---|---|
| M1 | 52,329 | 400,000 | 20,005 | ×2.62 [2.59, 2.64] | ×20.0 |
| M2 | 353,356 | 399,999 | 420,081 | ×0.84 | ×0.95 |
| M3 | 124,374 | 800,000 | 20,005 | ×6.22 [6.20, 6.24] | ×40.0 |

Reading, unchecked beyond this: walking put 2.6 times A's turning counts on
the centre's turning rows (walls 6.2 times), so M1 and M3 are not
"barely trained". They moved less than the controls because the controls
added 8 to 15 times more counts there. The clone learner shares no weights
between views, so a later stage changes the centre's turning rows only when
it turns in the centre, and then in agreement with A. The e-prop mark T
assumed shared weights; here "untouched" looks like the mechanism of not
forgetting rather than a sign of too little training.
