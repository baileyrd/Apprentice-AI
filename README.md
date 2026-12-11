# Apprentice AI

A small, non-transformer learner that earns its knowledge through its own
trial and error in a grid world. Failure costs time and energy, never
existence: when energy hits zero the apprentice sleeps and wakes at its start
square with everything it has learned intact.

Design sketch: <https://claude.ai/artifact/NGoii1LqBsYDEWPomT7mSQ>

## Capabilities

- `grid-world-learning`: A small non-transformer learner that learns by trial and error in a grid world
- `sleep-memory`: Replays a diary into per-world maps during sleep, with consolidation and decay
- `mentor-language`: Learns the meaning of a mentor's words from what it sees
- `replay-dashboard`: Dashboard that replays what the learner did

## Status: language

The world, the body, the yardstick, a world model that learns, an
apprentice that chooses its own actions from drive and curiosity, a replay
dashboard, and a memory: a diary replayed into per-world maps in sleep, with
consolidation and decay. A mentor speaks in words the apprentice
learns from what it sees, names things, hints when it is stuck, and can set
lessons in easier worlds. A slowest
memory learns in sleep, from every world, how squares change, so a pattern
seen before is anticipated in a new world. The mentor can also say what an
eaten square will do; those words mean what such squares went on to become.
Results: [phase 1](docs/p1/README.md), [phase 2](docs/p2/README.md),
[phase 3](docs/p3/README.md), [phase 4](docs/p4/README.md),
[energy fix](docs/energy/README.md), [mentor](docs/mentor/README.md),
[lessons and naming](docs/lessons/README.md),
[patterns](docs/patterns/README.md), [language](docs/language/README.md),
[trust](docs/trust/README.md), [peers](docs/peers/README.md),
[judging](docs/judging/README.md).

| Module      | What it holds                                                   |
|-------------|-----------------------------------------------------------------|
| `world`     | Grid of `Empty`/`Wall`/`Food`/`Hazard`; out of bounds is a wall  |
| `body`      | 3×3 view, energy, path-integrated offset; `Move`, `Eat`, `Rest`  |
| `sim`       | Energy rules, food regrowth (anywhere or in place), sleep; pure |
| `agent`     | `Agent` port and two baselines: `random` and `reflex`           |
| `episode`   | The one step loop: speech, sensing, acting and feeling in a fixed order ([docs/port](docs/port/README.md)) |
| `plug`      | An agent in another process, spoken to in JSON lines; `bin/plug` runs it beside the apprentice |
| `metrics`   | Meals, sleeps, bumps, hurts, mean energy, mean time to food     |
| `model`     | World models: two-layer predictive coding; backprop baseline    |
| `memory`    | Diary over per-world maps; sleep replay, stiffening, decay      |
| `patterns`  | How squares change, by state, age and word said; trust per voice |
| `peer`      | An apprentice's own word about a companion's meal, from its patterns |
| `apprentice`| The learner: learned valence and volatility, drive + curiosity  |
| `mentor`    | Words about squares: hints, names, foretells; fades; can be blind |
| `judge`     | Verdicts across seeds: paired typical change, 90% interval, met/missed/unclear |
| `lessons`   | A course of worlds, easiest first, moving on at mastery         |
| `adaptation`| Move half the walls or all the food, time the recovery          |
| `relearn`   | World A, then B, then A again: does B erase A?                  |
| `carry`     | Transfer harness: K worlds, then an unseen one, one store wiped ([docs/transfer](docs/transfer/README.md)) |
| `seasons`   | Seasons world: food in moving bands, through the transfer harness ([docs/seasons](docs/seasons/README.md)) |
| `experiment`| Surprise-per-episode run and the pre-registered fallback rule   |
| `report`    | CSV and SVG rendering of results                                |
| `rng`       | SplitMix64, so checkpoints replay bit-for-bit                   |

## Run

```sh
cargo run -- --agent reflex --seed 1 --steps 5000 --log runs/reflex.jsonl --save runs/reflex.json
cargo run -- --resume runs/reflex.json --steps 1000
```

Prints a JSON summary. `--log` writes one JSON line per step; `--save` writes
a checkpoint that `--resume` continues exactly.

```sh
cargo run --release --bin surprise -- --out docs/p1
```

Runs the phase 1 surprise experiment and writes `surprise.csv` and
`surprise.svg`.

```sh
cargo run --release --bin adapt -- --change walls --out docs/p2
cargo run --release --bin adapt -- --change food --out docs/p3
```

Runs the adaptation experiments (walls move, or food moves) across 10 seeds
and four minds. `--bushes` makes food grow back in place for the wall test.

```sh
cargo run --release --bin relearn -- --out docs/p4
```

Runs the phase 4 test: world A, then B, then A again, with and without
memory.

```sh
cargo run --release --bin energy -- --out docs/energy
```

Compares sleeps and meals against an agent that sees the real map, and
breaks down the energy fix (meal replay, patience).

```sh
cargo run --release --bin mentor -- --out docs/lessons/naming
```

Lives with no mentor, a mentor that sees the map, and a blind mentor,
with and without naming; counts sleeps and meals per 2,000 steps and what
the mentor's words came to mean.

```sh
cargo run --release --bin lessons -- --out docs/lessons
```

Sits an exam in a hard world after no schooling, after time in hard worlds,
or after the mentor's lessons.

```sh
cargo run --release --bin transfer -- --out docs/patterns
```

Lives three bush worlds then a fresh one, with patterns on and off: does it
anticipate regrowth there, settle faster, and sleep less?

```sh
cargo run --release --bin relearn -- --out docs/recognition/relearn
```

```sh
cargo run --release --bin home -- --out docs/home
```

Lives in a small home world, then is put in home, home with a wall moved, or
a stranger, and asked "is this home?" ([docs/home](docs/home/README.md)).

```sh
cargo run --release --bin mind -- --out docs/home/mind.html
```

Replays the home trials step by step: what it believes about each square and
how it knows it (pattern, diary or map), what its home map holds, each map's
fit, its doubt and its answer ([docs/home/mind.html](docs/home/mind.html)).

```sh
cargo run --release --bin growth -- --seed 101 --out runs/growth
```

Watches the mind grow over one life (four upbringing worlds, then a new bush
world), twice side by side: believed-map timelapse, memory flow and firsts on
one timeline ([docs/growth](docs/growth/README.md)).

```sh
cargo run --release --bin growth -- --dials examples/dials/harsh-later.json
```

The same, with the tuning dials (stakes, curiosity, memory decay, world
difficulty) set per run and turned mid-life; each turn is logged and marked
on the charts ([docs/dials](docs/dials/README.md)).

```sh
cargo run --release --bin unlearn -- --out docs/unlearn
```

Raises it on regrowing bushes for 1,000, 3,000 or 9,000 steps, then moves it
to a world where they never regrow: how long does the belief last
([docs/unlearn](docs/unlearn/README.md))?

```sh
cargo run --release --bin foretell -- --out docs/language
```

Raises it in bush and barren worlds in turn, with no mentor, a mentor that
says whether an eaten square will grow back, or one that says either word at
random, or both taking turns in one voice or two; then puts it in a new world
of each kind ([docs/language](docs/language/README.md),
[docs/trust](docs/trust/README.md)).

```sh
cargo run --release --bin peers -- --out docs/peers
```

Two apprentices, each saying what it expects about the other's meals: does a
newcomer settle into a new world faster alone, arriving with its sibling, or
after its sibling or a stranger got there first
([docs/peers](docs/peers/README.md))?

```sh
cargo run --release --bin judging
```

How results are judged: each condition paired seed by seed with its
baseline over 200 seeds, every rule read as met, missed or unclear from a
90% interval; re-judges the language, trust and peers phases
([docs/judging](docs/judging/README.md)).

The A/B/A test also counts mix-ups: steps in world B spent on A's map
([docs/recognition](docs/recognition/README.md)).

```sh
cargo run --release --bin dashboard -- --out docs/p3/dashboard.html
```

Writes a self-contained page replaying one life: real map against believed
map, surprise and energy, as the walls and then the food move.
`--story return --seed 6` replays world A, then B, then A again with memory
and patterns, showing which map it is using
([docs/patterns/return.html](docs/patterns/return.html)).

## Roadmap

1. **P0** world, body, baselines, step log, checkpoints (done)
2. **P1** predictive-coding world model; surprise curve (done)
3. **P2** action from homeostatic drive + curiosity (done)
4. **P3** dashboard (believed vs real map) and food-move adaptation (done)
5. **P4** episodic diary, sleep replay, consolidation and decay (done)
6. **Mentor** hints when stuck, faded, checked against its own senses (done)
7. **Mentor lessons and naming** words learned from experience; a course of worlds (done)
8. **Patterns** a slowest memory of how squares change, carried across worlds (done)
9. **Recognition** stronger evidence before going back to an old world's map (done)
10. **Home** knowing its own world: doubt that builds up, held memories, expected regrowth (done)
11. **Unlearning** how long a disproven pattern lasts, against how long it was held (done)
12. **Language** words for what a square will become, learned from what such squares became (this)
13. Later: multiple apprentices
