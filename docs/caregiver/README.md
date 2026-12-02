# Caregiver: needs, the cry, and the mentor as caregiver

Card #1598, the second build card of `docs/brain` (approved D45; design
D50–D55; D44 ruling 1 allows only a needs-only caregiver). It is off
everywhere by default: only `caregiver::raise` and the `caregiver` bin use
it, so every judged output elsewhere is byte-identical (D1, D30).

## What is built

- **Needs** (`body::Needs`, D44 ruling 2: reuse, no second set).
  - Hunger is energy below the setpoint (80).
  - Discomfort is a lingering level: +0.5 on `Hurt`, +0.1 on `Bumped`, ×0.95 a step.
  - Distress, Nano's "holy terror cry" (D53), rises 0.15 for each cry before help comes. It decays ×0.99 a step and is **not** reset by relief.
  - The harness sends them through the new `Agent::sense`. Agents that ignore it are unchanged.
- **The cry** (`Action::Cry(v)`, two innate variants, D50). It costs basal only, like resting (see "Changes before judging"). How loud it is comes from the body: the larger of need and distress.
- **The caregiver** (`caregiver.rs`, D51). It hears only that a cry came and its variant, never the cause.
  - It comes after a delay drawn evenly from 5–15 steps, from its own random stream, so the world's stream is untouched.
  - It feeds (+30 energy) or soothes (discomfort to 0). A remedy counts as having worked if no cry follows within 5 steps.
  - The **attentive** caregiver picks the remedy with the best tally for that variant (ties at random).
  - Controls: **ignoring** never comes. **Blind** comes but picks a remedy at random, deaf to the variant.
  - Tending sends a bonding pulse (`Signals.bonding` 1.0, ×0.9 a step).
- **Learning that a cry brings help** (D52). Nothing about help is built in.
  - The value of crying is an innate urge (urge × loudness, the same in every arm) plus each variant's learned worth, which is 0 at birth.
  - Worth moves by the shared rule (`neuromod::learn`) along each variant's own eligibility trace (1 on a cry, ×0.9 a step). The signal is the reward signal: felt energy change, plus 10 × discomfort relieved, minus forecast. Late help still reaches the cry that called it.

Disclosed differences from the D50–D51 text:
- The cry's extra cost is zero: it costs what resting costs (see "Changes before judging").
- `Outcome` gets no `tended` field, and the plug wire protocol is unchanged. The harness calls `Agent::tended` instead, so foreign agents cannot cry yet. That is a follow-up if wanted.

## Measures (last quarter of each 4,000-step bush-world life)

- **Needy cries:** cries on steps whose need (larger of hunger and discomfort) is above 0.3.
- **Bits:** mutual information between which need is larger (hunger or discomfort) and the cry variant, over the cries.
- **Reported, not marked:** cry rate on needy steps, wait from the first cry of a spell to a remedy, sleeps, feeds, mean energy.

## Tuning (disclosed, spent seeds 101–110)

The urge weight is the only tuned number. Candidates are {0.25, 0.5, 1, 2}. The rule picks the one whose **ignoring** arm has a needy-step cry rate closest to 0.2: a fresh brain cries sometimes but not always. The rule reads only the control, never the effect being judged. If none falls in 0.05–0.5, take 0.5 and say so.

## Changes before judging (disclosed)

Tuning on 101–110 first showed crying dying out. With the cry costing basal + `move_cost` (2 a step), each cry was charged at once while help came 5–15 steps later and counted for less. The ignoring arm's last-quarter cry rate was 0.000 for every urge, and under the fallback urge 0.5 the attentive arm cried in the last quarter on only 1 of 10 seeds.

Nano chose (decision card, 2026-12-02): make crying cost what resting costs (basal only). The marks, seeds and tuning rule are unchanged. A cry still uses up the step and basal energy, so failure still costs time and energy and never existence (D3). Retuned on 101–110 with the pinned rule:

| urge | attentive rate | ignoring rate | blind rate |
|---|---|---|---|
| 0.25 | 0.100 | 0.000 | 0.200 |
| 0.5 | 0.400 | 0.002 | 0.226 |
| 1 | 0.600 | 0.000 | 0.683 |
| 2 | 0.700 | 0.000 | 1.000 |

No ignoring rate falls in 0.05–0.5, so the fallback applies: urge 0.5. Bits are 0.000 in every arm on these seeds.

## Marks (pinned before any run)

Judged once on 200 fresh seeds, 901–1000 and 1401–1500 (D55), paired seed by seed, with 90% intervals (`apprentice::judge`). Raw numbers are reported next to each change.

1. **Cry brings help is learned.** Needy cries, attentive vs ignoring, as the paired typical change (D12). Met if the interval's lower end is above 0, missed if its upper end is below 0.
2. **Cries come to say which need.** Bits, attentive minus blind, as a paired mean. Met if the lower end is above 0, missed if the upper end is below 0.

Unit tests come first:
- a cry escalates into distress;
- distress outlasts relief;
- the caregiver comes after the delay;
- a feed shows in what the apprentice feels;
- a fresh brain's cry worth is 0;
- an unanswered life still only sleeps, never dies (D3).

Byte-identity with the caregiver off: `tests/golden.rs`, plus `home` and the e-prop bins on spent seeds, against PR #57's head.

## Disclosed: mark 1 counts, not rates

D55 words mark 1 as the needy-step cry *rate* with a paired ratio. The pinned
text above and `judge` use the needy-step cry *count* (rate × needy steps) with
the paired typical change, which is the same test (lower end above 0 is a ratio
above 1). Counts were used because the ignoring arm's rate is about 0, which
makes a smoothed ratio of rates degenerate. The rates are in the table below
(attentive 0.251, ignoring 0.000). Nothing was rerun. Only the count criterion was
analysed, so the pinned rate criterion (D55) is reported as not evaluated, and
the historical counts and rates are kept side by side.

## Results

Judged once, on 200 fresh seeds (901–1000 and 1401–1500), urge 0.5, 4,000 bush-world steps a life. Those seeds are now spent; the next fresh block is 1501+.

| Mark | Result | Verdict |
|---|---|---|
| 1a. Needy-step cry **count**, attentive vs ignoring (the analysis run) | typical change +0.922 [+0.631, +1.265]; raw mean 0.2 -> 20.0 (+19.9) | count criterion met |
| 1b. Needy-step cry **rate**, paired ratio (what D55 pins) | not run; raw means 0.251 vs 0.000 reported only | **not evaluated**: D55's criterion is not claimed met |
| 2. Bits, attentive minus blind | −0.0002 [−0.0004, +0.0000]; raw 0.0002 -> 0.0000 | **unclear** (lower end not above 0; upper end rounds to 0.0000) |

Last-quarter means (200 seeds):

| Arm | needy-step cry rate | bits | wait for help (steps) | sleeps | feeds | mean energy |
|---|---|---|---|---|---|---|
| Attentive | 0.251 | 0.000 | 10.0 | 0.4 | 35.2 | 73.8 |
| Ignoring | 0.000 | 0.000 | – | 1.0 | 0.0 | 49.4 |
| Blind | 0.293 | 0.000 | 10.1 | 0.8 | 14.0 | 57.8 |

What it shows:
- **On the count measure, a fresh brain learns that crying brings help (the pinned rate criterion was not evaluated).** With help it cries on about a quarter of needy steps by the end of life, 20 cries more than when no one comes, and its energy is about 24 higher with fewer sleeps. Nothing about help was built in; the urge to cry is the same in every arm.
- **This experiment did not establish that cries say which need.** Bits are about 0 in every arm (descriptive), and the interval crosses 0, so the result is inconclusive, not a measured absence. The variant barely varies and discomfort is rarely the larger need, so there is little to tell apart. Mark 2 is not met; this is a finding, not something to tune after judging.
- **The blind caregiver cries about as often as the attentive one** (0.293 against 0.251). Telling cries apart is therefore not what keeps the crying going; the delay and the feed are.

**Byte-identity with the caregiver off:** met. Against PR #57's head (6ef1737), `cmp` shows the same output for `home` seeds 1–20 (stdout and CSV), `facing --eprop --ring --stage walking` seeds 1–20 and `hold --stage walking --judge` seeds 101–102. `tests/golden.rs` passes.

Open for a follow-up card (nothing here builds it): a second kind of need that is often the larger one, so that variants have something to say.
