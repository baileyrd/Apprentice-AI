# Hippocampus occupant: clone learner in the grid apprentice

Card #1185. Design D176 (the clone learner becomes a second occupant of
`routing::Region::Hippocampus`, beside the believed map, not instead of it).
Code: `src/hippo.rs`, `Apprentice::hippocampus(..)`, `cargo run --release --bin hippo`.
Off by default; nothing here flips a default (D1, D30).

## Step 1 (this PR): watch and report

The clone learner (`clones.rs`, D40 settings: clones 16, recruit 5, persist 1,
jitter 0.001, untouched) sees the 3x3 view one-hot (36 features), learns
the next view from view + motor over the apprentice's own life, and forecasts
it before it is sensed. Its forecast is scored beside the believed map's on
the same steps and never reaches behaviour. A sleep (respawn) is a jump: no
motor links the two views, so the belief restarts and nothing is learned
across it (`Clones::cut`, additive to `clones.rs`: `restart` plus dropping
the pending view-change credit, so none crosses the jump; found in review).
A cry counts as a rest.

Score: wrong cells of nine, each side a hard guess (the clones' top view's
prototype; the map's most likely kind at `offset + delta`, read *before* the
map learns the new view; a never-sighted square counts as a guess of
`Empty`, and is also tallied apart). For hard guesses squared error on the
one-hot is exactly 2 × wrong cells, so D176's "mean squared over 36 features"
and this count say the same thing; the count is easier to read.

Note the asymmetry: the map is handed the apprentice's dead-reckoned
position; the clones get only view and motor.

## Marks (pinned before any run; D176)

- **H1** behaviour on vs off identical: sleeps, meals, false hopes, futile
  eats (`tests/hippo.rs`, and per seed in `bin hippo`). Hard.
- **H2** home test unchanged: with nothing fed back, the apprentice's
  steps are H1-identical, so the home test is identical by construction
  (limit +0.25 stays for step 2).
- **H3** next-view error, clones vs map, paired per seed, first and last
  1,000 of a 6,000-step bush life, D12 90% interval. Reported only.
- **H4** H3 after a mid-life change (D92) and after the carry harness
  (D114). Reported only. **Not built in this PR**: it needs the changed-world
  harness wired to this observer; it goes in the next PR before step 2.

## Results (spent seeds 1–200, 6,000-step bush lives)

Run: `hippo --from 1 --seeds 200`. H1 held on all 200 seeds.

| window | wrong cells, map | wrong cells, clones | clones vs map |
|---|---|---|---|
| first 1,000 steps | 124.7 | 1,583.8 | +1,180% [+1,136%, +1,225%], raw +1,459 [+1,430, +1,489] |
| last 1,000 steps | 10.7 | 1,230.0 | +22,495% [+19,492%, +25,958%], raw +1,219 [+1,201, +1,238] |

Never-sighted cells, first 1,000 steps: 186.4 per life; the map (guessing
Empty) is wrong on 76.9, the clones on 64.2 (−17%, not judged). Late there
are almost none (1.6).

Reading (reported, no verdict; D151 says a miss means fix, not drop):

- As a **next-view predictor in a fixed 12x12 world the clones lose badly**
  to the map, as the network slice found for any learner (docs/network): the
  map holds the place, and by 6,000 steps it has sighted nearly every square.
  The clones wrong ~1.2 of 9 cells late is slow learning, not a bug: views
  number in the hundreds and each (view, motor) row is learned from few
  visits. Recruit 5 versus 1 changes the late figure (3 seeds: 1.2 → 0.4
  wrong cells/step; exploratory, not a pinned row, learner left at D40).
- The hint worth following is on **never-sighted squares** (−17% vs guessing
  Empty), which is where step 2 (clone forecast as the prior for unseen
  squares) pays or doesn't. Step 2 pins its own marks in its own PR first.
- Open before step 2: whether recruit should differ for exact one-hot
  percepts (a disclosed tuning row on spent seeds, D110 precedent: the
  judged learner is not retuned silently), and H4.

## Step 2: the clone forecast as the prior for unseen squares (D181, D180)

`Recall::clone_prior: Option<ClonePrior { weight, floor }>`, off by default
(`None`, byte-identical off, D30). With it on, `Setting::mind` wires a
hippocampus in; before each sensing the clones' forecast of the next 3x3
view (every view's look prototype weighted by the belief, per square,
normalised, never below 1e-6) is handed to the map (`WorldModel::hint`), and
`Memory::explain` blends it into the belief **only at squares the map in use
has never sighted** (`Source::Unknown`): `belief = (1-w)·base + w·forecast`,
`base` being today's unknown belief (or the completion net's, if that is on).
It is used only when the clones' top view holds at least `floor` of their
belief. The hint lives for one sensing, is not serialised, and a sleep jump
drops it. The clones are D40's, untouched (`Clones::mix`/`top_share` only
read). Bin: `hippo_prior` (marks 1–4 and the home read of 6) and
`hippo_prior --long` (adaptation and carry reads of 6).

### Tuning (spent seeds 101–110, 10 lives per row, every row run)

Paired P (prior on) vs N (off), D12 90% intervals, as `hippo_prior` prints
them. Reading of a row on 10 seeds is wide; nothing here is a verdict.

| w | floor | first-visit loss | bush sleeps | bush meals | barren sleeps | raised sleeps | home wrong, raw |
|---|---|---|---|---|---|---|---|
| 0.1 | 0 | −4% [−6, −2] | +1% [−13, +16] | +0% | −10% [−26, +10] | +1% [−3, +6] | −0.20 [−0.42, +0.02] |
| 0.1 | 0.5 | −3% [−5, −1] | −7% [−17, +5] | +1% | −13% [−27, +3] | +2% [−2, +6] | −0.30 [−0.65, +0.05] |
| 0.25 | 0 | −7% [−9, −4] | +2% [−12, +18] | +0% | −11% [−25, +5] | −2% [−6, +3] | +0.10 [−0.47, +0.67] |
| 0.25 | 0.5 | −4% [−7, −2] | −0% [−13, +15] | +0% | −10% [−27, +10] | −3% [−5, −1] | +0.10 [−0.36, +0.56] |
| 0.5 | 0 | −10% [−14, −7] | −1% [−11, +10] | +0% | −16% [−29, −1] | −6% [−12, −0] | −0.30 [−0.73, +0.13] |
| 0.5 | 0.5 | −6% [−9, −3] | −0% [−14, +16] | +0% | −19% [−31, −5] | −7% [−13, +0] | −0.30 [−0.73, +0.13] |
| 1.0 | 0 | −11% [−15, −7] | +2% [−11, +18] | −0% | −35% [−51, −13] | −4% [−16, +10] | −0.30 [−0.79, +0.19] |
| 1.0 | 0.5 | −9% [−13, −5] | +6% [−9, +23] | −0% | −38% [−53, −18] | −4% [−16, +10] | −0.30 [−0.79, +0.19] |

**Pick (before any judging run).** Every row is viable on the guards (no
blow-up; every point estimate inside its bar, only `1.0, 0.5` has bush sleeps
at +6% against the +5% bar). The pick must not follow the win, so it is the
pre-committed tie-break for an all-viable grid: the central weight, **w =
0.5**, with the simpler **floor 0**. D110's second round (w 0.05, 0.02) is not
needed. Nothing was tuned on 4701–4900.

#### Rerun with the long-run reads (spent 101–110, `--long`; D185: read and disclosed per row, not a gate)

Per row: walls first-visit loss (6a), carry ratio (6b), relearn savings raw P−N (6c).
Walls loss: w0.1/c0 +42% [+9,+83] missed; w0.1/c0.5 +42% [+9,+83] missed;
w0.25/c0 +26% [+3,+55] unclear; w0.5/c0 +26% [−6,+68] unclear; w0.5/c0.5 +25%
[−6,+67] unclear; w1.0/c0 −18% [−33,0] met; w1.0/c0.5 −18% [−33,0] met
(w0.25/c0.5 in `/tmp` log, unclear). Carry ratio met or unclear within ±2% on
every row. Relearn ratio P−N (lower is better; the first draft of this mark read the
direction backwards and its printed verdicts were wrong, corrected here from the
same intervals): w0.1/c0 +0.001 [−0.054,+0.056] unclear; w0.1/c0.5 +0.025
[−0.045,+0.095] unclear; w0.25/c0 −0.055 [−0.119,+0.010] met; w0.5/c0 +0.019
[−0.088,+0.125] unclear; w0.5/c0.5 +0.012 unclear; w1.0 rows +0.095 and +0.119
unclear. Food meals and first-visit loss met on every row. Marks 1–4
and home on this run: first-visit loss −2% to −12%; bush sleeps −8% to +12%
(all unclear); barren met on most rows; home raw met or unclear.

Reading: the walls first-visit loss is worse at low weight and better at w 1.0,
but w 1.0 had the worst bush sleeps (+9%/+12%, unclear). The w 0.5/floor 0 pick
stands under the pre-committed rule (not changed after seeing rows; that would
be a recast). Its walls loss (+26%, unclear) is a known concern to carry into
the judged run; per D151 a miss there means fix the piece, not drop it.

### Marks, pinned before the judging run (D181, D13; never recast, D69)

One candidate (w 0.5, floor 0) vs the same code off, paired per seed, 200
fresh seeds **4701–4900** (reserved; D180's allocation is an unverified attributed report, so this block is not verified as authorized for execution), one GitHub run, D12 90% intervals; met only
if the whole interval is on the right side.

1. Bush sleeps/1k ≤ +5% (upper end) and meals/1k ≥ −5% (lower end); D12 +1
   paired log ratio on counts per 1,000 steps (D171's correction).
2. D15 home test: raw wrong per test (after 100 steps) ≤ +0.25 (upper end).
3. Raised and barren baseline sleeps ≤ +10% (upper end) each.
4. **The win**: first-visit loss, typical change ≤ −3% (upper end).
5. Byte identity with it off: spent seeds 101–102 against main (golden test
   and `tests/hippo.rs`).
6. D151 long-run reads, same ±5% form, same run (`hippo_prior --long`), as
   ruled by D185 (this restores D181; nothing had been judged):
   - **(a) adaptation**, the D92 changes F (all food moves) and W (half the
     walls move) in a 6,000-step bush life, change at 3,000 (a disclosed
     shortening of D92's 20,000 + 10,000): after each change, meals/1k ≥ −5%
     (lower end) and first-visit loss per first sighting since the change ≤ +5%
     (upper end): four reads.
   - **(b) carry**, D114's baseline: per seed r = (E+1)/(N+1), E the raised
     apprentice's meals in the unseen world's first 1,000 steps, N a newborn's;
     the mark is r under P over r under N, paired change ≥ −5% (lower end).
     E and N each, P vs N, are reported unmarked.
   - **(c) forgetting**: A/B/A relearn savings (`relearn`, bush world, 3,000
     steps a phase), P − N raw ≤ +0.05 (upper end; the measure is second-A time over first-A time, so lower is better), seeds with undefined
     savings dropped pairwise and counted. D181's literal #1165 retention
     harness is facing-only and cannot move under a grid prior, so this is
     a proposed revision logged as a default (D185), not yet confirmed by Nano; home wrong at 300 steps is reported only.

A miss means fix the piece, not drop it (D151). No default flip is judged or offered here; a flip is Nano's call in its own PR (D1, Q39).

### Status (2026-12-11)

Judging is **on hold** (Nano). Seeds 4701–4900 are reserved (D180's
allocation is an unverified attributed report) and **not spent**: nothing has run on them, and the `judge` label has not been
added. Review of this PR found four things, all addressed or open:

- **World transfer** (fixed): a pending forecast and view-change credit no
  longer cross into a newly built world (`Agent::new_world`, called by
  `episode::run` on a fresh `Sim` and in the relearn return); the learned
  clones are kept. Tests: `tests/hippo.rs`.
- **Default candidate** (fixed): `hippo_prior` defaults to the committed pick
  (weight 0.5, floor 0), and the judge script passes it explicitly.
- **Mark 6** (fixed): re-pinned as above (D185).
- **Relearn mark direction** (fixed): the ratio is second-A over first-A time
  (lower is better); mark 6c is now P−N ≤ +0.05 (upper end), with a synthetic
  test for both signs. The rerun's printed 6c verdicts were from the old
  direction; corrected values are in the rerun note above.
- **H4 sequencing** (disclosed): H4 is committed in this PR with its own report
  (`docs/hippo/H4.md`) instead of a separate PR, a D185 conditional fallback.
  That the fallback was chosen is **not independently attributed** to Nano in
  this record; treat it as unverified. The eight rows were rerun with `--long`
  on spent 101–110 (note above). The pick stays w 0.5 / floor 0 under the
  pre-committed tie-break; walls first-visit loss there is +26% (unclear), a
  concern carried into any judged run. Judging stays on hold.

The paired judge scripts are `.github/judge/clone-prior-run.sh` and `clone-prior-report.sh`, held and unwired (the shared `run.sh`, `report.sh` and workflow are main's, untouched). Both refuse to run without `BLOCK`, and the merge accepts exactly its 200 seeds.

### Measurement result (2026-12-18, seeds 4701–4900, run 50383143820, PR #114)

Nano said "go" on 2026-12-18; card #1722 frames this as measurement, not permission (D151). Prior on (P, w 0.5 / floor 0, now the default via #105) vs off (N), paired per seed, 200 seeds, 8 shards, merged with the exact-block and long-header checks. Marks as pinned (D13, D69; mark 6c per D186); full report: `/mnt/project-files/hippo-flip/judge_4701-4900_report.txt`.

| mark | read | verdict |
|---|---|---|
| 4 first-visit loss (≤ −3%) | −3% [−5, −1] | unclear |
| 1 bush sleeps (≤ +5%) / meals (≥ −5%) | +1% [−2, +4] / +0% [−0, +0] | met / met |
| 3 barren sleeps / raised sleeps (≤ +10%) | +3% [−2, +8] / −0% [−3, +2] | met / met |
| 6a food: meals / first-visit loss | −0% [−1, +0] / −3% [−5, +0] | met / met |
| 6a walls: meals / first-visit loss | +1% [−0, +2] / −2% [−5, +1] | met / met |
| 6b carry ratio (≥ −5%) | −0% [−1, +1] | met |
| 6c relearn ratio P−N (≤ +0.05) | +0.004 [−0.031, +0.039] | met |
| 2 home wrong per test (≤ +0.25 raw) | −0.030 [−0.114, +0.054] | met |

Reading: no mark missed. The headline benefit, mark 4, is **unclear** (point −3%, interval −5 to −1: the upper end does not clear the −3% bar), so the prior is shown not to hurt but its first-visit benefit is not established at the pinned bar. The walls first-visit loss that worried the 10-seed tuning rows (+26% unclear) is −2% [−5, +1] at 200 seeds: not borne out. Home wrong at 300 steps (reported only) is +0.07 [−0.03, +0.17]. Marks are not recast.
