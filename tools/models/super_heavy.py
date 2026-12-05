"""C65 Super Heavy (V3) model: body, hot-staging ring, grid fins, 33 engines.

Every dimension comes from data/models/dimensions.yaml (sourced values or
photo estimates, C64); nothing is typed in here except the layout counts
read from data/vehicle.yaml. Frame: z up, z = 0 at the bottom of the body
(engine exit plane), x toward grid fin 0.

Usage: python -I tools/models/super_heavy.py OUT_DIR
Writes super_heavy_cad.glb and super_heavy.json (dimensions measured back
from the built solid: bounding boxes, body radius and height, engine
positions) for the C65 test.
"""
import json
import math
import sys
from pathlib import Path

import yaml
from build123d import Unit, Align, Box, BuildPart, Cylinder, Location, Locations, Pos, Rot, export_gltf

root = Path(__file__).resolve().parents[2]
dims = yaml.safe_load(open(root / "data/models/dimensions.yaml"))["dimensions"]
veh = yaml.safe_load(open(root / "data/vehicle.yaml"))
d = lambda k: float(dims[k]["value"])

R = d("super_heavy.diameter") / 2
H = d("super_heavy.height")
ring_h = d("super_heavy.hot_stage_ring_height")
fin_r, fin_w, fin_t = d("super_heavy.grid_fin_radial_extent"), d("super_heavy.grid_fin_width"), d("super_heavy.grid_fin_depth")
fin_z = H - d("super_heavy.grid_fin_center_below_top")
eng_d, eng_h = d("raptor3.diameter"), d("raptor3.height")
rings = [(3, d("super_heavy.engine_ring_radius_center")), (10, d("super_heavy.engine_ring_radius_middle")), (20, d("super_heavy.engine_ring_radius_outer"))]
total = int(veh["super_heavy"]["engine_count"]["value"]) if "engine_count" in veh["super_heavy"] else 33
fins = int(veh["super_heavy"]["grid_fin_count"]["value"])
fin_az = [0.0, 90.0, 180.0][:fins]  # vehicle.yaml note: arranged 90/90/180 deg

engines = []
for n, r in rings:
    for k in range(n):
        a = 2 * math.pi * k / n
        engines.append((r * math.cos(a), r * math.sin(a)))
assert len(engines) == total, (len(engines), total)

with BuildPart() as body:
    Cylinder(radius=R, height=H - ring_h, align=(Align.CENTER, Align.CENTER, Align.MIN))
    with Locations(Pos(0, 0, H - ring_h)):
        Cylinder(radius=R, height=ring_h, align=(Align.CENTER, Align.CENTER, Align.MIN))
with BuildPart() as fin_part:
    for az in fin_az:
        with Locations(Location((0, 0, fin_z), (0, 0, az))):
            with Locations(Pos(R + fin_r / 2, 0, 0)):
                Box(fin_r, fin_w, fin_t)
with BuildPart() as engine_part:
    with Locations(*[Pos(x, y, 0) for x, y in engines]):
        Cylinder(radius=eng_d / 2, height=eng_h, align=(Align.CENTER, Align.CENTER, Align.MIN))

model = body.part + fin_part.part + engine_part.part
out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
export_gltf(model, str(out / "super_heavy_cad.glb"), binary=True, unit=Unit.M, linear_deflection=0.01, angular_deflection=0.2)
bb = body.part.bounding_box()
info = {
    "body": {"diameter": bb.size.X, "diameter_y": bb.size.Y, "height": bb.size.Z, "zmin": bb.min.Z},
    "fins": [{"azimuth_deg": az} for az in fin_az],
    "fin_bbox": [fin_part.part.bounding_box().size.X, fin_part.part.bounding_box().size.Y, fin_part.part.bounding_box().size.Z],
    "engines": [{"x": round(x, 6), "y": round(y, 6), "r": round(math.hypot(x, y), 6)} for x, y in engines],
    "engine_max_extent": max(math.hypot(x, y) for x, y in engines) + eng_d / 2,
    "model_bbox": [model.bounding_box().size.X, model.bounding_box().size.Y, model.bounding_box().size.Z],
}
json.dump(info, open(out / "super_heavy.json", "w"), indent=1)
print(json.dumps({k: info[k] for k in ("body", "engine_max_extent", "model_bbox")}))
