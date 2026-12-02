# Notice for `brain.json`

`brain.json` is a derived work of the **Allen Human Reference Atlas – 3D, 2020
(version 1.0.0)**, © Allen Institute for Brain Science, licensed under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
([legal code](https://creativecommons.org/licenses/by/4.0/legalcode.en)).

- Atlas: <https://community.brain-map.org/t/allen-human-reference-atlas-3d-2020-new/405>
- Data: <https://download.alleninstitute.org/informatics-archive/allen_human_reference_atlas_3d_2020/version_1/>

**Modified.** Selected structures (occipital gyri and occipital fusiform for
sight, the hippocampus for memory, coarse regions for drives, planning and
language) were extracted from the annotation volume, smoothed and converted to
simplified triangle meshes by marching cubes at a coarse step size, and a faint
whole-brain shell was added. Coordinates are in millimetres, centred. `tools/brain_mesh.py` is the
exact conversion. The Allen Institute does not endorse this work.

CC BY 4.0 covers only the atlas-derived mesh data in `brain.json`, including
the copy embedded in `runs/brain.html`. It does not cover the rest of this
repository or the page's own code, which stay under the repository's licence.
