# Brain pieces: defaults audit (card #1722, D151)

Rule (Nano, 2026-12-07, D151): the brain is the architecture, not a
candidate on trial. A brain piece is on by default once it breaks nothing.
The quick learner (plain, table or baseline learner) is a reference number,
never a gate. Pieces are judged on long-run measures: lasting learning,
adapting to a changed world, not forgetting. A miss means fix the piece,
not drop it. "Breaks nothing" still includes the home-test limit (D15) and
no-regression on baseline sleeps and meals. Each flip is its own PR with
Nano's OK (D1); this card flips nothing. Marks already pinned stand (D13, D69).

Audit of `main` at 70d6156 (code defaults read from `Recall::default`,
`Drives::default`, `Setting::from`, `Table::today`).

## Already on
Revisit 1/128 (D72), patterns network (D5), neuromod gain `Modulation::TUNED`
(D82), felt-taught mushroom `Graft::FELT` (D94), 24 routes in `Table::today()`.

## Off by default

| Piece | Turn on now? | What it breaks / what is missing | Fix card |
|---|---|---|---|
| Active-memory gate (`Recall::gate`) | Not yet | Re-judged and missed (D73): no-regressions mark failed. Diary −88%, barren sleeps halve, home test −17% wrong. Harm: false hopes with network patterns (1.7 → 19.6). | None. Needs one (fair mix is the lead). |
| Completion-net prior (`Recall::completion`) | Not yet | Built off by default (card #1189, D161-D163); tuned on spent 101-110, judging waits on Nano's seed OK (Q36). See docs/network § Prior. | Judge once on 4301-4500, then a flip PR. |
| Fair mix (`Recall::fair_mix`) | Not yet | Removes false hopes, but bush sleeps rise (PR #24). | None. Needs one: keep the fair order, recover bush sleeps. |
| Map replay budget (`replay_budget`) | Candidate | Replays −73%, nothing lost (PR #23); left off only because nothing needed the saving. Judged under old rules, not long-run measures. | None. Ask Nano for a flip PR. |
| Network replay (`net_replay`) | No (fix built in PR #104, off by default; flip is its own PR, D194) | Missed the pinned marks (docs/sleep-net): bush sleeps +41% [+29%, +54%] (+48% [+36%, +60%] with the map budget), barren false hopes +1,986% (+1,358%). Barren sleeps −52%. | Fix built in PR #104 (`Recall::net_boost`, `fixed_net()`, D191), marks pinned in docs/net-fix/README.md (D192). Not judged: 5101-5300 is not a fresh pre-approved block (overlaps #103's run; partial run unread, D193); a new block needs Nano's OK. Flip is its own PR (D194) and waits on a judged result on that block. |
| Stiffness (`hold_stiffness`) | Not in the grid apprentice | All 3 marks met (D34), but it exists only in the facing and retention harness. | #1165 (forgetting with clones), #1185 (clones in grid) |
| Clone learner (hold a fact, #633) | No | Not in the grid apprentice yet. #633 met with main's learner on 4101–4300 (D156); walls marks open. | #1185, #1164 |
| Look merging (merge 0.5) | No | Code never merged: PR #84 closed unmerged (D154). Judged met on 3301–3500, but the longer life carried it (D152). | #1184 |
| Staged waking (D85) | Not yet | Plumbing only: byte-identical, no behaviour judged. | None. Needs a card to judge it on long-run measures. |
| Caregiver, mentor, language, trust, peers | Per D44 | Mentor and peer work is parked (D4); needs-only caregiver allowed from day one (D44). Not a defaults question until D4 lifts. | #531, M4 (#1138) |
| Walls stage, seasons world | n/a | Worlds, not brain pieces; off so existing worlds stay byte-identical (D30). | #1164, #1708 |

## Open cards with a beat-the-baseline gate
Read as of 2026-12-07. Reworded or flagged for Nano; card edits are Nano's
to approve (Mill Board writes are not made from this card).
- **#1185 clones in grid apprentice**: "Judge against the hand-coded apprentice (D28)". Flag: under D151 the hand-coded apprentice is a reference, not a gate; replace with long-run measures (D28's benchmark applies to the D7 concept-stripping track only).
- **#444 curiosity**: "revisit 1/128 is the baseline any new curiosity drive is judged against (D26)". Flag: keep as a reference; gate on adaptation, lasting learning, and no regression on sleeps.
- **#1221 barren structure**: "beats a newborn and a pure patroller". Flag: these are controls, not the quick learner; keep, but a miss means fix.
- **#1194 signals**: "cooperating pairs beat silent pairs". Flag: a control, keep; a miss means fix.
- **#1184, #511, #513, #518, #1187, #1189, #1191, #1193**: baseline wording is "no regression in baseline sleeps" or a ceiling comparison, which D151 keeps. No change.
