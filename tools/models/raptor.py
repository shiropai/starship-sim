"""C67 Raptor 3 sea-level and RVac 3 models with a quarter cut (for C38).

Nozzle: throat radius and area ratio from data/vehicle.yaml through
data/models/dimensions.yaml, so the exit radius is r_t sqrt(eps) exactly.
Bell length = bell_length_fraction x the 15-degree cone length of the same
area ratio, (sqrt(eps) - 1) r_t / tan 15 deg (NASA SP-8120 p. 12); the
bell wall is a paraboloid through the throat and exit (shape only; Rao
angles are not published). Above the throat the engine is an envelope of the
published 1.3 m diameter up to the published 2.9 m height (sea-level engine);
the RVac uses the same envelope with its longer bell. Wall thickness of the
nozzle shell is a display value, 1 % of the throat radius per side, recorded
in the JSON.

Usage: python -I tools/models/raptor.py OUT_DIR
"""
import json
import math
import sys
from pathlib import Path

import yaml
from build123d import (Unit, Align, Axis, Box, BuildLine, BuildPart, BuildSketch, Cylinder, Locations, Mode, Plane, Polyline,
                       Pos, make_face, revolve, export_gltf)

root = Path(__file__).resolve().parents[2]
dims = yaml.safe_load(open(root / "data/models/dimensions.yaml"))["dimensions"]
d = lambda k: float(dims[k]["value"])

rt = d("raptor3.throat_radius")
H = d("raptor3.height")
D = d("raptor3.diameter")
frac = d("raptor.bell_length_fraction")
wall = 0.01 * rt


def bell_profile(eps, n=40):
    re = rt * math.sqrt(eps)
    L = frac * (math.sqrt(eps) - 1) * rt / math.tan(math.radians(15))
    # paraboloid x = L (r^2 - rt^2) / (re^2 - rt^2), x down from the throat
    pts = [(rt + (re - rt) * i / n, -L * ((rt + (re - rt) * i / n) ** 2 - rt ** 2) / (re ** 2 - rt ** 2)) for i in range(n + 1)]
    return re, L, pts


def engine(eps):
    re, L, pts = bell_profile(eps)
    # Shell: outer wall offset by `wall`, revolved about z (profile in the x-z plane).
    outer = [(r + wall, z) for r, z in pts]
    inner = list(reversed(pts))
    with BuildPart() as p:
        with BuildSketch(Plane.XZ):
            with BuildLine():
                Polyline(*(outer + inner), close=True)
            make_face()
        revolve(axis=Axis.Z)
        # envelope above the throat, from z = 0 to the remaining height
        top = H - frac * (math.sqrt(d("raptor3.area_ratio")) - 1) * rt / math.tan(math.radians(15))
        Cylinder(radius=D / 2, height=top, align=(Align.CENTER, Align.CENTER, Align.MIN))
    return p.part, re, L, top


def quarter(part):
    bb = part.bounding_box()
    cut = Box(bb.size.X, bb.size.Y, bb.size.Z * 1.01, align=(Align.MIN, Align.MIN, Align.CENTER)).moved(Pos(0, 0, bb.center().Z))
    return part - cut


out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
info = {}
for name, key in (("raptor3_sl", "raptor3.area_ratio"), ("rvac3", "rvac3.area_ratio")):
    eps = d(key)
    part, re, L, top = engine(eps)
    export_gltf(part, str(out / f"{name}_cad.glb"), binary=True, unit=Unit.M, linear_deflection=0.002, angular_deflection=0.1)
    q = quarter(part)
    export_gltf(q, str(out / f"{name}_quarter_cad.glb"), binary=True, unit=Unit.M, linear_deflection=0.002, angular_deflection=0.1)
    bb = part.bounding_box()
    info[name] = {
        "area_ratio_input": eps,
        "throat_radius": rt,
        "exit_radius_geometry": max(abs(bb.min.X), abs(bb.max.X)) - wall,
        "bell_length": L,
        "envelope_height": top,
        "total_height": bb.size.Z,
        "max_diameter": bb.size.X,
        "wall_display_thickness": wall,
        "quarter_volume_fraction": q.volume / part.volume,
    }
json.dump(info, open(out / "raptor.json", "w"), indent=1)
print(json.dumps(info, indent=1))
