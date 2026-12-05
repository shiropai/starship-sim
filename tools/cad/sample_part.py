"""C63 sample part (M0 pipeline check): a parametric flanged ring and a hinge
pin built with build123d and exported to glTF (binary) in metres (1 unit =
1 m, ruling 21), as a named assembly: node "sample_part" with children
"ring" and "hinge_pin" (the pin's node origin is its pivot). Dimensions are
test geometry, not vehicle data: ring 1.0 m diameter, 0.4 m tall; pin
radius 0.05 m, length 0.3 m, pivot at (0.6, 0, 0.05) m.

Usage: python -I tools/cad/sample_part.py OUT.glb
"""
import sys

from build123d import Unit, Align, Axis, BuildPart, Compound, Cylinder, Hole, Location, Locations, Mode, PolarLocations, export_gltf


def build():
    with BuildPart() as part:
        Cylinder(radius=0.5, height=0.1, align=(Align.CENTER, Align.CENTER, Align.MIN))
        Cylinder(radius=0.3, height=0.4, align=(Align.CENTER, Align.CENTER, Align.MIN))
        Cylinder(radius=0.2, height=0.4, align=(Align.CENTER, Align.CENTER, Align.MIN), mode=Mode.SUBTRACT)
        with Locations((0, 0, 0.1)):
            with PolarLocations(0.4, 8):
                Hole(radius=0.03, depth=0.1)
    ring = part.part
    ring.label = "ring"
    with BuildPart() as pin:
        Cylinder(radius=0.05, height=0.3, align=(Align.CENTER, Align.CENTER, Align.MIN))
    p = pin.part
    p.label = "hinge_pin"
    p.location = Location((0.6, 0, 0.05))
    return Compound(label="sample_part", children=[ring, p])


if __name__ == "__main__":
    shape = build()
    ok = export_gltf(shape, sys.argv[1], binary=True, unit=Unit.M, linear_deflection=0.002, angular_deflection=0.2)
    if not ok:
        raise SystemExit("glTF export failed")
    bb = shape.bounding_box()
    print(f"sample part: volume {shape.volume:.6f} m^3, bbox {bb.size.X:.3f} x {bb.size.Y:.3f} x {bb.size.Z:.3f} m")
