# Dials: the settings a run is lived with (card #445)

The dashboard is also where the tuning dials live: each run carries its own
dials, any dial can be turned mid-life, and every turn is logged and drawn
on the timeline. This card adds controls, not new defaults: every dial's
default is today's value, and changing one is a D1 change in its own PR
(design D98).

```sh
cargo run --release --bin growth -- --dials examples/dials/harsh-later.json --out runs/dials
```

## The dials (`src/dials.rs`)

Only dials the code already has. Each default is read from the type that
owns it, so the two cannot drift.

| Dial | Default | Owner | Takes effect |
|---|---|---|---|
| `basal_cost`, `move_cost`, `hazard_cost` | 1, 1, 10 | `sim::Physiology` | next step |
| `food_value`, `max_energy`, `start_energy` | 25, 100, 50 | `sim::Physiology` | next step |
| `curiosity` | 0.5 | `Drives` | next step |
| `revisit` | 1/128 | `Drives` | next step |
| `decay` | 2e-4 | `Recall` | next step |
| `consolidation` | 0.2 | `Recall` | birth only (each map's rate is set when it is made) |
| `hazard_density`, `wall_density`, `food_count` | 0.05, 0.12, 5 | `world::Layout` | next world |
| `bush_delay` | 30 | `adaptation::BUSH_DELAY` | next bush world |

Missing, so not offered (listed on the card): a mentor help dial (the mentor
is parked, D4, and not in this life); stakes presets such as gentle,
moderate and harsh (none exist; set the raw costs); an apprentice checkpoint
(Q22: the run's JSON holds seed, dials and changes, which replay it exactly).

## A run file

```json
{
  "name": "harsh stakes later",
  "dials": { "curiosity": 0.8 },
  "changes": [
    { "step": 4500, "dial": "food_value", "value": 12 },
    { "step": 6500, "dial": "curiosity", "value": 0 }
  ]
}
```

Every part is optional; unknown names are refused. A change is made just
before life step `step` (counted from birth, 0 to 7,999). Every value is
checked before the life starts: costs and counts must be whole and not
negative, densities and rates from 0 to 1, curiosity not negative, and
energy on waking no more than the most it can hold.
Every accepted value can be lived: a step's move and hazard costs add
without overflow (a sum past the largest energy just empties it), and a
bush delay too long to count to means the bush never comes back.
`--dials A.json --dials B.json` plays two files side by side; one file plays
against the defaults.

## How a turn reaches the life

`life::live_tuned` lives a world in stretches, stopping before each change
so `Dials::turn` can set the world's costs (`Sim::set_physiology`), the
drives (`Apprentice::drives_mut`) and memory decay (`Memory::set_decay`; the time since the last sleep keeps
the rate it was spent under, so a turn is not applied backwards).
Layout and bush delay go into the next world's config; a change at a world's
first step (1,000, 2,000, 3,000 or 4,000) is made before that world is built,
so it shapes that world. With no changes it is
one stretch, the same steps as `live_watched`.

Checked by tests: default dials give today's `Setting` and world config;
default dials live the same life as `raise` + `live`; turning a dial to its
own value mid-life changes nothing; a real turn is logged with step, from
and to and changes only the life after it; bad or late changes are refused
before the life starts.

## The page

The growth page (docs/growth) gains an energy chart and a model error
("surprise") chart, each run's dials, a log of the turns, and a dashed line
in the run's colour at each turn on every chart (▲ on the track). Published
at the dashboard URL, https://claude.ai/artifact/48Z6pfgY4edZQkjSjsuQpG,
with the single-story replay kept as `dashboard.html`.

## Seed 101 example (spent; no verdict)

`harsh-later.json` against the defaults: the same life to step 4,500, then
meals 12 instead of 25 energy and hazards 30 instead of 10. In the new bush
world it ate 223 times and slept 79 times, against 290 and 5; curiosity off
from step 6,500.
