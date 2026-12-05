"""C66 Ship (V3) model: body with nose, two forward and two aft flaps, and
the windward tile zone. Dimensions only from data/models/dimensions.yaml
(sourced or photo estimates, C64). Frame: z up, z = 0 at the base, +x is
windward (the tiled side), flaps extend along +-y.

Usage: python -I tools/models/ship.py OUT_DIR
Writes ship_cad.glb and ship.json for the C66 test.
"""
import json
import math
import sys
from pathlib import Path

import yaml
from build123d import Unit, Align, Box, BuildPart, BuildSketch, Cone, Cylinder, Locations, Mode, Plane, Polygon, Pos, extrude, export_gltf

root = Path(__file__).resolve().parents[2]
dims = yaml.safe_load(open(root / "data/models/dimensions.yaml"))["dimensions"]
veh = yaml.safe_load(open(root / "data/vehicle.yaml"))
d = lambda k: float(dims[k]["value"])

R = d("ship.diameter") / 2
H = d("ship.height")
nose = d("ship.nose_length")
t = d("ship.flap_thickness")
flaps = {
    "forward": (d("ship.forward_flap_root"), d("ship.forward_flap_span"), d("ship.forward_flap_tip")),
    "aft": (d("ship.aft_flap_root"), d("ship.aft_flap_span"), d("ship.aft_flap_tip")),
}
tile_arc = math.radians(d("ship.tile_arc_deg"))
count = int(veh["ship"]["flap_count"]["value"])

with BuildPart() as body:
    Cylinder(radius=R, height=H - nose, align=(Align.CENTER, Align.CENTER, Align.MIN))
    with Locations(Pos(0, 0, H - nose)):
        Cone(bottom_radius=R, top_radius=0.0, height=nose, align=(Align.CENTER, Align.CENTER, Align.MIN))


def flap(root, span, tip, z_top, side):
    # Trapezoid in the y-z plane: root along the body edge, tip edge parallel.
    y0 = side * R
    pts = [(y0, z_top), (y0, z_top - root), (y0 + side * span, z_top - root), (y0 + side * span, z_top - root + tip)]
    with BuildPart() as p:
        with BuildSketch(Plane.YZ):
            Polygon(*pts, align=None)
        extrude(amount=t / 2, both=True)
    return p.part


parts = []
fwd_top = H - nose  # forward flaps end where the nose begins (photo: root ends at the nose curve)
for side in (1, -1):
    parts.append(flap(*flaps["forward"], fwd_top, side))
    parts.append(flap(*flaps["aft"], flaps["aft"][0], side))
assert len(parts) == count
model = body.part
for p in parts:
    model = model + p
out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
export_gltf(model, str(out / "ship_cad.glb"), binary=True, unit=Unit.M, linear_deflection=0.01, angular_deflection=0.2)
bb = body.part.bounding_box()
fb = [p.bounding_box() for p in parts]
info = {
    "body": {"diameter": bb.size.X, "diameter_y": bb.size.Y, "height": bb.size.Z},
    "flaps": [{"zmin": b.min.Z, "zmax": b.max.Z, "ymin": b.min.Y, "ymax": b.max.Y, "xmin": b.min.X, "xmax": b.max.X} for b in fb],
    "tile_zone": {"center_azimuth_deg": 0.0, "arc_deg": math.degrees(tile_arc), "side": "+x (windward)"},
}
json.dump(info, open(out / "ship.json", "w"), indent=1)
print(json.dumps(info["body"]), len(parts), "flaps")
