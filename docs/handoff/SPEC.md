# Apprentice AI — spec index
Harvested: 2026-11-03 @ 709f965 · remind-me tag `apprentice_ai` · board project `apprentice_ai`
Design chat: unknown (decisions spread over many chats, voice sessions and PR threads; see DECISIONS.md Source column)
Tags: [stated] [default] [open]. Pointers only — open the listed docs; they are the source.

## Intent
A small, non-transformer learner that earns its knowledge by trial and error in a
grid world. Failure costs time and energy, never existence (D3). Learning is the
point: results should show what the apprentice learned, not only that our
scaffolding helps (D7, D28). README.md has the module map.

## Index

| Subsystem | Docs | Code | Owner | Status | Expert |
|---|---|---|---|---|---|
| World, body, energy | README.md, docs/energy | src/world.rs, body.rs, sim.rs | baileyrd | stable | this one |
| Planner and drives (revisit) | docs/revisit, docs/decline, docs/sweep (deleted fix) | src/apprentice.rs | baileyrd | active | this one |
| Memory: diary, maps, sleep, gate | docs/p4, docs/gate, docs/sleep, docs/sleep-net, docs/fair-mix, docs/rare | src/memory.rs | baileyrd | active | this one |
| Patterns (slowest memory) | docs/patterns, docs/patterns-net, docs/counting, docs/evidence, docs/unlearn | src/patterns.rs, network.rs | baileyrd | active | this one |
| Home test, recognition | docs/home, docs/recognition, docs/excuse, docs/home-extras | src/home.rs, life.rs | baileyrd | active | this one |
| Mentor, language, trust, peers | docs/mentor, docs/lessons, docs/language, docs/trust, docs/peers | src/mentor.rs, peer.rs, lessons.rs | baileyrd | parked (D4; needs-only caregiver allowed, D44) | this one |
| Brain architecture (regions, signals, caregiver, routing) | docs/brain, docs/neuromod, docs/routing, docs/neuromod-routes | src/neuromod.rs, src/routing.rs; builds on src/apprentice.rs, eprop.rs, mentor.rs | baileyrd | proposal approved (D44); build cards #1597–#1601 approved (D45); #1597 signals in src/neuromod.rs (D46–D48); routing table, 21 routes in `Table::today()` (D74–D76, D83), 24 since D95; neuromod gain on by default, `Modulation::TUNED` = valence alarm 1.0, stress 0.25 (D81, D82; PR #67, stacked on #66); staged waking behind the table, off (D85, PR #68); mushroom route designed, off by default (D86); felt-taught mushroom (`Graft::FELT`) on by default, `Table::today()` 24 routes (D94, D95) | this one |
| World-physics network | docs/network | src/physics.rs, model.rs | baileyrd | stable | this one |
| Facing (five-box) and retention | docs/facing, docs/retention, docs/stiffness | src/facing.rs, gru.rs, eprop.rs, retention.rs, network.rs | baileyrd | closed / active (#707) | this one |
| Conversation (rung 4) | docs/conversation | none yet (build cards held, D148) | baileyrd | spec approved (D145); build held on Q29, M4, M5 | this one |
| Judging method | docs/judging | src/judge.rs | baileyrd | stable | this one |
| Early phases | docs/p1, docs/p2, docs/p3 | src/experiment.rs, adaptation.rs, relearn.rs | baileyrd | stable | this one |

Brain rule (D151): brain pieces default on once they break nothing; the quick learner is a reference, not a gate; audit in docs/brain/defaults.md.

## Live work (Mill Board, project `apprentice_ai`)
- #631 revisit default review done 2026-12-02: kept on (D72) · #707 wake/sleep consolidation (retention decayed −0.150; stiffness proposed, off, D34)
- #633 local rule that holds a fact across steps (local rules only, GRU+BPTT baseline, D33; non-local main learner is Q11, Nano's call, D35) · #544 network vs table strangers-for-home
- #444 learning-progress curiosity (built off by default, docs/curiosity, D164/D165; tuning on spent 101–110; judging and neuromod tie later) · #531 network phase (concept layer, network as map prior)
- Neuromod routes: PR #66 (routing table + neuromod routes, judged D81) and PR #67 (gain on by default, D82, D83), awaiting Nano's merge
- #1596 brain architecture (docs/brain, PR #56, D44) · #1597–#1601 build cards approved (D45); #1600 built regardless, step-1 note is a comparison only, needs #1597's reward signal (D49); #1601 step 1 proposes a 3D model, Nano picks before step 2

## Seeds
Used: 1–700 (main experiments), 1–160 and 201–210 (facing), 701–900 (hold, #633), 901–1000 and 1401–1500 (caregiver, #1598), 1001–1200 (retention), 1201–1400 (stiffness), 1501–1700 (staging, #1599), 1701–1900 (mushroom, #1600), 2001–2200 (judging calibration). Allocated: 1901–2000 and 2201–2300 (revisit review, #631, D67); 2301–2500 (gate re-judging, #1161, D71). Spent: 2501–2700 (neuromod routes judged once, D78, D81); 2701–2900 (mushroom felt teaching judged once, card #1701, D88–D90; judge run 47686846108, being spent from 2026-12-06). Allocated: 2901–3100 (adaptation check for the felt mushroom, card #1702, D92, D93; spent once its run starts). Spent: 3101–3300 (strangers-for-home rerun, card #544, Q6, D100, D101; judged once, run 47763510980, D102). Neuromod routes tuning looked at spent 101–110 (D77) and 111–120 (D80). Spent: 3301–3500 (hold re-judge with look merging, card #1184, D130, D131; judged once, run 47820201201). Spent: 3901–4100 (seasons world judged once, card #1708, D144, D149; run 47845399191). Spent: 4101–4300 (main's D40 clone learner without look merging judged once, card #633/#1184, Q34, D154, D155; run 47966092701). Spent: 3501–3700 (walls stage judged once, card #1164, D108, D159, D160; run 48145421441). Allocated: 4301–4500 (completion-net prior judged once, card #1189, Q36, D161–D163, D170, D171; run 48298818155). Next fresh: 4501+ (D154, D159; #511 reserves 4501–4700 in PR #94, D169; 3701–3900 stays reserved for #1165, D122). Allocated: 4701–4900 (clone forecast as prior, #1185 step 2, Q39, D176, D180, D181; allocated by Nano's OK 2026-12-10 23:00Z (D180), NOT spent: spent only when its judge run starts; judging on hold by Nano 2026-12-11, D185; #513's ask for the same block moved to 4901–5100, PR #97 D182–D184). Next fresh after that: 4901+ (5101+ once #513 takes 4901–5100).
