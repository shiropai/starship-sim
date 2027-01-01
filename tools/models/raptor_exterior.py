"""C122, first part: Raptor 3 and RVac 3 exterior (build123d).

Reads data/models/dimensions.yaml and data/models/engine_exterior.yaml, which
say for every size whether it is sourced, estimated on a photo, a convention or
schematic. Writes one glTF per engine with the nodes nozzle, chamber, powerhead
and mount_block below a node named after the engine.

Usage: python -I tools/models/raptor_exterior.py OUT_DIR
"""
import json
import math
import sys
from pathlib import Path

import yaml
from build123d import Axis, BuildLine, BuildPart, BuildSketch, Compound, Plane, Polyline, Pos, Unit, export_gltf, make_face, revolve

ROOT = Path(__file__).resolve().parents[2]
CONTOUR_POINTS = 64
ARC_POINTS = 12
# Largest distance between a drawn chord and the true surface [m], and between
# the directions of neighbouring facets [rad].
CHORD = 0.0005
FACET = 0.1


def load(name):
    with open(ROOT / "data/models" / name) as f:
        return yaml.safe_load(f)


def contour(throat, area_ratio, length, initial, final, radius):
    """Canted parabola of NASA SP-8120 figure 5: (distance from the throat, radius)."""
    exit_radius = throat * math.sqrt(area_ratio)
    arc = [(radius * math.sin(a), throat + radius * (1 - math.cos(a))) for a in (initial * i / ARC_POINTS for i in range(ARC_POINTS + 1))]
    (x0, r0), (t0, t1) = arc[-1], (math.tan(initial), math.tan(final))
    # Where the two end tangents meet: the middle control point of the parabola.
    xm = (exit_radius - r0 + t0 * x0 - t1 * length) / (t0 - t1)
    rm = r0 + t0 * (xm - x0)
    if not x0 < xm < length:
        raise ValueError("the end tangents do not meet between throat and exit")

    def at(s):
        weights = ((1 - s) ** 2, 2 * s * (1 - s), s ** 2)
        return tuple(sum(w * p for w, p in zip(weights, ps)) for ps in ((x0, xm, length), (r0, rm, exit_radius)))

    return arc + [at(i / CONTOUR_POINTS) for i in range(1, CONTOUR_POINTS + 1)]


def turned(points, label, z):
    """Closed (radius, height) outline turned about Z, node origin at height z."""
    with BuildPart() as part:
        with BuildSketch(Plane.XZ):
            with BuildLine():
                Polyline(*points, close=True)
            make_face()
        revolve(axis=Axis.Z)
    solid = part.part
    solid.label = label
    return Pos(0, 0, z) * solid


def solid_of(rows, label, z):
    return turned([(0, rows[0][1]), *rows, (0, rows[-1][1])], label, z)


def engine(name, dims, spec):
    def size(key):
        return float(dims[key]["value"])

    own, curve, free = spec["engines"][name], spec["contour"], spec["schematic"]
    throat, area_ratio, height = size("raptor3.throat_radius"), size(own["area_ratio"]), size(own["height"])
    length = size("raptor.bell_length_fraction") * (math.sqrt(area_ratio) - 1) * throat / math.tan(math.radians(15))
    wall = free["wall_over_throat"] * throat
    top = own["pivot_below_top_m"]["value"]
    exit_z, throat_z = top - height, top - height + length
    block, block_radius = own["block_height_m"]["value"], own["block_diameter_m"]["value"] / 2
    upper = top - block - throat_z
    chamber = free["chamber_share_of_upper_length"] * upper
    big, wide = free["chamber_radius_over_throat"] * throat, free["powerhead_radius_over_throat"] * throat
    points = contour(throat, area_ratio, length, *(math.radians(curve[k][name]) for k in ("initial_angle_deg", "exit_angle_deg")),
                     curve["downstream_radius_over_throat"] * throat)
    inner = [(r, length - x) for x, r in points]
    outer = [(r + wall, z) for r, z in reversed(inner)]
    slope = big - throat
    head = upper - chamber
    parts = [
        turned(inner + outer, "nozzle", exit_z),
        solid_of([(throat + wall, 0), (big, slope), (big, chamber)], "chamber", throat_z),
        solid_of([(big, 0), (wide, 0.15 * head), (wide, 0.75 * head), (block_radius, head)], "powerhead", throat_z + chamber),
        solid_of([(block_radius, 0), (block_radius, block)], "mount_block", top - block),
    ]
    return Compound(label=name, children=parts)


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    dims, spec = load("dimensions.yaml")["dimensions"], load("engine_exterior.yaml")
    for name in spec["engines"]:
        shape = engine(name, dims, spec)
        if not export_gltf(shape, str(out / f"{name}_exterior_cad.glb"), binary=True, unit=Unit.M, linear_deflection=CHORD, angular_deflection=FACET):
            raise SystemExit(f"{name}: glTF export failed")
        box = shape.bounding_box()
        print(json.dumps({"engine": name, "size_m": [box.size.X, box.size.Y, box.size.Z]}))


if __name__ == "__main__":
    main()
