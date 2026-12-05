"""C63 sample part: a parametric flanged ring built with build123d and
exported to glTF (binary). Dimensions are test geometry, not vehicle data.

Usage: python -I tools/cad/sample_part.py OUT.glb
"""
import sys

from build123d import Align, Axis, BuildPart, Cylinder, Hole, Locations, Mode, PolarLocations, export_gltf


def build():
    with BuildPart() as part:
        Cylinder(radius=0.5, height=0.1, align=(Align.CENTER, Align.CENTER, Align.MIN))
        Cylinder(radius=0.3, height=0.4, align=(Align.CENTER, Align.CENTER, Align.MIN))
        Cylinder(radius=0.2, height=0.4, align=(Align.CENTER, Align.CENTER, Align.MIN), mode=Mode.SUBTRACT)
        with Locations((0, 0, 0.1)):
            with PolarLocations(0.4, 8):
                Hole(radius=0.03, depth=0.1)
    return part.part


if __name__ == "__main__":
    shape = build()
    ok = export_gltf(shape, sys.argv[1], binary=True, linear_deflection=0.002, angular_deflection=0.2)
    if not ok:
        raise SystemExit("glTF export failed")
    bb = shape.bounding_box()
    print(f"sample part: volume {shape.volume:.6f} m^3, bbox {bb.size.X:.3f} x {bb.size.Y:.3f} x {bb.size.Z:.3f} m")
