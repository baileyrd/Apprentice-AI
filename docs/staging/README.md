# Staged waking: wake the next region when learning flattens

Card #1599, third build card of `docs/brain` (approved D45; design D58–D61;
D44 ruling 3 for the noise check). Everything here is off by default: only
`staging::live_staged` and the `staging` bin use it, so every judged output
elsewhere is byte-identical (D1, D30). `facing.rs` changes only by making
its `Predictor` trait crate-visible and letting `score` leave the learner
with the caller.

## What is built (`src/staging.rs`)

- **In the grid** (D85, D74 step 3): `Stages` wakes the brain's regions
  in four stages behind the routing table, off by default; see
  docs/routing § Staged waking.

- **Two regions in the facing world** (D58): *sight*, a one-step predictor
  with no memory (`facing::Learner`, `Memory::None`), and *memory*, the clone
  learner of docs/hold. Sight is awake at birth. A sleeping region sees
  nothing, learns nothing and is not consulted; its weights stay
  bit-identical until it wakes. Once memory is awake, the forecast scored is
  memory's, and sight keeps learning and reporting. Drives, planning and
  language are not built, so they are not staged here.
- **One progress measure** (D59), `Progress`, for every region (and for
  curiosity, #444, when it is built). A region's error is its mean squared
  error on its own next percept, taken before it learns. The control is a
  running mean of the percept that ignores the input, on the same data.
  Normalised error `e` is region over control, over a window.
- **Flat**: every `check` steps, compare `e` over the last `window` steps
  with the `window` before; improvement under `eps` for `hold` checks in a
  row, and never before two windows.
- **Labels at flat** (D44 ruling 3): `e` ≥ 1 − `margin` is *noise-limited*
  (no better than ignoring the input); `e` ≤ `low` is *mastered*; anything
  else is *stuck*. Mastered and stuck wake the next region. **Noise-limited
  wakes nothing**, it is only logged (interim reading of Q16: the explicit
  "nothing wakes on the false signal" clause). A region wakes at most once;
  the stage never goes back.
- **The noise world** is built inside `staging.rs`: each sensing is replaced
  by a fresh random vector, so every other world is untouched.
- **Logs** (D61) for the dashboard (#1601): `wakes.csv`
  (`seed,world,region,step,reason`), `readings.csv` (error over time) and
  `flats.csv` (every flat label, including noise-limited ones).

## Tuning (disclosed, spent seeds 201–210)

Starting values from D59: `window` 1,000, `check` 500, `eps` 0.02, `hold` 2,
`margin` 0.1, `low` 0.2. Sight's normalised error when it first goes flat:

| world | what it should read | e at first flat, 10 seeds |
|---|---|---|
| turning (fully predictable) | mastered | 0.125 – 0.183 |
| matching (north and south look alike) | stuck | 0.193 – 0.315 |
| noise | noise-limited | 1.029 – 1.036 |

`eps` ∈ {0.01, 0.02, 0.05} changes only when flat is called (3,000–7,500
steps), not the labels, so it stays 0.02. `low` was the only threshold the
tuning seeds could move. The 0.2 start sat between turning's highest (0.183)
and matching's lowest (0.193) with almost no room. **Tuning rule: `low` is
the midpoint between turning's highest and matching's lowest flat error:
0.188.** Everything else is unchanged. The gap is narrow, so how well the
labels hold on fresh seeds is exactly what mark 1 measures.

## Marks (pinned before any judging run)

Lives are 20,000 steps, no ring. Judged once on 200 fresh seeds, **1501–1700**
(the next fresh block is 1701+). Raw counts and differences are reported
next to each interval.

1. **Stuck sight wakes memory.** In matching, memory wakes by step 10,000 and
   the label that woke it is *stuck*, on at least 90% of seeds. Wilson 90%
   interval: met if its lower end is ≥ 0.90, missed if its upper end is
   < 0.90.
2. **Randomness does not wake anything.** In the pure-noise world memory
   never wakes, and every flat label is *noise-limited*, on at least 90% of
   seeds. Same interval rule.
3. **No regression.** Staged against always-awake memory (memory on from step
   0), same seeds, matching: final one-ahead accuracy, staged minus always,
   paired mean with a 90% interval. Met if its lower end is ≥ −0.02, missed
   if its upper end is < −0.02.

Reported, not marked: turning (fully predictable) first-flat label and wake
step; wake steps for matching.

Unit tests: a sleeping region is untouched and unconsulted; the stage only
moves forward and the log is in order; always-awake logs memory at step 0;
pure noise wakes nothing and reads noise-limited; `Progress` calls improving,
stuck, mastered, noise-limited and too-early correctly, and needs `hold`
checks in a row.

Byte-identity with staging off, against PR #57's head (6ef1737) by `cmp`:
`facing --eprop --ring --stage walking` seeds 1–20, `facing --stage matching`
seeds 1–20, `hold --stage matching --judge` seeds 101–104, and
`tests/golden.rs`. (Only `facing.rs` is shared with the staged path.)

## Results

Judged once on 200 fresh seeds (1501–1700, now spent; the next fresh block is 1701+), with `low` 0.188 and everything else as tuned.

| Mark | Result | Verdict |
|---|---|---|
| 1. Stuck sight wakes memory by step 10,000 | 191/200 = 0.955 [0.924, 0.974] | **met** |
| 2. Pure noise wakes nothing, reads noise-limited | 200/200 = 1.000 [0.987, 1.000] | **met** |
| 3. Staged minus always-awake, final one-ahead | +0.0000 [+0.0000, +0.0000]; raw 1.000 → 1.000 | **met** |

Reported, not marked: in turning (fully predictable) sight's first flat label is mastered on 188/200 seeds; the other 12 read stuck and wake memory too, as the rule says either label wakes the next region. Memory woke on matching at steps 3,000 to 5,000 in the tuning seeds, well before the 10,000-step mark.

What this shows, and what it does not:
- **The wake rule works on the case the card names.** Sight alone goes flat with high error on the two-matching-views world and memory wakes, without being told the world has an ambiguity. On pure randomness it never wakes, and every flat label reads noise-limited.
- **Mark 3 is a ceiling result, not a comparison.** Both arms reach 1.000 one-ahead accuracy in 20,000 steps, so it cannot tell staged from always-awake. It shows that waking late costs nothing at the end of a life, not that it helps. A harder world or a shorter life would be needed to see a difference; nothing here builds one.
- **9 of the 200 matching seeds missed mark 1's "stuck" label or the step bound.** The marks absorbed that (0.955 against 0.90), so no thresholds were revisited after judging.
- **Q16 is still open.** The interim reading (noise-limited wakes nothing) is what made mark 2 non-trivial.
