# Neuromodulators: four broadcast signals and the shared rule

Card #1597, first build card of `docs/brain` (approved D45; layout D46, rule
D47, judging D48). Plumbing only: the apprentice computes the four signals
every step and exposes them read-only. **No learner reads them yet**, so
every judged output stays byte-identical (D30). The first card that lets a
signal change learning (#1598 caregiver or #1600 fast learner) pins its own
marks and takes the next fresh seed block (901–1000, then 1401+).

Names follow D19: "dopamine" and the rest label a signal's role in the
engine, not a feeling.

## The signals (`src/neuromod.rs`, `Signals`)

| Signal | Label | Fires when | Source (D44 ruling 2: reuse, no second set) |
|---|---|---|---|
| `reward` | dopamine | an outcome differs from its forecast; signed | the valence delta rule's error `felt − slot`, taken before the update in `Apprentice::feel`. Worse than forecast is negative; a fully forecast meal is 0. Lasts one step |
| `alarm` | noradrenaline | surprise rises above its usual level | `surprise` (the model's prediction error) minus a slow running mean of itself, floored at 0 |
| `bonding` | oxytocin | the caregiver is present and responding | nothing yet: always 0 until #1598 adds the caregiver |
| `stress` | cortisol | a need stays unmet | a leaky integrator of hunger (`Drives::setpoint` against energy): rises slowly while hungry, decays more slowly after relief |

Constants (disclosed, not tuned; no run picked them):

| Constant | Value | Meaning |
|---|---|---|
| `ALARM_RATE` | 0.01 | how fast the usual level of surprise follows surprise (~100 steps) |
| `STRESS_RISE` | 0.02 | how fast stress climbs toward hunger (~50 steps) |
| `STRESS_FALL` | 0.005 | how fast stress falls toward lower hunger (~200 steps) |

The card says reward fires when "a need is met". The fact-check (docs/brain
§ 3) says reward is a signed prediction error; the doc wins and Q13 records
the difference. A met need that was fully expected gives no reward.

`forget_values` resets the signals with the other learned values, as at
birth.

## The shared rule (`neuromod::trace`, `neuromod::learn`)

A three-factor rule: a weight moves by
`rate × gain × learning signal × eligibility trace`, where the trace keeps
each weight's own recent presynaptic activity (`e ← keep·e + input`) and the
gain comes from the broadcast signals. It is local: each weight reads only
its own trace, its unit's learning signal and the broadcast gain. No
backprop (D2).

`Signals::gain(sensitivity)` is `1 + Σ sensitivityᵢ · signalᵢ`. With every
signal silent the gain is exactly 1.0, so learning is the plain rule, not
switched off (D47). The grid apprentice's valence learning hears alarm and
stress by default (`Modulation::TUNED`, docs/neuromod-routes, D82).

`eprop.rs` now updates its traces and weights through these two functions
("reused, not rewritten", docs/brain § 4). `Eprop::advance` is
`advance_modulated` at gain 1.0, and its float operations are unchanged in
order, so its outputs are bit-for-bit the same.

## Marks (pinned before any run, D48)

No verdict is drawn and no fresh seeds are spent.

1. **Triggers.** One unit test per signal: reward is the signed forecast
   error (positive, negative, zero when forecast) and lasts one step; alarm
   fires on surprise above its usual level and is 0 at or below it; bonding
   stays 0; stress follows hunger.
2. **Slow stress.** Stress takes more steps to fall back than to rise by
   the same amount (tested).
3. **Silence is neutral.** With all signals silent the gain is exactly 1.0,
   and e-prop at that gain is identical to plain e-prop (tested, `==` on
   the whole network).
4. **Byte-identical.** `tests/golden.rs` (seed 101) passes unchanged, and the
   e-prop and apprentice bins print the same bytes on main and on this branch
   on spent seeds (smoke 101–102, then 1–700 where the bin runs that range in
   reasonable time). Results below.

## Results

All four marks met.

1. **Triggers:** met. `neuromod::tests` covers reward (signed, one step),
   alarm (above its usual level only), bonding (silent) and stress (follows
   need). The `apprentice` tests check that reward equals the valence forecast
   error (forecast 25, felt +24: reward −1), that a hungry first step raises
   stress and alarm, and that forgetting resets the signals.
2. **Slow stress:** met. Moving 0.4 takes 26 steps up and 102 down
   (`stress_falls_slower_than_it_rises`).
3. **Silence is neutral:** met. Silent gain is exactly 1.0, and 500 steps
   of `advance_modulated` at that gain equal `advance` on the whole network
   (`silent_signals_leave_learning_unchanged`). An apprentice whose signals
   are set loud before every step (bonding and stress survive to the
   decision) makes the same 200 choices and ends with the same valence
   (`signals_change_no_choice_and_no_learning`; it fails if choice reads
   bonding, checked by mutation).
4. **Byte-identical:** met. These were compared against main 41446a4 with
   `cmp`:
   - `tests/golden.rs` (seed 101) passes unchanged.
   - `home`, seeds 1–40: stdout and `home.csv`.
   - `facing --eprop --ring --stage walking`, seeds 1–20.
   - `hold --stage walking --judge`, seeds 101–102 (clones and gated e-prop).

   `home` takes about 15 s a seed, so it ran on 1–40, not 1–700.
