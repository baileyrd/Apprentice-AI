# Brain: the apprentice as a network of regions

**Status: proposal, docs only. Approved by Nano 2026-12-01 (voice) with four
rulings (below); no code, default flips or new worlds.** Build cards (#1597
neuromodulators, #1598 caregiver, #1599 staged waking, #1600 fast learner,
#1601 3D dashboard) each need their own approval. Board card: #1596.

Nano's thesis (2026-11-20): an LLM is only the language region of a brain.
What exists here is a few parts that emulate one. Build the engine first
(structure, no content); all content arrives through learning.

Names follow D19: "dopamine", "cortisol" and the rest are labels for a signal's
role in the engine, not claims that the apprentice feels anything.

## Term to module

| Brain term | Role here | Exists today | New |
|---|---|---|---|
| Sensory cortex | views to concepts | `model.rs`, `patterns.rs`, `network.rs` | none |
| Motor region | action choice | `apprentice.rs` planner, `Action` | none |
| Hippocampus | episodes, maps, sleep replay | `memory.rs` (diary, maps, gate, sleep) | none |
| Heading ring | innate compass (D27) | `facing.rs` ring | none; stays built in |
| Prefrontal | plans, drives | `Drives`, `apprentice.rs:95` | none |
| Language region | words attach to learned concepts | `mentor.rs` words, `Said`/`Voice` (`body.rs`) | frozen LLM behind `Agent` (`agent.rs`, `plug.rs`) |
| White matter, thalamus | wiring and gating between regions | the `Agent` port and `Memory` gate; `routing.rs` table (docs/routing, D74) | one explicit routing table |
| Neuromodulators | broadcast learning signals | `surprise`, valence deltas, `Outcome` | four named signals |
| Shared rule | local update gated by a signal | `eprop.rs` (traces, broadcast signal) | reused, not rewritten |
| Caregiver | answers needs | mentor "hints when stuck" (`mentor.rs`) | minimal needs-only caregiver |

## 1. Regions from day one, switched on in stages

The whole structure exists at birth as an empty engine. A stage gate decides
which regions learn. Order: senses and actions, then drives, then memory and
planning, language last.

Waking rule (Nano 2026-11-20): each region predicts its own next input; the
next region wakes when the one beneath stops improving, mastered (low, steady
error) or stuck (high, flat error).

**Ruling 3: noise check.** Pure randomness looks stuck forever. A region
counts as *stuck* only if its error beats a base-rate control (a predictor
that ignores the input) on the same data. Otherwise it is *noise-limited*:
it is treated as mastered at its floor, and nothing wakes on the false
signal. "Language last" and "wake on plateau" are design choices, not claims
about how brains develop.

## 2. White matter and thalamus

Regions talk only through one routing table: who may send what to whom, and
which stage must be awake. Today the routes are implicit in
`apprentice.rs`; the table makes them explicit and testable. No region reads
another's internals.

## 3. Four broadcast signals

| Signal | Label | Means | Today |
|---|---|---|---|
| reward | dopamine | better or worse than expected | valence delta rule (`Drives::learning`) |
| alarm | noradrenaline | big surprise, attend | `surprise` = prediction error (D19) |
| bonding | oxytocin | caregiver close and responding | none |
| stress | cortisol | slow build while a need is unmet | none; hunger is instant |

Corrections from the 2026-11-22 fact-check:
- Reward is a **signed prediction error**, not "good". Worse than expected is
  negative.
- Stress builds slowly and fades slowly. It is too slow to escalate a cry by
  itself, so the cry's escalation needs its own faster path (#1598).

## 4. The shared rule

A connection changes when both ends are active and a signal says it mattered.
Local only (D2): no backprop as the main learner. It is a three-factor rule
and needs an **eligibility trace**, so a delayed signal (the caregiver's
response) reaches the connections that caused it. `eprop.rs` already keeps
traces and broadcasts a learning signal; the proposal reuses that shape. The
trace length must cover the caregiver's delay.

## 5. The caregiver loop

Needs, a cry, and a mentor acting as caregiver, imperfect on purpose (delay;
it must work out which cry means what).

**Ruling 1: narrow exception to D4.** D4 parks mentor and peer work until
basic learning is established. Nano allows a minimal caregiver from day one
that **only answers needs** (no naming, foretelling or teaching). The full
mentor stays parked under D4.

**Ruling 2: needs reuse existing mechanics.** Hunger is `Drives::hunger`
(energy against `setpoint`). A second need, discomfort, comes from existing
`Outcome` events (hurt, bump). No second energy system. D3 holds: failure
costs time and energy, never existence.

Corrections from the fact-check:
- Crying is innate and does not encode its cause. The cry carries need-level
  only; the caregiver infers the cause from context and may guess wrong.
- Mentor words stay learned (D18): the cry is not a word with built-in
  meaning.

## 6. The LLM as a frozen language region

The LLM sits on the agent port (`plug.rs`) as the language region only. It is
frozen. Words attach to concepts the other regions learned first. It is never
told which world it is in (D16).

## Fast learner (#1600)

**Ruling 4: blocked until the gap is shown.** The apprentice already learns
value: `valence` and `volatility` by delta rule (`apprentice.rs`, `Drives`).
#1600 starts only after a write-up shows a case that rule cannot learn.
Fact-check note: fly reward learning mostly **depresses** synapses in
valence-specific compartments, so the design should not assume strengthening.

## Agrees with, departs from recorded decisions

| Decision | Position |
|---|---|
| D2 local learning only | agrees: shared rule is local; backprop baseline only |
| D3 failure never fatal | agrees: stress and needs cost time and energy |
| D4 mentor parked | **narrow departure**, Nano ruling 1; full mentor stays parked |
| D7, D8 learn concepts, built-ins fine for now | agrees: structure built in, content learned |
| D16 never tell the world | agrees |
| D18 pointing is a learned word | agrees: cry has no built-in meaning |
| D19 honest naming | agrees: brain terms are role labels |
| D27 innate heading ring | agrees: compass stays built in |
| D28 hand-coded apprentice is the benchmark | agrees: a learned brain must match it |
| D1 flips and deletions need Nano | agrees: nothing here flips a default |

## Needs Nano's sign-off

- Ruling 1 narrows D4; recorded as D44 in `docs/handoff/DECISIONS.md`
  (D4 itself is not edited).
- Each build card (#1597-#1601) before it starts.
- Whether the 3D / six-degrees-of-freedom world is wanted: open, not in scope.
- Q11 (non-local main learner) is unaffected and still his alone (D35).

## Not in this proposal

Code, default flips, new worlds, seed use. Judging follows D12-D14 and
`docs/judging` when a build card produces a result.
