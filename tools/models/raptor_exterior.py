"""C122: Raptor 3 and RVac 3 exterior, as a close-up model and three levels of detail.

Reads data/models/dimensions.yaml and data/models/engine_exterior.yaml, which say for
every size whether it is sourced, estimated on a photo, a convention or schematic.
Writes for each engine NAME_exterior.glb (close-up) and NAME_exterior_lod0, 1 and 2.glb,
each of the three with a normal map (LEVEL_normal.png) made from the close-up model:
named parts below a node named after the engine, with normals, tangents, one texture
layout for all four, the basis of every shape, and in `extras` of the engine the largest
distance between the level and the close-up model (error_m). All four name the picture
NAME_exterior_ao.png, which tools/blender/bake_ao.py bakes from the close-up file.

Usage: python -I tools/models/raptor_exterior.py OUT_DIR
"""
import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import materials  # noqa: E402
import pictures  # noqa: E402
import shells  # noqa: E402

ROOT = materials.ROOT
CONTOUR_POINTS = 64
ARC_POINTS = 12
CLOSEUP_CHORD = 0.001       # m
STEP = 0.01                 # m, between the places where the whole engine is measured
# Chords that are tried for a part, as shares of the allowed distance, flattest first.
CHORDS = [x / 10 for x in range(24, 4, -1)]


def load(name):
    return materials.load(ROOT / "data/models" / name)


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


def polar(radius, degrees):
    return radius * math.cos(math.radians(degrees)), radius * math.sin(math.radians(degrees))


class Engine:
    """Shapes of one engine in metres from the throat, z towards the vehicle."""

    def __init__(self, name, dims, spec):
        def size(key):
            return float(dims[key]["value"])

        own, curve, free = spec["engines"][name], spec["contour"], spec["schematic"]
        self.name, self.spec, self.free = name, spec, free
        self.throat, area_ratio, height = size("raptor3.throat_radius"), size(own["area_ratio"]), size(own["height"])
        self.length = size("raptor.bell_length_fraction") * (math.sqrt(area_ratio) - 1) * self.throat / math.tan(math.radians(15))
        self.wall = free["wall_over_throat"] * self.throat
        self.pivot = height - own["pivot_below_top_m"]["value"] - self.length      # above the throat
        self.top = height - self.length
        self.block = self.top - own["block_height_m"]["value"]
        self.block_radius = own["block_diameter_m"]["value"] / 2
        points = contour(self.throat, area_ratio, self.length, *(math.radians(curve[k][name]) for k in ("initial_angle_deg", "exit_angle_deg")),
                         curve["downstream_radius_over_throat"] * self.throat)
        self.inner = [(r, -x) for x, r in points]
        self.parts = [n for n, v in spec["nodes"].items() if name in v.get("engines", [name])]

    def bell(self, z):
        """Outer radius of the bell at a height below the throat."""
        return float(np.interp(-z, [-h for _, h in self.inner], [r for r, _ in self.inner])) + self.wall

    def nozzle(self, s):
        outer = [(r + self.wall, z) for r, z in reversed(self.inner)]
        return s.turned(outer + self.inner, closed=True)

    def chamber(self, s):
        big, low = self.free["chamber_radius_over_throat"] * self.throat, self.throat + self.wall
        top = self.free["chamber_top"] - 0.001          # the plate lies on it
        bulges = [p for b in self.free["chamber_bulges"] for p in shells.arc((big, b["height"]), b["thickness"], -90.0, 90.0)]
        return s.turned([(0, 0), (low, 0), (big, big - self.throat), *bulges, (big, top), (0, top)])

    def manifolds(self, s):
        m, r, thin = self.free["manifold"], self.free["bell_ring"][self.name], self.free["thin_pipes"]
        around = self.bell(r["height"])
        s.ring(m["radius"], m["height"], m["thickness"]).ring(around, r["height"], r["thickness"])
        for a in thin["angles_deg"]:
            s.tube([(*polar(m["radius"] + 0.5 * m["thickness"], a), m["height"]), (*polar(around + 0.5 * r["thickness"], a), r["height"])], 0.1, thin["radius"])
        return s

    def powerhead(self, s):
        plate, main = self.free["plate"], self.free["main_unit"]
        outline = main["outline"]
        s.plate(plate["circles"], plate["low"], plate["high"])
        return s.turned([(0, outline[0][1] - 0.001), (outline[0][0], outline[0][1] - 0.001), *outline[1:], (self.block_radius, self.block), (0, self.block)])

    def side_unit(self, s):
        side = self.free["side_unit"]
        plate = self.free["plate"]
        for outline, low, high in ((side["above"], plate["high"] - 0.001, None), (side["below"], None, plate["low"] + 0.001)):
            line = [list(p) for p in outline]
            line[0][1] = low if low is not None else line[0][1]
            line[-1][1] = high if high is not None else line[-1][1]
            s.turned([(0, line[0][1]), *line, (0, line[-1][1])], (side["x"], 0.0))
        return s.tube(side["end"]["corners"], side["end"]["bend"], side["end"]["radius"])

    def pipe(self, s):
        p = self.free["pipe"]
        return s.tube(p["corners"], p["bend"], p["radius"])

    def lugs(self, s):
        g = self.free["lugs"][self.name]
        for a in g["angles_deg"]:
            s.plate([(*polar(g[k], a), g["radius"]) for k in ("from", "to")], *g["height"])
        return s

    def stiffeners(self, s):
        g = self.free["stiffeners"][self.name]
        for i in range(g["count"]):
            z = -self.length * (g["first"] + (g["last"] - g["first"]) * i / (g["count"] - 1))
            low, high, deep, out = z - g["width"] / 2, z + g["width"] / 2, self.bell(z) - self.wall / 2, self.bell(z) + g["depth"]
            s.turned([(out, low), (out, high), (deep, high), (deep, low)], closed=True, thickness=g["depth"])
        return s

    def mount_block(self, s):
        r = self.block_radius
        return s.turned([(0, self.block + 0.0005), (r, self.block + 0.0005), (r, self.top), (0, self.top)])

    def draw(self, part, chord, thin=0.0):
        return getattr(self, part)(shells.Shell(chord, thin))

    def level(self, limit):
        """The parts at one level: each with the flattest faces that keep it within
        `error_m` of the close-up model, without what is thinner than half of that."""
        thin = limit["error_m"] / 2
        return {n: self.coarsest(n, limit["error_m"], thin) for n in self.parts}

    def coarsest(self, part, error, thin):
        fine = surface(self.draw(part, CLOSEUP_CHORD, thin))
        if fine is None:
            return self.draw(part, error, thin)
        for share in CHORDS:
            shape = self.draw(part, share * error, thin)
            if shells.farthest(np.unique(fine.reshape(-1, 3).round(7), axis=0), surface(shape)) <= error:
                return shape
        raise ValueError(f"{self.name}: no {part} within {error} m")

    def origin(self, part):
        return (0.0, 0.0, {"nozzle": -self.length, "mount_block": self.block}.get(part, 0.0))


def surface(shape):
    """Corners of the triangles of a part (n, 3, 3), from the throat; None if all is left out."""
    drawn = shells.arrays(shape, [(0.0, 0.0, 1.0, 1.0, False)] * len(shape.grids))
    return drawn and drawn[0][:, :3][drawn[1]]


def write(file, e, shapes, places, look, extras, images):
    """One glTF file with the attachment point as its origin; triangles of every part."""
    rest, parts, count = iter(places), {}, {}
    pivot = np.array([0.0, 0.0, e.pivot])
    for n, s in shapes.items():
        drawn = shells.arrays(s, [next(rest) for _ in s.grids])
        if drawn is None:
            continue
        vertices, triangles = drawn
        vertices[:, :3] -= pivot
        parts[n] = (np.array(e.origin(n)) - pivot, (vertices, triangles), {k: e.spec["nodes"][n][k] for k in ("label", "basis", "note")})
        count[n] = len(triangles)
    material, = {e.spec["nodes"][n]["material"] for n in parts}
    shells.write_glb(file, e.name, parts, look[material], extras, images)
    return count


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    dims, spec = load("dimensions.yaml")["dimensions"], load("engine_exterior.yaml")
    look = {n: {"name": n, **materials.values(n)} for n in {v["material"] for v in spec["nodes"].values()}}
    for name in spec["engines"]:
        e = Engine(name, dims, spec)
        whole = {n: e.draw(n, CLOSEUP_CHORD) for n in e.parts}
        places = shells.shelves([g[4] for s in whole.values() for g in s.grids])
        fine = shells.points_on(np.concatenate([surface(s) for s in whole.values()]), STEP)
        for level, limit in spec["levels"].items():
            shapes = whole if level == "closeup" else e.level(limit)
            error = 0.0 if level == "closeup" else shells.farthest(fine, np.concatenate([c for c in map(surface, shapes.values()) if c is not None]))
            file = out / (f"{name}_exterior.glb" if level == "closeup" else f"{name}_exterior_{level}.glb")
            images, turned = {"occlusionTexture": f"{name}_exterior_ao.png"}, 0.0
            if level != "closeup":
                images["normalTexture"] = f"{file.stem}_normal.png"
                grids = [[g for s in model.values() for g in s.grids] for model in (shapes, whole)]
                picture, turned = pictures.normal_map(spec["pictures"]["normal_px"], *grids, places, shells.tangents, shells.GAP)
                pictures.write_png(out / images["normalTexture"], picture)
            count = write(file, e, shapes, places, look, {"level": level, "error_m": round(error, 5)}, images)
            print(json.dumps({"engine": name, "level": level, "triangles": count, "error_m": round(error, 5), "normal_map_deg": round(turned, 1), "bytes": file.stat().st_size}))
            if sum(count.values()) > limit["triangles"] or len(count) > limit["parts"]:
                raise SystemExit(f"{name} {level}: over the limit")


if __name__ == "__main__":
    main()
