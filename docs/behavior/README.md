# External behavioral experiments (protocol 1, result schema 2)

Run from the repository root with stable Rust and Python 3. Each command emits JSON Lines to stdout. Diagnostics go to stderr.

```sh
cargo build --locked --bin behavior
target/debug/behavior return smoke -- python3 examples/plug/random_agent.py
target/debug/behavior moved-food smoke -- python3 examples/plug/random_agent.py
```

## Experiment and predeclared endpoints

Both scenarios use the standard grid with the existing in-place bush regrowth configuration. Each phase lasts 256 actions. In `return`, one agent lives in A, visits B (seed A + 1000), then returns to A precisely as it left it. In `moved-food`, the agent lives in A and the simulator relocates its bushes, including regrowing ones. The evaluator records the actual relocation count. In either scenario it copies the complete simulation at the evaluation boundary, including layout, regrowth timers, RNG, position and energy. The experienced process acts in one copy. A fresh instance of the same command acts in the other. Subsequent trajectories can diverge as a consequence of actions. No Apprentice learner participates.

Primary endpoint per seed is meals in the evaluation window. The mark is a 10% paired gain for experienced over fresh. The existing judge computes the geometric mean of (experienced meals + 1)/(fresh meals + 1), minus one, and a nominal 90% normal interval on the log scale. The lower bound must reach 0.10 for “met”, the upper bound below 0.10 gives “missed”, otherwise “unclear”. Schema 2 labels the plan and aggregate result with `evaluation`. For smoke and tune this is `diagnostic`: even an interval entirely above the mark yields `verdict: null`. Only a complete `held_out` evaluation receives an acceptance verdict. Each scenario is judged separately.

Each phase also reports first-meal latency (one-based), meals, sleeps, collisions, injuries, mean energy and mean completed hunt time. A full window without a meal has a null first-meal latency and right_censored=true. An interrupted window reports only successfully observed steps. Trial errors retain phase or launch context. Any failed pair makes the run incomplete, suppresses the aggregate verdict and yields exit code 1. Invalid invocation exits 2.

Use smoke (101–102) for replay and tune (201–210) for design. The held-out command uses 200 seeds (10001–10200, with B at +1000). Freeze policies, steps and marks before running it. Evidence checked in here uses only smoke seeds. After unblinding, treat evaluation worlds as spent for future tuning cycles. Compare mechanism-on/off builds on the same split and agent RNG seed, recording command and adapter revision. A change of policy can change the training trajectory. The within-trial fresh control isolates the net effect of prior experience, including RNG advancement. Specific memory mechanisms require paired ablations. Faster food discovery is a behavioral proxy for relearning, and can also reflect general practice.

## Agent integration contract

Select v1 out of band by targeting this documented CLI and schema. V1 uses the existing port framing without a handshake. One compact UTF-8 JSON object per line, one reply immediately flushed for each sense. Stdout is reserved for replies. Only PATH is inherited by the trial command. It receives its own fixed RNG seed 17 as the final argument, independent of every world seed. The existing standalone plug command has its own legacy seed convention.

| Direction | Message and meaning |
|---|---|
| World to agent | `{"sense":{"view":[...],"energy":47,"offset":{"x":3,"y":0}}}`. Nine cells (Empty, Wall, Food, Hazard) in row-major order from northwest, center at index 4. Offset is relative to wake position. |
| Agent to world | `{"act":"North"}`. Actions are North, East, South, West, Eat, Rest. Optional unsigned integer place names a context according to the agent. |
| World to agent | `{"felt":{"event":"Moved","energy":46,"slept":false}}` after action. Events are Moved, Bumped, Hurt, Ate, AteNothing, Rested. Sleep resets the body and preserves the process. |
| World to agent | `{"heard":{"at":{"x":1,"y":-2},"voice":0,"word":4}}` when a speaker speaks. Both scenarios use silent worlds. |

Launch initializes all policy state. Use only arguments, observations, outcomes and messages as inputs. An adapter that uses persistent storage must allocate a unique, initially empty store per life, including each fresh control and each replay. A new process can still see records left in a shared database. The adapter owns this isolation. Trial phases share one process, with no phase or reset message. Relaunch means a new independent life. The port terminates its direct child at end of life. Use exec for command wrappers. The adapter must tolerate termination without a final message. A deterministic replay reconstructs the same trajectory. Checkpoint save, restore and persistence across restart are unsupported. A self-reported place is the only optional probe in v1. The existing home trial uses it when supplied. See [wire details and event ordering](../port/README.md).

The program runs as a trusted local process. Wire isolation is tested. File, network and OS process access require a separate sandbox for untrusted agents. Keep evaluator manifests, seed lists and score logs outside an agent's inputs. V1 uses the port's 10-second deadline per write/reply and 64 KiB maximum reply line.

For the AAMS development agent, after contract acceptance implement this stdin/stdout loop in the downstream repository, translate the body-relative fields into the system's normal perception path, pass felt events into its learning path, and keep the same instance for the entire stream. In AAMS #159, test storage isolation through the real adapter launch path: write a sentinel in one life, confirm it remains readable throughout that life, then launch a fresh control and a replay and verify each starts with a distinct empty store. Start with the smoke commands above, substituting the downstream executable. Record adapter revision, configuration, process reset policy, agent seed and any designer priors. For a memory ablation, freeze both command configurations before held-out evaluation.

## Experimental capability matrix

Status refers to what an external process can demonstrate at this revision.

| Question | Status | Available evidence and next requirement |
|---|---|---|
| A/B/A retention and recall | Supported behaviorally | Return-phase meals and latency against a matched fresh instance. Native relearn's 95% map-accuracy crossing requires a belief probe. |
| Learning efficiency | Partial | Fixed-budget latency and meals in every phase. Lessons' mastery and surprise need a behavioral stopping rule or optional validated probe. |
| Consolidation | Unsupported | Native sleep/replay interventions manipulate learner internals. Compare downstream replay-on/off commands on the same training history before making a mechanism claim. |
| Catastrophic forgetting | Partial | A performance after B is observable. Add matched A-only or time-matched no-interference training to attribute a loss to B. |
| Adaptation | Partial | Meals and latency quantify post-change experience utility. Isolating adaptation rate requires performance over time and a matched no-relocation control. Native wall-map recovery, surprise floor and stale-belief clearance require introspection. |
| Transfer and generalization | Partial | B exposes a novel layout. Add held-out task families and a matched untrained B control. Native transfer also reads model predictions. |
| Unlearning and belief correction | Unsupported | Native unlearn queries beliefs. Define a behavioral correction task or an optional, calibrated prediction query with labels retained by the evaluator. |
| Context recognition and interference | Partial | life::home_trial can compare the agent's optional place across contexts. Missing place is unscored. Return performance does not distinguish recognition from reacquisition. |
| Restart persistence | Unsupported | Fresh launch and deterministic replay available. A later version needs opaque checkpoint, restore acknowledgement, and a fresh-process equivalence trial. |
| Single-world behavioral life | Supported | Existing life::behave and plug collect externally observable outcomes. False hopes and memory traffic require native probes. |

## Verification

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --doc
cargo test --locked --release --test golden -- --include-ignored
for scenario in return moved-food; do
  target/debug/behavior "$scenario" smoke -- python3 examples/plug/random_agent.py > "/tmp/$scenario.jsonl"
  diff -u "docs/behavior/$scenario.jsonl" "/tmp/$scenario.jsonl"
done
```

### Smoke evidence

The two JSONL files in this directory contain the launch plan, both seed records and the paired result. The seeded random fixture eats food underfoot and otherwise samples an action. It has no learning mechanism. On return it averaged three extra meals over fresh, and after food relocation it averaged one extra meal. Its RNG advances during training, so it can score higher on a small sample even without learning. The moved-food interval crosses the 10% mark. The return interval has zero width because both observed seed ratios happened to agree. Neither smoke result establishes a memory benefit.

The rest fixture always chooses Rest. Its integration test checks all pre-action and outcome fields, process arguments, absence of an evaluator environment variable, both matched summaries and censoring. Additional tests replay both scenarios and inject launch and mid-phase failures.
