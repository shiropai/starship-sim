"""Mesh of stage A (docs/findings/C107_3d_plan.md): a sphere-nosed cylinder, 1 m across and 3.4 m long, half model. It is none of the
wind-tunnel shapes. The base stands at x = 2.9. usage: mesh.py OUT.geo WAKE [WAKE_FACTOR] [SCALE] [SIDE]
WAKE is the length of the domain behind the base in diameters, 0 cuts the flow at the base plane; WAKE_FACTOR multiplies the
element size behind the base (0.5 in case A4); SCALE multiplies every element size: 0.99 gives another
mesh of the same fineness for the second run (the random seed of gmsh 4 changes nothing with this mesher: same checksum).
SIDE is the distance of the outer side from the plane of symmetry; at 3 the shock met it (ruling 74), WIDE lets it leave by the outlet."""
import math
import sys

H = 0.06          # element size on the wall, as in the timing run of 2026-12-23
BASE = 2.9
ALPHA = math.radians(30.0)
SIDE = 3
WIDE = 7.5         # the shock of the finished cases, drawn on in a straight line, is 5.0 to 6.5 out at the far end (far_boundary.py)


def geometry(wake, factor=1.0, scale=1.0, side=SIDE):
    size = H * scale
    top = 3.5 + wake * math.tan(ALPHA)  # the wake drifts up with the stream
    body_end = 3.0 if wake == 0 else BASE
    end = BASE + wake
    behind = '' if wake == 0 else f'''
Field[3] = Box; Field[3].XMin = {BASE - 0.1}; Field[3].XMax = {end + 0.1}; Field[3].YMin = -0.1; Field[3].YMax = 3.1; Field[3].ZMin = -3.1; Field[3].ZMax = {top + 0.1};
Field[3].VIn = {factor}; Field[3].VOut = 1; Field[3].Thickness = 0.3;
Field[4] = MathEval; Field[4].F = "F2*F3";'''
    return f'''SetFactory("OpenCASCADE");
Sphere(1) = {{0,0,0,0.5}}; Cylinder(2) = {{0,0,0, {body_end},0,0, 0.5}};
BooleanUnion(3) = {{ Volume{{1}}; Delete; }}{{ Volume{{2}}; Delete; }};
Box(4) = {{-1.5,0,-3, {end + 1.5},{side},{top + 3}}};
BooleanDifference(5) = {{ Volume{{4}}; Delete; }}{{ Volume{{3}}; Delete; }};
s() = Boundary{{ Volume{{5}}; }};
sym() = Surface In BoundingBox{{-1.51,-0.001,-3.01,{end + 0.01},0.001,{top + 0.01}}};
out() = Surface In BoundingBox{{{end - 0.001},-0.01,-3.01,{end + 0.001},{side + 0.01},{top + 0.01}}};
out() += Surface In BoundingBox{{-1.51,-0.01,{top - 0.001},{end + 0.01},{side + 0.01},{top + 0.001}}};
wall() = Surface In BoundingBox{{-0.51,-0.01,-0.51,{BASE + 0.01},0.51,0.51}}; wall() -= sym(); wall() -= out();
far() = s(); far() -= wall(); far() -= sym(); far() -= out();
Printf("markers wall %g sym %g outlet %g farfield %g", #wall(), #sym(), #out(), #far());
Physical Volume("fluid") = {{5}}; Physical Surface("wall") = {{wall()}}; Physical Surface("sym") = {{sym()}};
Physical Surface("outlet") = {{out()}}; Physical Surface("farfield") = {{far()}};
Field[1] = Distance; Field[1].SurfacesList = {{wall()}}; Field[1].Sampling = 60;
Field[2] = Threshold; Field[2].InField = 1; Field[2].SizeMin = {size}; Field[2].SizeMax = {5 * size}; Field[2].DistMin = 0.35; Field[2].DistMax = 2;{behind}
Background Field = {2 if wake == 0 else 4};
Mesh.MeshSizeExtendFromBoundary = 0; Mesh.MeshSizeFromPoints = 0; Mesh.Algorithm3D = 10;
'''


if __name__ == '__main__':
    out, wake = sys.argv[1], float(sys.argv[2])
    factor = float(sys.argv[3]) if len(sys.argv) > 3 else 1.0
    scale = float(sys.argv[4]) if len(sys.argv) > 4 else 1.0
    side = float(sys.argv[5]) if len(sys.argv) > 5 else SIDE
    open(out, 'w').write(geometry(wake, factor, scale, side))
