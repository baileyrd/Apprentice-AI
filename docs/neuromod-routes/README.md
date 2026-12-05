# Neuromod routes: the broadcast signals reach two learners

Step of D74 (Nano's pick, 2026-12-04: "Neuromod routes"), designed in
D76–D78. The four signals of docs/neuromod have been computed every step
and read by nothing. This card routes them into two learners of the grid
apprentice as a learning-rate gain (the shared rule's `gain`, D47). Built
off by default (PR #66); **on by default since D82** (Nano's OK,
2026-12-04), with the judged values `Modulation::TUNED`, in its own PR
(D1, D83). Local only (D2).

## What hears what (D76)

| Learner | Update | Hears | Route (docs/routing) |
|---|---|---|---|
| Valence (`Apprentice::feel`) | `slot += rate × gain × reward` | alarm, stress | 20 `Gain`, Neuromod → Prefrontal |
| Cry worth (`Crier::learn`) | `neuromod::learn(worth, rate, gain, −reward, trace)` | bonding, stress | 21 `GainToCry`, Neuromod → Caregiver |

- **Reward is not a gain.** Its sensitivity is 0 on both: reward is already
  each learner's learning signal (routes 17, 18). As a gain it would
  multiply its own error and could flip the update's sign.
- **Gain** = `Signals::gain(&Sensitivity)`, floored at 0 at the call site
  (`Signals::gain` itself is unchanged, so e-prop stays byte-identical).
- **When it is read:** `Signals` as they stand when the update runs: after
  this step's `sense`, before this outcome's reward is sent. So alarm is
  this step's surprise above its usual level, stress this step's slow
  hunger trace, bonding the caregiver's pulse as it has faded so far.
- **Switch:** `Drives::modulation: Option<Modulation>`, `None` by default
  (gain a literal 1.0, today's path). Routes 20 and 21 are new and not in
  `Table::today()`, which stays today's brain (D75 mark 3). Not carried, or
  Neuromod asleep: gain 1.0.
- Stress as a learning gain is not one of Nano's stated roles for it (he
  said stress escalates the cry); tuning may pick 0 (Q19).
- Later under D74: lexicon, volatility and world model gains.

## Marks (pinned before any run; D76–D78)

Candidate M = `Drives::modulation: Some(Modulation { valence, cry })` with
the tuned sensitivities; P = `modulation: None` (today's default).

### Tuning (before judging)

**Re-pinned 2026-12-04 (Nano, Q20 → D80), before the second tuning run.**
The first run (101–110, results below) found no candidate because the home
guard, a ratio on P's near-zero mean (0.10), allowed no extra wrong answer.
The second run uses spent seeds this card has not looked at, **111–120**,
and the valence home guard becomes **raw mean `home_wrong_100` M − P ≤
+0.25** (D15's scale). Everything else below is unchanged. The text that
follows is as first pinned (4d70d15), with these two changes applying.


One signal at a time, the others 0, each from {0, 0.25, 1, 4}:

- valence alarm, valence stress (shared life, `life::lives_under`): the
  value with the lowest mean bush test sleeps among those whose mean bush
  upbringing sleeps are ≤ 1.10 × P's and whose mean `home_wrong_100` is
  ≤ P's + 0.25 (re-pinned; first run: ≤ 1.10 × P's).
- cry bonding, cry stress (caregiver life, attentive arm, urge 0.5, 4,000
  bush steps): the value with the highest mean last-quarter needy-step cry
  count among those whose mean (sleeps + 1) is ≤ 1.10 × P's.
- Ties go to the smaller value. M = the four picks together; smoke on
  101–102. Seeds: 111–120 (re-pinned; first run: 101–110). If all four picks are 0 there is no candidate: nothing is
  judged, no fresh seeds are spent, and the result is written up.

### Plumbing (spent seeds, no verdict)

- U1. Unit tests: with `Gain`/`GainToCry` not carried, or Neuromod asleep,
  the gain is exactly 1.0; with signals silent the update is the plain one,
  bit for bit; the gain is never below 0.
- U2. `modulation: None`: byte-identical to main (golden hashes;
  `gate --judge` on 1–100, 111–210 as docs/routing mark 2; caregiver bin on
  101–102).
- U3. `Some` with every sensitivity 0, and `Some(M)` behind
  `Table::today()`: byte-identical too.

### Judged (once, 200 fresh seeds 2501–2700, both lives on the same seeds)

M vs P paired per seed, D12: ratio (x+1)/(b+1), geometric mean, 90%
interval, raw differences beside %; verdicts by `Interval::at_most` /
`at_least`.

Shared life:

1. Headline: bush test sleeps, typical change ≤ −10% (D24).
2. Each ≤ +10%: bush upbringing sleeps, barren test sleeps, barren
   upbringing sleeps, home-test wrong at 100 steps.
3. D15 hard limit: raw paired `home_wrong_100` (wrong answers per home
   test) M − P, upper end of 90% ≤ +0.25.

Caregiver life (attentive arm, urge 0.5):

4. Headline: last-quarter needy-step cry count, typical change ≥ +10%.
5. Last-quarter sleeps ≤ +10%.

Reported only: meals, barren false hopes (D23), home at 300 steps,
whole-life cries, wait for help, bits, energy, the ignoring arm M vs P,
mean gain per learner.

### Reading

- 2, 3 and 5 all met, and 1 or 4 met → recommend M on by default, in its
  own PR with Nano's OK (D1), naming which headline was met.
- 3 missed → stays off (D15 is a hard limit, D69).
- Any other guard missed → stays off; offer Nano keep-off-as-experiment or
  delete (own PR, D1).
- No headline met and nothing missed → stays off as an experiment setting,
  reported plainly.
- The run flips and deletes nothing. Any re-run needs fresh seeds (2701+)
  and Nano's OK.

Bin: `src/bin/neuromod_routes.rs`, tuning by default;
`cargo run --release --bin neuromod_routes -- --judge --range 2501-2700`.

## Results (2026-12-04)

### Tuning: no candidate

Judge run 47403876034 (`neuromod_routes`, seeds 101–110). Means per seed:

| Shared life | bush test sleeps | bush upbringing sleeps | home wrong (100) | guards |
|---|---|---|---|---|
| P | 6.20 | 25.80 | 0.10 | |
| valence alarm 0.25 | 6.70 | 23.70 | 0.20 | fail (home) |
| valence alarm 1 | 5.60 | 24.70 | 0.50 | fail (home) |
| valence alarm 4 | 5.50 | 22.40 | 0.50 | fail (home) |
| valence stress 0.25 | 5.10 | 24.10 | 0.30 | fail (home) |
| valence stress 1 | 5.50 | 23.60 | 0.40 | fail (home) |
| valence stress 4 | 6.10 | 23.00 | 0.80 | fail (home) |

| Caregiver life (attentive) | needy-step cries | sleeps + 1 | guard |
|---|---|---|---|
| P | 5.10 | 1.40 | |
| cry bonding 0.25 | 0.00 | 1.90 | fail |
| cry bonding 1 | 51.70 | 2.20 | fail |
| cry bonding 4 | 0.00 | 1.80 | fail |
| cry stress 0.25 | 2.90 | 1.30 | ok (fewer cries) |
| cry stress 1 | 4.20 | 1.70 | fail |
| cry stress 4 | 0.00 | 1.60 | fail |

All four picks are 0, so by the pinned rule there is no candidate: nothing
is judged and seeds 2501–2700 stay unspent. The routes stay off.

What it shows, on 10 tuning seeds only (no verdict):

- Every valence candidate failed on the home guard. P's mean is 0.10
  (one wrong answer in 10 seeds), so "≤ 1.10 × P" allowed no extra wrong
  answer at all; the D15 limit, by contrast, is raw +0.25 per test.
  Upbringing sleeps fell for every candidate (25.8 → 22.4–24.7).
- Bonding swings cry learning hard: at 1 the apprentice cried on needy
  steps ten times as often (5.1 → 51.7) but slept once more on average; at
  0.25 and 4 it stopped crying when needy.

### Second tuning (D80): candidate M

Judge run 47410274524 (`neuromod_routes`, seeds 111–120, home guard raw
+0.25). Means per seed:

| Shared life | bush test sleeps | bush upbringing sleeps | home wrong (100) | guards |
|---|---|---|---|---|
| P | 6.90 | 25.60 | 0.40 | |
| valence alarm 0.25 | 6.00 | 24.70 | 0.20 | ok |
| valence alarm 1 | **5.70** | 25.90 | 0.50 | ok |
| valence alarm 4 | 7.10 | 25.90 | 0.40 | ok |
| valence stress 0.25 | **5.40** | 26.60 | 0.30 | ok |
| valence stress 1 | 6.00 | 27.90 | 0.50 | ok |
| valence stress 4 | 7.10 | 27.20 | 0.20 | ok |

| Caregiver life (attentive) | needy-step cries | sleeps + 1 | guard |
|---|---|---|---|
| P | 7.70 | 1.00 | |
| cry bonding 0.25 | 0.00 | 3.10 | fail |
| cry bonding 1 | 0.10 | 3.50 | fail |
| cry bonding 4 | 0.00 | 3.40 | fail |
| cry stress 0.25 | 2.10 | 1.00 | ok (fewer cries) |
| cry stress 1 | 2.70 | 3.40 | fail |
| cry stress 4 | 3.50 | 3.20 | fail |

Picks: valence alarm 1, valence stress 0.25, cry bonding 0, cry stress 0.
So M = valence {alarm 1, stress 0.25}, cry worth unmodulated (`TUNED`).
Stress as a valence gain is in M; Q19 (not a role Nano named for stress)
stays open. Smoke on 101–102 ran clean (no verdict drawn).

### Judged (once, seeds 2501–2700): a headline and every guard met

Judge run 47414665037 (head f614dbe). M = valence {alarm 1, stress 0.25},
cry worth unmodulated, against P, paired per seed, D12.

| Mark | Typical change [90%] | Raw M − P [90%] | Verdict |
|---|---|---|---|
| 1. bush test sleeps ≤ −10% (headline) | −2% [−6%, +2%] | −0.71 [−1.79, +0.36] | missed |
| 2. bush upbringing sleeps ≤ +10% | +0% [−1%, +2%] | +0.08 [−0.39, +0.55] | met |
| 2. barren test sleeps ≤ +10% | −2% [−6%, +3%] | −0.04 [−0.38, +0.29] | met |
| 2. barren upbringing sleeps ≤ +10% | −2% [−4%, +0%] | −0.43 [−1.04, +0.17] | met |
| 2. home-test wrong (100) ≤ +10% | −3% [−8%, +2%] | −0.04 [−0.13, +0.04] | met |
| 3. D15: raw home wrong, upper ≤ +0.25 | | −0.045 [−0.128, +0.038] | met |
| 4. caregiver needy-step cries ≥ +10% (headline) | **+43% [+13%, +82%]** | −6.70 [−23.17, +9.77] | met |
| 5. caregiver sleeps ≤ +10% | −5% [−11%, +1%] | −0.16 [−0.34, +0.02] | met |

Reading (pinned): 2, 3 and 5 met and headline 4 met → recommend M on by
default, in its own PR with Nano's OK (D1). This run flips nothing.

Read with care: headline 4's typical change and its raw mean disagree in
sign. Most seeds never cry when needy (P: 144 of 200 at zero; M: 112). M
gets more seeds crying for help (76 seeds up, 39 down, 85 equal), which
the paired ratio counts; the raw mean falls because of four seeds where P
cried 600–900 times on needy steps and M did not, against two the other
way. In the shared life M is a small, unclear improvement (bush test
sleeps −2%), not the −10% asked.

Reported only: bush meals +2%; barren false hopes ±0; home at 300 steps
−3%; attentive whole-life cries 2,417 → 2,955 and caregiver meals
34.6 → 38.8, mean energy 73.5 → 77.5; ignoring arm needy-step cries −5%
[−13%, +3%]; wait for help 9.97 → 9.98. Mean gain per learner was not
logged (the pinned list named it; left out to keep the apprentice free of
reporting state).

Seeds 2501–2700 are now spent; next fresh 2701+.

### Plumbing

- U1: met (unit tests in `apprentice`, `routing`).
- U3: met (`tests/routing.rs`).
- U2: met. Golden hashes unchanged; `gate --judge` on main 7b924c9 and on
  051499f printed the same stdout and wrote identical files (judge workflow
  run 47409907643, "U2 met").

## On by default (D82, PR #67)

`Drives::default().modulation` is `Modulation::TUNED`, and `Table::today()`
carries routes 20 and 21. Reproduction only, no new verdict: `neuromod_routes
--judge --range 2501-2700` at the flip (e892c9b, judge run 47442398490)
printed the same marks and wrote the same CSV as the judged run 47414665037
(only cargo's build lines differ). P stays explicitly `modulation: None`.
