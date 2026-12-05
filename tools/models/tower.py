"""C68 launch-and-catch tower truss (Pad 2), as one closed solid.

Dimensions only from data/models/dimensions.yaml: height 480 ft (FAA PEA
2022, sourced), lightning rod 10 ft (same), side, corner columns, braces and
brace spacing from the Flight 15 still (photo estimates). Each face has a
horizontal member and one diagonal per bay; all members are boxes fused
into a single solid (closed mesh, no open faces). The black cladding
(FAA PEA) is a material, left to C70. Frame: z up, base at z = 0, tower
centred on the origin.

Usage: python -I tools/models/tower.py OUT_DIR
"""
import json
import math
import sys
from pathlib import Path

import yaml
from build123d import Unit, Align, Box, Cylinder, Location, Pos, export_gltf

root = Path(__file__).resolve().parents[2]
dims = yaml.safe_load(open(root / "data/models/dimensions.yaml"))["dimensions"]
d = lambda k: float(dims[k]["value"])

H = d("tower.height")
rod = d("tower.lightning_rod")
a = d("tower.side")
c = d("tower.column_width")
b = d("tower.brace_width")
bays = max(1, round(H / d("tower.brace_spacing")))
h = H / bays
half = (a - c) / 2

members = []
for sx in (-1, 1):
    for sy in (-1, 1):
        members.append(Box(c, c, H, align=(Align.CENTER, Align.CENTER, Align.MIN)).moved(Pos(sx * half, sy * half, 0)))
diag_len = math.hypot(2 * half, h)
diag_ang = math.degrees(math.atan2(h, 2 * half))
for k in range(bays + 1):
    z = min(k * h, H - b)
    for ang in (0, 90, 180, 270):
        members.append(Box(2 * half, b, b, align=(Align.CENTER, Align.CENTER, Align.MIN)).moved(Location((0, 0, z), (0, 0, ang)) * Pos(0, half, 0)))
    if k < bays:
        for ang in (0, 90, 180, 270):
            loc = Location((0, 0, z + h / 2), (0, 0, ang)) * Pos(0, half, 0) * Location((0, 0, 0), (0, 1, 0), diag_ang)
            members.append(Box(diag_len, b, b).moved(loc))
members.append(Cylinder(radius=b / 2, height=rod, align=(Align.CENTER, Align.CENTER, Align.MIN)).moved(Pos(0, 0, H)))
members.append(Box(a, a, b, align=(Align.CENTER, Align.CENTER, Align.MIN)).moved(Pos(0, 0, H - b)))

solid = members[0].fuse(*members[1:]).clean()
# Diagonal ends poke a few decimetres below the base: trim at ground level.
solid = solid - Box(4 * a, 4 * a, 10.0, align=(Align.CENTER, Align.CENTER, Align.MAX))
out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
export_gltf(solid, str(out / "tower_cad.glb"), binary=True, unit=Unit.M, linear_deflection=0.05, angular_deflection=0.3)
bb = solid.bounding_box(optimal=True)
verts, tris = solid.tessellate(0.05, 0.3)
key = [(round(v.X, 4), round(v.Y, 4), round(v.Z, 4)) for v in verts]
ids = {}
w = [ids.setdefault(k, len(ids)) for k in key]
edges = {}
for t in tris:
    a_, b_, c_ = (w[i] for i in t)
    for e in ((a_, b_), (b_, c_), (c_, a_)):
        e = tuple(sorted(e))
        edges[e] = edges.get(e, 0) + 1
info = {
    "height_with_rod": max(v.Z for v in verts),
    "base_z": min(v.Z for v in verts),
    "height_structure": H,
    "side_outer": max(v.X for v in verts) - min(v.X for v in verts),
    "bays": bays,
    "bay_height": h,
    "solids": len(solid.solids()),
    "is_valid": bool(solid.is_valid),
    "triangles": len(tris),
    "boundary_edges": sum(1 for n in edges.values() if n == 1),
    "nonmanifold_edges": sum(1 for n in edges.values() if n > 2),
}
json.dump(info, open(out / "tower.json", "w"), indent=1)
print(json.dumps(info))
