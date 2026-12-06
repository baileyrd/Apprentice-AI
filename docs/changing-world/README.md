# Changing-world check (card #1702)

Does the felt-taught mushroom (docs/mushroom-felt, D87–D90) still help, or
at least not hurt, when the world changes partway through a life? The #1701
judgment read one life (sleeps, meals); Nano's concern (D89) is that a
learner with weights that only fall might trade a short-term gain for a
long-term cost. Design D92; Nano chose this check before any default flip
(D91). The mushroom stays off by default; nothing here flips a default (D1).
A miss reads as "not yet", never as grounds to drop the brain.

## Harness

`adaptation::run` (phases 2–3), world `life::bushes()` (bushes regrow in
place after 30 steps). Each life: 20,000 warm-up steps (the `mushroom_why`
bush life, so the mushroom has settled), then the change, then 10,000 steps.
`floor_window` 1,000, `trail` 100 (defaults). Two changes:

- **F**: all the food moves (`Change::Food`): which views pay changes.
- **W**: half the walls move (`Change::Walls`): the view context changes.

Arms, paired per seed: **M** = mushroom on (no table, `Teach::Felt`, weight
1.0, seed = life seed ^ 0x6b65_6e79) vs **P** = off; both
`Drives::default()`, `Recall::default()`; one fresh mind per seed, change and
arm, built as `life::Setting` builds it. Nothing is tuned (no knob).

## Marks (pinned before any run)

Judged once on 200 fresh seeds **2901–3100**, Nano's OK given (D93); smoke on
spent 101–102. D12: paired (x+1)/(b+1), geometric mean, 90% interval, raw
M − P beside each %. Step counts are after the change. Six guards, no
headline:

1. F steps to adapt (`recovery.both`; never = 10,001) ≤ +10%.
2. F sleeps in steps 1–2,000 ≤ +10%.
3. F meals in steps 1–2,000 ≥ −10%.
4. F sleeps in steps 8,001–10,000 ≤ +10% (the long-term cost).
5. W steps to adapt ≤ +10%.
6. W sleeps in steps 1–2,000 ≤ +10%.

**Reading**: all met → the concern is not borne out on these changes; the
flip may be offered to Nano in its own PR (D1, D89). Any missed or unclear →
stays off, "not yet"; offer the held-back recovery mechanism (D87 candidate
2) as the next step, with its own marks. If mark 1 or 2 has its upper end
below 0, also report "pulls ahead after the change".

D15 is not re-read (no home test here); D88's met home test stands.

Reported, not marked: futile eats per 2,000-step window after each change;
steps to first meal after F; never-adapted seeds per arm; recovery by
surprise alone and by map alone; mean approach and avoid weights at the
change and at the end, share of weights at 0; P's share of seeds at the
100-step floor (if most are, mark 1 is uninformative: read 2–4).

Not used: A/B/A relearn savings (pulled back 2026-10-28); bush then barren
(already D88's barren test).

## Code

- `adaptation::run_watched`: `run` with a per-step watch; `run` calls it
  with a no-op (as `life::live_watched`).
- `life::Setting::mind` public.
- Bin `mushroom_adapt --range LIST`: a reading only for exactly 2901–3100,
  else a smoke run with no reading, as `mushroom_felt`.

Byte-identity guards: `adapt --change walls` and `--change food` stdout and
output files identical to main; golden hashes unchanged; `mushroom_felt`
smoke on 101–102 identical.

## Results

Not run yet.
