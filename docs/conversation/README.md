# Conversation: what "simple conversation" means and how to judge it (card #1225)

Status: **approved by Nano 2026-12-07 (D145), with the draft marks below as
the numbers each build card pins.** Recorded: D145 (approval), D146
(harness), D147 (exchanges and grounding), D148 (build cards); Q27 (D129),
Q28 (D128) and Q29 (D150) answered. Nothing is built and no seeds are
allocated. **The build is held:** Q29 was answered "keep waiting" (D150),
so D4 stays and the cards wait until it lifts for rung-4 cards, after #531
and M4 (#1187, #1191, #1193); the transfer card also waits on M5 (#1139).

## Why

Rung 4 of the design sketch's ladder: "It can exchange grounded words with a
person." The north star is "a non-transformer AI model you can talk to, give
tasks, and study as a mind". The learner is non-transformer; its verbal
region is a frozen pretrained LLM (D129, Nano: "the rest continues as a
normal brain learning and developing through neural connections"). This spec turns that into exchanges that can be
scripted, scored and judged like every other phase (D12–D14).

## What rung 4 waits on

- **M4, grounded words**: #1187 concept layer, #1191 word layer (words as
  nodes linked both ways to concepts), #1193 shared-attention naming. Every
  exchange below reads those links.
- **M5, transfer** (#1139): the never-seen-world marks need it. Epic #1140
  depends on M4 and M5.
- **D4** [stated]: the full mentor is parked; D44 allows only a needs-only
  caregiver. A person who names things and sets tasks is the mentor.
  Approving this spec does not lift D4, and Q29 kept it (D150).

## Who talks to it

**The caregiver growing into the teacher**, not a new role (Nano 2026-11-20
and 2026-12-06, rescope note on #1193). The person speaks in the
caregiver's `Voice`, using the existing `Word(u8)` and `Said { voice, word }`
in `src/body.rs`; no new word type. Two drivers of one `Person` trait:

- **Live mode** for Nano: `cargo run --release --bin talk`. Text in on
  stdin, a JSON-lines transcript out. Dashboard view later.
- **Scripted mode** for judging: a Person in Rust that knows the true cells
  and runs a fixed script. It draws from its own rng stream derived from the
  world seed, so the Sim's stream is untouched (D51 precedent), and it never
  sends a world id (D16).

The Person is a harness that drives `Sim` and the agent between steps, as
`caregiver.rs` and `mentor.rs` do. It is not on the `plug` boundary, which is
for foreign agents (docs/port). New `Agent` hooks have default no-ops (D56);
the plug wire protocol is unchanged in v1.

**The verbal region: a frozen LLM (D129).** It sits on the hear/say
boundary, outside the learner, and translates between text and word units,
both ways. Its weights never change, and it never sees the world, maps,
concepts or the brain's internals (D16).

- **In:** the LLM turns the person's text into content-word units. The
  harness numbers them first-come per life into opaque `Word(n)`; the map
  lives in the harness only. The brain sees `Word(n)` and nothing else.
- **Out:** the brain picks a `Word(n)`; the LLM renders it as a phrase.
- **Only discrete word units cross, never embeddings.** Embeddings would
  carry the LLM's pretrained meaning into the brain ("food" near "eat"),
  breaking D18 and Nano's "LLM only for words, not its ready-made concepts"
  (2026-11-20), and would make the relabel check meaningless.
- **No added content.** Incoming units come only from the person's own
  words; outgoing text holds only the brain's chosen word plus function
  words. Each direction has a test.
- `Word` is a u8, so a life has at most 256 word units.

## The exchanges

v1 has no grammar: words are single nodes, so nothing tells a question from
a naming. Things to name are what exists: `Cell::{Empty, Wall, Food,
Hazard}`, plus concept-layer categories once #1187 has them. No new world
objects. Each exchange is its own build card, in this order.

| # | Exchange | Who speaks | What it tests |
|---|---|---|---|
| E1 | **Naming.** The person says a word for the thing both attend to (#1193's gaze). Later, with the named thing and a distractor in view, the person says the word. | person | comprehension from sight: the word reaches the concept |
| E2 | **Naming back.** The apprentice sees a thing in shared attention and says a word for it. | apprentice | production: the concept calls up the word |
| E3 | **"Food" out of view.** The person says the food word while no food is in view; the apprentice goes to food it remembers. | person | the word reaches memory (maps), not only sight |
| E4 | **A small task.** The person says a word for a target kind (Food, Wall, Empty); the apprentice goes there. Hazard is never a target. A wall counts as reached when adjacent, not bumped. | person | acting on a word when the word, not a need, picks the goal |

**Apprentice speech (E2).** A new `Action::Say(Word)` that costs what resting
costs (D57). The act of speaking and when to speak are built in; *which*
word is learned (the brain picks a word, not a concept; the LLM only
phrases it, since handing it a concept would let the LLM supply the word), read from the word layer's concept-to-word links, as peers
do (docs/peers). It can say only words it has heard; no invented words
(emergent signals are #1194). Production does not grow out of `Cry(u8)`: a
cry carries need, not a cause, and the caregiver hears only intensity and
variant (docs/brain § 5, D51, D53).

**What makes it act.** E1–E3: nothing new; food is felt through the
existing reward signal (a signed forecast error, D46). E4 needs a reason to
go to a non-food target, and nothing today makes the person's response
worth going for. A built-in "approval word" would break D18 (words have no
built-in meaning). Q28, answered (a) by D128 (Nano, 2026-12-07):

- **(a)** the person feeds or soothes it when the task is done (existing
  caregiver remedies, D51); reward stays "need met". Chosen (D128).
- **(b)** the person's response (the bonding pulse) becomes rewarding in
  itself, a new route from bonding to value; supersedes D76's "bonding as a
  gain only".
- **(c)** no outside reward; curiosity and learning progress only (#444).

## What "grounded" means in code

A word's meaning is its learned two-way weights to concept units (#1191).
Inside the apprentice there is no table from word ids or strings to cells,
squares or concepts. Five checks, each a mark. They test the learned links, never the LLM:

1. **Relabel.** Permuting the token-to-`Word` map at birth leaves every mark
   unchanged.
2. **Lesion.** Zeroing one word's links (that word to all concepts, not a
   concept's links, which other things share) drops that word's
   comprehension and production to chance; other words' marks and
   non-language behaviour (sleeps, food found) stay within the interval.
3. **Unheard word.** A word never heard does nothing.
4. **Leak control.** Zeroing all word links drops comprehension and
   production to chance with the LLM still in place: the LLM's own
   knowledge has no route to the marks.
5. **New world.** Words keep working in a never-seen layout; it is never told
   which world it is in (D16). Needs M5.

Scoring uses the Person's names for `Cell` kinds and the brain's actions and
`Word` ids, never concept-unit ids or LLM text.

## Safety

From the sketch's guardrails: sandboxed, logged, no network, no file access
beyond its own state.

- In-process only; no network. So the frozen LLM runs locally (model, size
  and runtime are a build-card choice), its weights file read-only. A
  hosted LLM would need Nano's say-so.
- **The apprentice writes nothing.** The harness writes the transcript and
  the logs: every utterance, every action, and word-link changes per step
  (changed links only).
- **Transcript contract.** Every outside input is logged with the step it
  arrived before or after, in order: for a word, the voice, the `Word` id
  and the square it was said about (`Agent::hear` takes a position, so the
  same word about another square teaches something else); every person
  action (feeding, soothing); and every dial turn with its step, as
  docs/dials logs them. The LLM's rendered text is logged for display only.
  Seed, starting dials and this log are the full input of a live session;
  replay never re-runs the LLM, because the brain's only input from it is
  the logged `Word` ids.
- **Resume by replay**, a build requirement, not yet shown: replaying that
  log on the same seed should rebuild the mind bit for bit. D30's
  byte-identical results cover scripted runs; the `talk` card must prove it
  for a live session with a replay test before resume relies on it. Cost:
  replay time grows with life length. A real mind checkpoint waits on Q22.

## Marks (approved, D145)

Each build card re-pins its own marks in its own doc before any run, tunes
on a disclosed spent range, runs one candidate and is judged once on 200
fresh seeds the expert allocates then (D12–D14). Raw differences go beside
every %.

**No LLM in the judged loop.** The scripted Person speaks word units
directly; a separate parity test checks that the LLM turns the scripted
sentences into the same units.

**Control:** the same apprentice with a **random person** who says the same
words the same number of times, at random (docs/trust's random mentor).
Rates use D12's paired ratio (x+1)/(b+1), met when the 90% interval's lower
end is above 1; differences (D55) are met when the interval excludes 0.

| Mark | Draft | Chance |
|---|---|---|
| E1 comprehension | after the person says W, it steps toward the named thing in ≥ 80% of probes, above control | 50% (one distractor) |
| E2 production | when it speaks about the thing in shared attention, its word matches the person's name in ≥ 70%, above control | 1 / words it has heard for things in view |
| E3 food out of view | steps to food after the food word ≥ 30% fewer than control. Probes only when food is out of view and on its map, and it isn't already heading there; hunger reported at each probe | — |
| E4 task | reaches the named target kind within 20 steps in ≥ 70% of tasks, above control | — |
| Grounding | relabel, lesion, unheard-word and leak-control checks above | — |
| Transfer | E1 and E4 hold in a never-seen world (after M5) | — |
| Guard | sleeps not worse than baseline (raw, upper 90%) | — |

All rung-4 code stays off by default (D1, D30); D15's home-test limit binds
only if a default flip is ever proposed.

## Build cards (D148)

Under #1140, held until D4 lifts for them (Q29, D150: keep waiting), after #531 and M4 (card 6 also on M5), each with a prompt in the card style, each off by default:

1. `Person` trait, scripted Person, `bin talk`, the local frozen LLM front
   end (text to word units and back, with the no-added-content and parity
   tests), transcript and logs (no learning change), with a test that
   replaying a logged live session rebuilds the mind bit for bit.
2. E1 naming and comprehension, with the relabel, lesion, unheard and
   leak-control checks.
3. E2 `Action::Say` and production.
4. E3 food word out of view.
5. E4 tasks, with D128's reward (feed or soothe after; Q28).
6. Transfer marks, after M5.

## Open questions

- **Q27** (n): frozen LLM or not? Answered: a frozen LLM is the verbal
  region; the rest learns locally (D129 [stated], Nano 2026-12-07).
- **Q28** (n): what rewards taking a task (E4)? Answered: (a), the person
  feeds or soothes it after (D128 [stated], 2026-12-07).
- **Q29** (n): does D4 lift for the rung-4 build cards, or do they wait on
  #531 and M4/M5? Answered: keep waiting; D4 stays and the build is held
  until it lifts for these cards, after #531, M4 and (card 6) M5 (D150
  [stated], Nano 2026-12-07).
