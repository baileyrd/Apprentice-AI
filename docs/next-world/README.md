# Next world: the smallest step up from the grid

Card #1223. A design note only: no code, no seeds, no marks (D113). It answers
the design sketch's open question "what's the smallest step up from grid world
once it works?" with four candidates and a recommendation. **Nano picks**; the
pick is recorded as its own D# row, then a build card goes under #1139.

## Why a step is needed

Next-view prediction rewards memory of places, not understanding
(docs/network): with a 3x3 view, 6 of the 9 next-view squares are already in
sight, and the map has seen the rest. Lessons did not transfer (PR #8) because
what the apprentice knew was one world's map. Rung 3 of the ladder (transfer)
needs a world where memorising squares stops paying and a rule must be learned.

## Rules every candidate obeys

- Raw senses with no built-in meaning (D7, D8).
- The apprentice is never told the world, the season or the rule (D16).
- Failure costs time and energy, never existence (D3): any burn is sharp, never fatal.
- Local learning for the main learner (D2, D33).
- Built later as a new world variant behind its own setup, off by default;
  every existing world byte-identical (D30). Switching a default life to it is
  its own PR with Nano's OK (D1).
- Gate before build: the build card gets its own OK, marks are pinned in the
  doc before any run, and fresh seeds come from the expert (D13, D14).

## Candidates

Transfer is tested with the #1219 harness: raise the apprentice in worlds A..K
that share a rule but not a layout, drop it into an unseen world, compare with
a newborn on the same seed, and knock out one store at a time.

| | New learning it forces | Build cost | Measures that still apply | Transfer test |
|---|---|---|---|---|
| **(a) Seasons and moving food** | A regularity over time: where food *will* be. The place map goes stale, so a rule must win. | Low to medium: regrowth exists (`life::bushes`), and so does the mid-life food move (`Change::Food`, docs/changing-world). | Sleeps and meals per 1k, the adaptation floor (docs/changing-world), home test (D15). New: anticipation, arriving before food appears. | Cleanest: knocking out the place map should cost little in the unseen world, knocking out the rule store a lot. |
| **(b) Fire** (#443) | Keep the right distance: warmth against a burn, at a fixed spot. | Medium to high: heat field, cold nights, spread and burn-out. | Sleeps and meals; a heat energy model is new. | Good, but needs nights and cold first; #443's own order is basics, then moving food and seasons, then fire. |
| **(c) Carryable objects** | Affordances, and that an item persists out of view. | High: a new raw motor (D8), carried state in the senses, new world logic. | Sleeps and meals partly; the home test is unclear. | Good (affordances hold in every world), but the biggest build, and nothing in the record leads to it yet. |
| **(d) Richer senses** (5x5 view, smell) | Gradient climbing, a reflex rather than a concept. | Low: view size and a scent field. | Sleeps, meals, home test, next-view surprise. | Weak: a 5x5 view makes place maps stronger, so an unseen world is solved without any rule store and knockouts show nothing. |

## Recommendation: (a) seasons and moving food

It is the smallest build that forces something a place map cannot hold, it
reuses code that exists, and the per-store knockout can tell a learned rule
from a memorised map, which is what rung 3 asks. It also gives barren worlds
learnable structure (Q8), and it is the step #443 puts before fire. There is no
season cue as an input: the apprentice must infer the season from what it sees.

## Out of scope

Nano's 2026-11-20 idea of a 3D, six-degrees-of-freedom world where the brain is
raised like a baby is the long-range direction, not a smallest step. Whether it
starts in full 3D or starts tiny and grows as regions wake is Q26
(docs/brain/README.md lists it as open, not in scope).

## Pick

**Seasons and moving food** (D125, [stated]). Nano picked it on the decision
card in the project thread, 2026-12-07T11:47:07Z, from the four options above
(it was the recommended one). Next: a build card under #1139, with its own OK.
Fire (#443) comes after it. Q8 is answered through this world; today's barren
worlds are unchanged (D30).
