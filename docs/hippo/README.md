# Hippocampus occupant: clone learner in the grid apprentice

Card #1185. Design D173 (the clone learner becomes a second occupant of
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
one-hot is exactly 2 × wrong cells, so D173's "mean squared over 36 features"
and this count say the same thing; the count is easier to read.

Note the asymmetry: the map is handed the apprentice's dead-reckoned
position; the clones get only view and motor.

## Marks (pinned before any run; D173)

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
