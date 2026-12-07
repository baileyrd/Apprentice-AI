# Routing: one table for who talks to whom

**Status: picked by Nano 2026-12-04 (D74); first cut per D75.** Builds
`docs/brain` § 2, the one piece of the approved proposal (D44) no build card
covered. Off by default (D1), local only (D2). No fresh seeds.

`docs/brain` § 2: regions talk only through one routing table: who may send
what to whom, and which stage must be awake. Today the routes are implicit in
`src/apprentice.rs`; the table makes them explicit and testable.

## Today's routes (read from `src/apprentice.rs`, main 0412acd)

Regions use the brain names of `docs/brain` § Term to module. "Body" is the
world's side of the `Agent` port (`Observation`, `Outcome`, `Needs`, `Said`).

| # | From | To | What | Where |
|---|---|---|---|---|
| 1 | Body | Sensory | the view | `act`: `model.observe(obs)` |
| 2 | Sensory | Prefrontal | forecast of a square | `learn_volatility`, `novelty`, `food`, `toll` via `model.predict` |
| 3 | Body | Prefrontal | energy, as hunger | `hunger(obs.energy)` |
| 4 | Sensory | Neuromod | surprise | `neuromod.sense(surprise, _)` |
| 5 | Prefrontal | Neuromod | hunger, as need | `neuromod.sense(_, hunger)` |
| 6 | Body | Language | the view, to check told squares | `check_told` |
| 7 | Mentor | Language | a word about a square | `hear`: `told.insert` |
| 8 | Mentor | Sensory | a word about a square | `hear`: `model.hear` |
| 9 | Language | Motor | a told square's learned meaning | `utility`: `meaning(word)` |
| 10 | Sensory | Motor | forecasts along each path | `plan`, `utility` |
| 11 | Prefrontal | Motor | valence, hunger, novelty | `choose`, `plan` |
| 12 | Body | Caregiver | needs | `sense`: `crier.now` |
| 13 | Caregiver | Motor | each cry's learned worth, loudness | `choose` |
| 14 | Body | Hippocampus | slept | `feel`: `model.sleep()` |
| 15 | Body | Sensory | fed at a square | `feel`: `model.fed(at)` |
| 16 | Body | Prefrontal | energy felt after acting | `feel`: valence delta rule |
| 17 | Prefrontal | Neuromod | reward (forecast error) | `feel`: `neuromod.outcome` |
| 18 | Prefrontal | Caregiver | reward, to credit cries | `feel`: `crier.learn` |
| 19 | Caregiver (outside) | Neuromod | tended | `tended`: `neuromod.bond()` |
| 20 | Neuromod | Prefrontal | the signals, as a gain on valence learning | `feel`: `gain(Route::Gain)` |
| 21 | Neuromod | Caregiver | the signals, as a gain on cry-worth learning | `broadcast`: `gain(Route::GainToCry)` |

Routes 20 and 21 came with docs/neuromod-routes (D76) and joined
`Table::today()` when the gain went on by default (D82, D83).

Hippocampus sits inside the model (`memory.rs` behind `WorldModel`), so its
routes to Sensory are internal to `M` today and stay so in a first cut.

Two facts the table makes visible:

- **Neuromod sent nothing** when this table was first drawn. Routes 20 and
  21 now carry the signals to two learners (docs/neuromod-routes).
- **Staging and the fast learner are not in this brain.** Staged waking
  (`staging.rs`) runs in the facing world with Sight and Memory; the
  mushroom learner (`mushroom.rs`) runs standalone (Q17). Nothing in the grid
  apprentice is staged.

## Shape (first cut, built)

- `src/routing.rs`: `Region` (the brain names above), `Route` (one variant
  per row above; `Route::ends` gives its two regions) and `Table` (two bit
  sets: routes listed, regions awake). A route carries when it is listed
  and both its ends are awake. `Table::today()` lists all 24 (19 at first, 21 after D83, 24 after D95), all awake;
  `without(route)` and `asleep(region)` build the rest.
- `Apprentice::routed(table)` puts an apprentice behind a table. Without
  one (the default) every route carries, so today's code path is untouched.
  Each call site in the table above asks `carries` first.
- No region reads another's internals: every call site is already a narrow
  read or a call; the table names it and does not reshape it.
- Nothing in the grid can put a region to sleep yet (no grid `Progress`),
  so "every region awake" in mark 3 is how things already are; the asleep
  path is covered by unit tests only.

### What an uncarried route delivers

| Route | Not carried |
|---|---|
| 1 View | model not updated; surprise 0 |
| 2, 10 forecasts | uniform belief (knows nothing) |
| 3 Hunger | hunger 0 |
| 4 Surprise, 5 Need | that input to the signals is 0 |
| 6 ViewToWords | told squares not checked; meanings unchanged |
| 7 Word, 8 WordToModel | the word is not stored / not given to the model |
| 9 Meaning | a told square gains no food from its word |
| 11 Values | planner skipped; every option but a cry is worth 0 (ties broken by the usual jitter) |
| 12 Needs | the cry keeps its last needs |
| 13 Cry | no cry is offered |
| 14 Slept | no sleep replay |
| 15 Fed | the model is not told of the meal |
| 16 Felt | nothing learned from the outcome; no reward sent |
| 17 Reward, 18 RewardToCry | the signals / the cries get no reward |
| 19 Tended | no bonding pulse |
| 20 Gain, 21 GainToCry | that learner learns at the plain rate (gain 1) |

## Later cards under D74 (not this one)

Each off by default, in its own PR, with its own pinned marks (D75):

- **Staged waking in the grid** (D85): built, off by default; see
  § Staged waking below.
- **Mushroom learner as a region** (D86): built, off by default; see
  § Mushroom route below.
- **Neuromod to learners** (docs/neuromod-routes, D76–D78): routes that carry the four signals into a
  learner's gain (docs/neuromod's shared rule). Built (PR #66) and on by
  default (D82).

## Marks (pinned before any judged run)

1. Unit tests: a route the table does not carry delivers what the table
   above says; a sleeping region neither sends nor receives.
   `cargo test --release --lib -- routing apprentice`
2. Table off: judged outputs byte-identical to main (smoke 101–102, then the
   PR #19 lives on 1–100, 111–210; all spent, D14/D67). Commands, on main
   and on this branch, then compare:
   - `cargo test --release --test golden -- --include-ignored` (hashes
     pinned on seed 101)
   - `cargo run --release --bin gate -- --judge --out DIR > stdout.txt`,
     then `diff` the two stdouts and `diff -r` the two DIRs.
3. Table on, `Table::today()`, every region awake: byte-identical too. This
   shows the table describes the brain as it is and changes no behaviour.
   `cargo test --release --test routing`: a mentor life and a caregiver
   life on seed 101 compared in full (`Debug` text of every step, final
   signals, cry worths) with and without the table; a table missing a route
   must differ, so the check is not vacuous.

No fresh seeds: nothing here is judged on learning. Judging an assembled
brain on learning is a later card with its own pinned marks (D12–D14) and
the next fresh block (2501+, D71).

## Results (2026-12-04, PR #64)

1. Met: unit tests pass (`routing`, `apprentice`).
2. Met: golden hashes unchanged; `gate --judge` on main 0412acd and on the
   PR head 79db500 printed the same stdout and wrote identical files (judge
   workflow run 47376783035, "mark 2 met").
3. Met: `tests/routing.rs` passes.

## Staged waking (D74 step 3, D85)

`staging::Stages` sets which regions are awake, so `asleep` comes from
the wake rule (docs/staging), not by hand. Stages, in wake order
(docs/brain § 1): (1) Sensory + Motor, (2) Prefrontal, (3) Hippocampus,
(4) Language. Body, Mentor, Neuromod and Caregiver are awake from birth.
No new regions or routes: a sleeping stage's routes deliver what § What an
uncarried route delivers says. One more thing a sleeping Prefrontal does:
it learns no volatility (a cut route 2 alone still does, from a uniform
forecast, as before).

**Gate.** One `staging::Progress` with `Rule::default()` (#1599, not
re-tuned) on the top awake stage, restarted when a stage wakes. Error and
control, measured the same way:

| Top stage | Error | Control |
|---|---|---|
| 1 Sensory + Motor | model surprise (`WorldModel::observe`) | per view square, running mean of the kind seen |
| 2 Prefrontal | reward² (valence forecast error, each felt outcome) | (felt − running mean of felt)² |
| 3 Hippocampus | model surprise | as stage 1 |
| 4 Language | none: nothing left to wake | |

Mastered or stuck wakes the next stage; noise-limited wakes nothing. The
stage update runs last in `act` (surprise) and `feel` (reward), and a stage
woken there takes effect at the start of the next `act`, so the current
action and its outcome are routed as they began.

**Switch.** `Apprentice::staged(Stages::new(rule))`; `Stages::always(rule)`
has every stage awake at step 0. `None` (default) is today's code path.
Without a table, stages gate `Table::today()`. Turning staging on by default
is a D1 change in its own PR with Nano's OK.

### Marks (pinned before any run)

Not judged on learning (D74): no fresh seeds; next fresh stays 2701+.

1. Unit tests: a sleeping stage's state stays bit-identical (valence,
   volatility, words and meanings, no sleep replay) and is not consulted;
   stages only move forward and the logs stay in step order; pure noise
   (error equal to its control) wakes nothing.
   `cargo test --release --lib -- staging apprentice`
2. Staging off: byte-identical to main, as routing mark 2 (golden hashes;
   `gate --judge` on spent 1–100, 111–210; smoke 101–102).
3. `Stages::always` behind `Table::today()` (and with no table):
   byte-identical to no staging. `cargo test --release --test routing`, the
   mentor and caregiver lives on seed 101; a staged-from-birth life must
   differ, so the check is not vacuous.

Reported, not marked: the wake log (D66 format, world `grid`) of staged
bush lives on spent seeds 101–110, `cargo run --release --bin staged_grid`.

### Results (2026-12-06, PR #68)

1. Met: unit tests pass (`staging`, `apprentice`).
2. Met: golden hashes unchanged; `gate --judge` on main f5e871c and on
   head 5866424 printed the same stdout and wrote identical files (judge
   run 47586553026, "mark 2 met").
3. Met: `tests/routing` passes (always-awake = no staging, with and
   without `Table::today()`; staged from birth differs).

Reported (same run, spent 101–110, 20,000 bush steps, staged from birth vs
always awake): all four stages woke on every seed, every wake `mastered`;
Prefrontal at 2,500–3,000, Hippocampus 5,504–6,012, Language 8,004–8,512.
Staged lives slept more and ate less: mean sleeps 113.3 vs 25.7, meals
1,300 vs 1,490. Not a mark; judging staged learning is a later card.

## Mushroom route (D74 step 4, D86)

The #1600 learner (`src/mushroom.rs`, docs/mushroom) as a region of the
grid apprentice. No new world and no cue: it reads the current 3×3 view,
one-hot per square (9 × 4 kinds = 36 features, 0/1, walls included), so it
can key on the arrangement around a square, which kind-keyed `Valence`
cannot.

- **What it judges**: eating here. It codes the view seen when `choose`
  scores `Eat`, and learns only after a tried `Eat`, from that view.
- **Reward**: the broadcast `Signals.reward` as `Neuromod::outcome` left it
  after `broadcast` (the valence forecast error for `Eat(kind)`), divided by
  `Drives::scale`, at rate `Drives::learning`, gain 1.0. A fully forecast
  meal sends 0 and changes nothing.
- **Readout**: `weight × drive` (drive in [−1, 1]) added to the `Eat`
  option's value. Not into `plan`, not into `Valence`.
- **Region**: `Region::Mushroom`, in staging stage 2 with Prefrontal.
- **Switch**: `Apprentice::mushroom(Wiring { shape, weight, seed })`;
  `None` (default) is today's code path. Defaults, not tuned: #1600's shape
  (5,000 units, 250 active, fan-in 3), weight 1.0; the caller passes
  `seed` (life seed ^ 0x6b65_6e79). `forget_values` restores a fresh
  learner.

| # | From | To | What | Not carried |
|---|---|---|---|---|
| 22 ViewToMushroom | Body | Mushroom | the view | no code, no learning, drive 0 |
| 23 RewardToMushroom | Neuromod | Mushroom | reward (forecast error; felt with `Teach::Felt`, D87) | weights unchanged |
| 24 Approach | Mushroom | Motor | approach drive for eating here | drive not added; it still learns |

`Route::ALL` is 24. Since D94 and D95 the felt-taught mushroom
(`Graft::FELT`) is on by default and `Route::TODAY` and `Table::today()`
list all 24, so a default apprentice behind today's table still lives as
one with no table. A plain arm names the mushroom off
(`Apprentice::without_mushroom`, or `Setting { mushroom: None, .. }`).

### Marks (pinned before any run)

Not judged on learning (D74): no fresh seeds; next fresh stays 2701+.

1. Unit tests, `cargo test --release --lib -- mushroom routing apprentice
   staging`: `over(.., FEATURES, ..)` equals `new`; reward 0 leaves every
   weight bit-identical; only active units change and weights stay in
   [0, 1]; it learns only after `Eat`; each of routes 22–24 cut changes only
   what its row says; `Mushroom` asleep (staged or by hand) carries none of
   22–24 and its weights stay bit-identical; weight 0 gives the same actions
   as no mushroom; `forget_values` restores the fresh learner.
2. Mushroom off: byte-identical to main 5fd9e07: golden hashes;
   `gate --judge` stdout and `--out` DIR (spent 1–100, 111–210; smoke
   101–102); `mushroom --judge` (spent 1701–1900) and `staged_grid` (spent
   101–110) stdout identical too (they cover `over` and the `STAGES`
   change). `staged_grid`'s CSV files name stage 2 `Prefrontal+Mushroom`
   now; that label is the only expected difference there.
3. Mushroom on behind `Table::today()`: byte-identical to no mushroom,
   `cargo test --release --test routing`, the mentor and caregiver lives on
   seed 101; with routes 22–24 added (or no table) the life must differ, so
   the check is not vacuous.

Reported, not marked: spent 101–110 bush lives, mushroom on (no table) vs
off: meals, sleeps, `Eat` choices the mushroom term changed, share of
weights moved. `cargo run --release --bin mushroom_grid`.

### Results (2026-12-06, PR #69)

1. Met: unit tests pass (`mushroom`, `routing`, `apprentice`, `staging`).
2. Met: golden hashes unchanged; `gate --judge` stdout and every output
   file, `mushroom --judge` and `staged_grid` stdout identical to main
   5fd9e07 on head d7d9ad2 (judge run 47597773458, "mark 2 met").
3. Met: `tests/routing` passes (behind `Table::today()` = no mushroom; with
   routes 22–24 carried, or no table, the life differs; weight 0 = none).

Reported (same run, spent 101–110, 20,000 bush steps, mushroom on with no
table vs off): the mushroom as wired starves the apprentice. Mean meals
789.5 vs 1,489.7 (−700.2, −47%), sleeps 390.7 vs 25.7 (+365.0, ~15×),
futile eats 4.8 vs 56.7 (−51.9, −92%); weights moved 7.7–11.3%. Worse on
all 10 seeds. Not a mark. Likely cause, not checked: eat slots start at
+25 (optimism), so meals and empty eats alike come out as negative
reward; the rule only depresses weights, so approach weights shared by
look-alike views fall and cannot recover, and with weight 1.0 the drive
(±1) outweighs the kind slot's eat value (≤ ~1). Shape and weight are
untuned #1600 defaults (D86).
