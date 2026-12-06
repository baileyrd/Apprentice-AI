# Why the mushroom route starves the apprentice

Diagnostic only (thread follow-up to PR #69, D86). Spent seeds 101–110, bush
life, 20,000 steps; no fresh seeds (next fresh stays 2701+), no defaults
changed, the mushroom itself not judged.

`cargo run --release --bin mushroom_why` (about 13 minutes)

## Suspected cause (from PR #69)

Optimistic eat slots give negative rewards, and depression-only weights
never recover.

## Verdict: confirmed, with one refinement

The damage comes almost entirely from **futile eats** (eating where nothing
is) early in life, not from meals.

| Arm | Meals | Sleeps |
|---|---|---|
| Mushroom off | 1,489.7 | 25.7 |
| Mushroom on (every route, as `mushroom_grid`) | 789.5 | 390.7 |
| On, route 23 (reward) cut: drive stays 0 | 1,489.7 | 25.7 |

Means over seeds 101–110. "On" matches PR #69 exactly. Cutting only the
reward route gives back the "off" life step for step (same meals and sleeps
on every seed), so the cause is what the mushroom learns, not its wiring.

What the trace shows (sums over 10 seeds; full table in the run output):

1. **Every reward it learns from is negative.** All 7,943 eats it learned
   from sent a reward below 0; none was positive. Every eat slot starts at
   `optimism` 25. A futile eat feels about −1, so its error is about −26,
   or −0.86 after `/ scale`. A meal feels about +24 against 25, then the
   slot creeps down toward the true value from above with rate 0.2 and
   never crosses it, so a meal's error stays a tiny negative forever.
2. **So only approach weights move.** Avoid weights are exactly 1.000 at the
   end of every window on every seed; approach falls to a mean of 0.962.
   No weight reaches 0, but nothing ever raises one either.
3. **Futile eats did 96% of it.** Approach weight lost, summed over units:
   183.9 on 48 futile eats versus 7.2 on all meals, almost all in the first
   2,000 steps. One futile eat cuts its 250 active units by 17%; one meal by
   about 0.04%.
4. **A small loss gives a large drive.** Drive is `(a − v) / (a + v)`, a
   ratio, so a 4% mean loss concentrated on the units food views share
   gives a drive of −0.13 on food by step 2,000 and −0.16 by step 20,000.
   At weight 1.0 that outweighs `Eat`'s value (`hunger × eat / scale`,
   at most about 1) unless the apprentice is very hungry.
5. **Behaviour.** Standing on food, it eats 19–33% of the time with the
   mushroom on versus 85–93% off, so it sleeps 15× as often.

## Is a fix worth a follow-up card?

Yes. The learner is doing what it was built to do; the grid feeds it a
reward that can only be negative. Candidate fixes, none tried here:

- **Reward**: teach the mushroom from what was felt (meal or nothing), not
  from the optimistic forecast error, or skip learning until the eat slot
  has settled.
- **Recovery**: let weights relax back toward 1 (potentiation), so an early
  mistake fades.
- **Readout**: scale the drive like other values (`/ scale`) or lower
  `weight`, so it nudges `Eat` instead of overriding it.

The first goes at the cause; the other two only soften it. Any of them is a
change to D86's wiring and needs its own pinned marks; judging it on
learning needs fresh seeds (2701+).

Follow-up: card #1701, docs/mushroom-felt (teach from felt, D87/D88).
