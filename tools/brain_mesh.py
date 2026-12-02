#!/usr/bin/env python3
"""One-off: build src/bin/brain.json from the Allen Human Reference Atlas 3D.

Dev tool, not a build step (numpy, scikit-image, nibabel are not repo
dependencies). Atlas: Allen Human Reference Atlas - 3D, 2020, v1.0.0, CC BY 4.0,
https://download.alleninstitute.org/informatics-archive/allen_human_reference_atlas_3d_2020/version_1/

usage: brain_mesh.py annotation.nii.gz ontology.json OUT.json
ontology.json: https://api.brain-map.org/api/v2/structure_graph_download/16.json
"""
import json
import sys

import nibabel as nb
import numpy as np
from scipy.ndimage import gaussian_filter
from skimage.measure import marching_cubes

# region -> (module it stands for, structure acronyms, stride). Modules not
# built are None. Stride is the marching-cubes step in 0.5 mm voxels: small
# regions keep detail, big ones are coarse so the page stays small.
GROUPS = {
    "sight": ("sight", ["OP", "SOG", "IOG", "FuGo"], 4),
    "memory": ("memory", ["HiH", "HiB", "HiT"], 2),
    "drives": (None, ["HTH"], 2),
    "planning": (None, ["SFG", "MFG"], 5),
    "language": (None, ["IFG", "STG"], 4),
}
SHELL_STEP = 10
UNIT = 4  # stored integers are quarter millimetres


def acronyms(node, out):
    out[node["acronym"]] = node["id"]
    for c in node.get("children", []):
        acronyms(c, out)
    return out


def mesh(mask, affine, step):
    v, f, _, _ = marching_cubes(gaussian_filter(mask.astype(np.float32), 1.0), 0.5, step_size=step)
    v = nb.affines.apply_affine(affine, v)
    return np.round(v * UNIT).astype(np.int32).ravel().tolist(), f.ravel().tolist()


def main(vol, ont, out):
    img = nb.load(vol)
    a = np.asarray(img.dataobj)
    ids = acronyms(json.load(open(ont))["msg"][0], {})
    regions = []
    for name, (module, accs, step) in GROUPS.items():
        missing = [x for x in accs if x not in ids]
        assert not missing, missing
        mask = np.isin(a, [ids[x] for x in accs])
        assert mask.any(), name
        v, f = mesh(mask, img.affine, step)
        regions.append({"name": name, "module": module, "structures": accs, "v": v, "f": f})
    v, f = mesh(a > 0, img.affine, SHELL_STEP)
    json.dump({"scale": 1 / UNIT, "shell": {"v": v, "f": f}, "regions": regions}, open(out, "w"), separators=(",", ":"))


if __name__ == "__main__":
    main(*sys.argv[1:4])
