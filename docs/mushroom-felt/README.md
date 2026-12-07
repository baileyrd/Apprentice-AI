# Teach the mushroom from what was felt (card #1701)

Follow-up to docs/mushroom-why (PR #70): under D86 the mushroom learns from
the valence forecast error, every eat slot starts at `optimism` 25, so every
reward it sees is negative, early futile eats cut its approach weights, and
it starves the apprentice (spent 101–110: meals 1,489.7 → 789.5, sleeps
25.7 → 390.7). Design D87 (step 1) and D88 (step 2). Mushroom stays off by
default; nothing here flips a default (D1).

**Status (2026-12-07):** on by default since D94 (Nano's OK) in its own
PR, built as D95: `Graft::FELT` is the default, and these bins' P arm
names the mushroom off.

## The candidate (one, D13)

On a tried `Eat` the mushroom learns from **felt / `Drives::scale`**: the
same `felt` the valence slot uses in `Apprentice::feel` (energy after minus
before, plus crier relief when a crier is present), at rate
`Drives::learning`, gain 1.0, no modulation. A meal sends about +0.96, a
futile eat about −0.04. Felt of exactly 0 changes nothing. It still goes
through route 23 (`RewardToMushroom`): cut, the weights stay unchanged.

**Switch, not a replacement**: `mushroom::Teach { Forecast, Felt }` as a
`teach` field on `Wiring`. `Wiring::new` keeps `Forecast`, so D86's path
stays bit for bit and `mushroom_grid` / `mushroom_why` still reproduce.

Held back: weights relaxing toward 1 (card candidate 2) is a second
mechanism; it becomes the next step only if tuning finds no candidate, with
its own marks first. Rejected: waiting for the eat slot to settle (a meal's
error stays a small negative, so avoid weights would still never move).

Open: Q21 (teaching from felt departs from docs/brain § 3's signed
prediction error). Built behind the switch, off, while Nano decides.

## Step 1: plumbing and tuning (spent seeds only)

### Marks (pinned before any run)

1. Unit tests: `Felt` sends felt / scale only after a tried `Eat`; route 23
   cut leaves the weights unchanged under both `Teach` values; `Forecast`
   equals D86 bit for bit; felt 0 leaves every weight unchanged.
2. Mushroom off: identical to main 7bb580f, as docs/routing § Mushroom
   mark 2 (golden hashes; `gate --judge` stdout and `--out` DIR;
   `mushroom --judge`; `staged_grid`).
3. With `Teach::Forecast`, `mushroom_grid` and `mushroom_why` stdout are
   identical to main 7bb580f.
4. `Felt` behind `Table::today()` equals no mushroom (`tests/routing`), and
   the life differs once routes 22–24 are carried.

Baseline: `.github/judge/run.sh` fetches `origin/main` when it runs and
prints the commit it compared against on the "mark 2 met" line; main was
7bb580f when this PR (#71) was opened. The results below name the commit the
run actually used.

### Tuning (spent 101–110, disclosed)

`mushroom_why --tune` (bush life, 20,000 steps, teaching from felt), shape
unchanged. The
only knob is `weight` ∈ {1.0, 0.5, 0.25}. A weight passes if all hold:

- mean on-arm meals ≥ the off arm's lowest seed's meals;
- mean on-arm sleeps ≤ the off arm's highest seed's sleeps;
- on every seed, some avoid weight is below 1.0 at the end of the life.

Pick the largest weight that passes. If none passes there is no candidate:
write it up, judge nothing, ask for no seeds; recovery becomes the next
step.

## Step 2: judged once (only with Nano's explicit OK)

- **Seeds**: 200 fresh, 2701–2900, judged once; smoke on spent 101–102.
  `mushroom_felt --range 2701-2900` is the only call that prints a reading
  (`judgment.csv`); any other range is a smoke run with no reading
  (`smoke.csv`). Not wired to the `judge` label until Nano approves Q21.
- **Lives**: the shared life, `life::lives_under` (as D77), which includes
  the home test. `life::Setting` gains an optional mushroom (`Teach::Felt`,
  the tuned weight, seed = life seed ^ 0x6b65_6e79); `None` is the default.
- **Arms**: M = mushroom on (no table) vs P = off, paired per seed, both on
  the head's `Drives::default()`.
- **Byte-identity for the `Setting` change** (mark 5 of D87, moved here
  because step 1 does not touch `life::Setting`): with the mushroom `None`,
  `neuromod_routes` default tuning stdout (spent 111–120, D80) is
  identical to main.
- **Reading**: D12 paired ratio (x+1)/(b+1), geometric mean, 90% interval,
  raw differences beside %.

Marks:

1. Headline: bush test sleeps ≤ −10% (D24).
2. Each ≤ +10%: bush upbringing sleeps, barren test sleeps, barren
   upbringing sleeps, `home_wrong_100`.
3. D15 hard limit: raw paired `home_wrong_100` M − P, upper end ≤ +0.25.
4. Bush test meals ≥ −10% (the damage PR #70 found).

Verdicts (as D77): all met → recommend on by default, in its own PR with
Nano's OK. Mark 3 missed → stays off. Another guard missed → stays off;
offer keep-as-experiment or delete. Headline not met, guards met → stays off
as an experiment setting, reported plainly.

Reported, not marked: a `mushroom_why`-style bush life (meals, sleeps,
eat-on-food %, mean approach and avoid weights, drive on food and on empty
views), futile eats, share of weights at 0.

Caveat for the headline: in the grid, whether eating pays depends on the
kind of square underfoot, which valence already learns, so the headline may
well come out unclear even with every guard met.

If Nano declines the seeds, step 1 ships alone, unjudged and off.

## Results

### Step 1 (2026-12-06, judge run 47661096717, head 55fbabf, baseline main 7bb580f)

1. Met: unit tests pass (`mushroom`, `routing`, `apprentice`, `staging`).
2. Met: golden hashes unchanged; `gate --judge` stdout and every output
   file, `mushroom --judge` and `staged_grid` stdout identical to main
   7bb580f ("mark 2 met").
3. Met: `mushroom_grid` and `mushroom_why` stdout identical to main
   ("mark 3 met").
4. Met: `tests/routing` passes.

Tuning (spent 101–110, 20,000 bush steps), read by the pinned rule. Off:
mean meals 1,489.7, sleeps 25.7; lowest seed meals 1,401, highest seed
sleeps 83.

| Weight | Mean meals | Mean sleeps | Avoid moved, every seed | Rule |
|---|---|---|---|---|
| 1.0 | 1,479.5 (−10.2, −0.7%) | 22.6 (−3.1) | yes | passes |
| 0.5 | 1,486.4 (−3.3, −0.2%) | 20.6 (−5.1) | yes | passes |
| 0.25 | 1,481.6 (−8.1, −0.5%) | 22.7 (−3.0) | yes | passes |

**Pick: weight 1.0** (largest that passes). For contrast, D86's forecast
teaching on the same lives: meals 789.5, sleeps 390.7. Tuning only, not a
verdict: these are 10 spent seeds.

### Step 2 (2026-12-06, judge run 47686846108, head 8ec8c1e, baseline main 7bb580f)

Judged once on fresh 2701–2900 (now spent; next fresh 2901+, D90). M =
felt teaching, weight 1.0; P = off; paired per seed, D12 90% intervals.

- Mark 5 met: `neuromod_routes` tuning stdout identical to main 7bb580f.
- Smoke on spent 101–102 ran; no reading (not the judged block).

| Mark | Typical change [90%] | Raw M − P [90%] | Verdict |
|---|---|---|---|
| 1. Bush test sleeps ≤ −10% | −22.3% [−26.4%, −18.0%] | −2.39 [−3.72, −1.06] | met |
| 2. Bush upbringing sleeps ≤ +10% | −0.9% [−3.0%, +1.2%] | −0.14 [−0.65, +0.36] | met |
| 2. Barren test sleeps ≤ +10% | −30.5% [−34.0%, −26.8%] | −1.86 [−2.13, −1.59] | met |
| 2. Barren upbringing sleeps ≤ +10% | −4.5% [−6.8%, −2.1%] | −0.84 [−1.38, −0.31] | met |
| 2. Home-test wrong (100) ≤ +10% | +0.3% [−4.5%, +5.4%] | +0.02 [−0.06, +0.10] | met |
| 3. D15 raw home-test wrong ≤ +0.25 | | +0.020 [−0.061, +0.101] | met |
| 4. Bush test meals ≥ −10% | +2.3% [−2.5%, +7.2%] | −0.28 [−2.91, +2.34] | met |

**Reading (pinned): all marks met → recommend on by default**, in its own
PR with Nano's OK (D1). This run flips nothing; a pass is not that OK (D89).

Reported, not marked:

- Barren meals +1.3% [+0.7%, +1.8%] (raw +1.90); home-test wrong at 300
  steps +3.0% (raw +0.06 [−0.02, +0.14]); barren false hopes +21.3%
  [+5.4%, +39.6%] (raw +0.66 [−0.27, +1.58]).
- **Bush futile eats ~20×** (raw +40.2 [+36.4, +44.1] per life). The felt
  trace (spent 101–110) shows why: in the first 2,000 steps it tries to eat
  on empty squares 4,573 times (vs 288 off), because a futile eat costs only
  −0.04 against a meal's +0.96. Those fade fast (406, then 112, then ~15
  per 2,000 steps), and once settled it eats on food 100% of the time
  (off: 85–93%) with drive on food ≈ +1.0. Approach weights 0.91, avoid
  0.88, none at 0. Early futile eats are the cost of the gain.
- Nano's concern (D89): these marks read one life, not retention or
  adaptation after the world changes.

Next: card #1702 adaptation check, docs/changing-world (D91, D92).
