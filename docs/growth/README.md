# Growth: watching the mind develop (card #446)

A timeline of one life, so the mind can be watched as it grows rather than
only measured at the end. Reporting only: no default changes, no verdict
(D1; design D96, as built D97).

```sh
cargo run --release --bin growth -- --seed 101 --compare mushroom-off --out runs/growth
```

Writes `runs/growth/growth.json` (both snapshot series) and
`runs/growth/growth.html` (a self-contained page with the JSON inlined; with
no inlined data the page fetches `growth.json` beside it, which is how the
published page is served).

## The life

The bush test's life from `src/life.rs`, as built: four upbringing worlds of
1,000 steps (bush, barren, bush, barren, on seed + 100·i), then a new bush
world on seed + 6,000 for 4,000 steps. It is lived twice on one seed: with the
default `Setting` (felt mushroom on, D94) and with one change
(`mushroom-off`, the setting before D94; the only choice in v1).

Seed 101 is spent; nothing here is judged (D14).

## How it is watched

`growth::Recorder` is shown the mind after each step through
`life::raise_watched` and `life::live_watched`, by shared reference only, so
a watched life is the same life. The test
`growth::tests::watching_leaves_the_life_unchanged` checks every world's
stay against the unwatched life (D30). Nothing is stored in the mind; with
the bin not run, nothing changes anywhere.

- **Snapshots**, every 25 steps: the real world, the believed map
  (`Memory::explain`: most likely kind, its source and how sure), position,
  energy, share of the world's squares that have been in view in this world, share of those believed right,
  diary length (`Memory::diary_len`), maps made and the one in use, memory
  traffic since birth, meals and sleeps, wall bumps since the last snapshot.
- **Consolidations**: each step on which memory consolidated (a sleep, a nap
  forced by a full diary, or replay at rest), with the diary entries
  replayed and pattern samples taught.
- **Firsts**, per world: first meal; ate again where it ate before; first
  sleep; map settled (at least half the world seen and 90% of it believed
  right); recalled an earlier map; first 25 steps with no wall bump after a
  bump in that world.

## The page

All views share one cursor: drag the track, use the slider or arrow keys,
click a chart, a stop on the track or a row of the firsts table.

- Two believed maps side by side, switchable to where each belief comes from
  or the world as it is; a red outline marks a wrong belief.
- Small multiples over the whole life: believed map right, squares seen, wall
  bumps, consolidation per sleep or nap.
- Firsts, world by world, both runs.

Seed 101 (no verdict): default 542 meals and 21 sleeps over 8,000 steps;
mushroom off 566 and 24. Each world got its own map (5 in all) and no
earlier map was ever recalled.

## Not yet

Concept emergence waits for the concept layer (#1187); the connection map
and the learning-progress heatmap are later steps. Dials and their changes
are shown since card #445 ([docs/dials](../dials/README.md)). The 3D brain page (#1601) stays separate; once a staged
growth run exists, its wake rows go in the D66 columns, with no new format.
