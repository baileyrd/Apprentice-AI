# 3D brain dashboard: step 1, choosing the model

Card #1601. Step 1 was this note: no code, no dependency, nothing embedded
(D45). Nano picked the model (D65, below); step 2, the page, is described at
the end. The producer, `staging --out DIR`, is on main (PR #59, D66).

## What the page will show

The input is the three CSVs that `staging --out DIR` writes (card #1599, PR #59,
merged; D58 and D61 landed with it, and D66 supersedes D61's text with the
implemented producer, headers and region spelling). `hold` has no staged mode.
This note defines no format of its own; the columns are those D66 records:

- `wakes.csv`: `seed,world,region,step,reason` (`birth`, `stuck`, `mastered`).
- `readings.csv`: `seed,world,region,step,error`.
- `flats.csv`: `seed,world,region,step,label`.

Regions in v1 are `Sight` and `Memory`. The rest are planned, not built.

## Candidates (licences read from each source on 2026-12-02; re-check at step 2)

| Model | Licence | Separable regions | Format and size | Notes |
|---|---|---|---|---|
| [Allen Human Reference Atlas 3D](https://community.brain-map.org/t/allen-human-reference-atlas-3d-2020-new) | CC BY 4.0 (since 2022-09-01), attribution only | 141 labelled structures, one mesh each after export | volume, exported to STL per region (ITK-SNAP), we convert to glTF | Best brain detail; needs a conversion step |
| [NIH 3D entry 20960](https://3d.nih.gov/entries/20960) (brain built from the Allen atlas) | CC BY (as listed) | 141 structures, mirrored to a whole brain | glTF/GLB offered | Ready-made; whether each region is its own mesh is **unconfirmed** |
| [BodyParts3D](https://dbarchive.biosciencedbc.jp/en/bodyparts3d/lic.html) | CC BY 4.0 now; older copies were CC BY-SA 2.1 Japan (share-alike) | one OBJ per anatomical part, central nervous system refined in release 3 | OBJ; whole-body zip 62 MB (part-of, 99% reduced) | Coarser lobes; must take the 4.0 copy to avoid share-alike |

## Module-to-region map

| Apprentice module | Brain region | Status |
|---|---|---|
| `sight` (facing learner) | occipital / visual cortex | built (D58) |
| `memory` (episodes, patterns) | hippocampus | built (D58) |
| drives | hypothalamus | not built |
| planning | prefrontal cortex | not built |
| language | Broca and Wernicke areas | not built |

Labels name a signal's role, not a feeling (D19). Neuromodulator signals
(#1597) could light brainstem nuclei later; not part of v1.

## Open choices for step 2 (not decided here)

- Inline the mesh in the single HTML file (like `dashboard.html`) or fetch it.
  Inlining makes file size matter, so a low-polygon export is needed.
- Load a 3D library from a CDN or inline it. The repo has only `serde` and
  `serde_json`; this note assumes no new Rust dependency.

## Decision

Nano picked the **Allen Human Reference Atlas 3D** (2026-12-02, D65). CC BY 4.0, so the page must credit the Allen Institute. Step 2 is below.

## Recommendation (as offered)

Allen Human Reference Atlas 3D, via NIH 3D if its regions turn out to be
separate meshes, else our own STL-to-glTF export. Why: CC BY 4.0 needs only a
credit line, and it names hippocampus and visual cortex as their own
structures, which are the two v1 regions. BodyParts3D is the fallback if
file size matters more than detail.

## Step 2: the page (built)

Reads the producer's output (PR #59, merged); without `runs/staging/*.csv`
the `brain` bin stops with the missing file's name.
CSV values are data: the page sets them with `textContent` only, never as
HTML, and colours come from a fixed palette keyed by label (unknown labels
read as awake).
Status colours come only from `flats.csv`; the wake reason is shown as text
and never as the region's own status.

- `tools/brain_mesh.py` makes `src/bin/brain.json` (855 kB) from the Allen
  annotation volume: one mesh each for sight (occipital gyri), memory
  (hippocampus), and ghosts for drives, planning and language, plus a faint
  whole-brain shell. It is a one-off dev script; its Python packages are not
  repo dependencies.
- Attribution (CC BY 4.0): the page footer links the atlas and the licence,
  names the version, and says the meshes are modified; `src/bin/brain.NOTICE.md`
  carries the same notice beside `brain.json`. The page loads nothing external;
  only those links point out.
- `cargo run --release --bin brain` reads `runs/staging/{wakes,readings,flats}.csv`
  as `staging --out DIR` writes them (columns `seed,world,region,step,...`;
  D61's text omitted `world`, the files are the truth) and writes one
  self-contained `runs/brain.html`. No library, no CDN: a small canvas
  renderer, drag to turn.
- A life selector and a step slider colour each region: asleep, awake,
  mastered, stuck, noise-limited, or not built, with its latest error.
- Mesh choices (disclosed): the Allen atlas has no calcarine label, so
  "sight" is the occipital pole and gyri plus the occipital fusiform; the
  ghosts are coarse on purpose to keep the page small.
- The page is about 4 MB with the 200-seed CSVs embedded (most of that is
  `readings.csv` and `flats.csv`); a later change could keep only the lives
  shown.
