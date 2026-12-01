// C12 mesh-convergence case: forebody of a 2D circular cylinder (D = 1 m) in
// Mach 3 inviscid flow. Domain: between the front half of the cylinder and an
// outer arc, closed by a supersonic outflow line at x = 0 (the flow there is
// supersonic, so no wake is computed — the full cylinder's numerical wake did
// not settle). Structured: N radial × N circumferential quads, wall-clustered.
// Run: gmsh cylinder.geo -2 -setnumber N 40 -format su2 -o mesh_N40.su2
If (!Exists(N))
  N = 40;
EndIf
R0 = 0.5;
R1 = 3.0;
Point(1) = {0, 0, 0};
Point(2) = {0, R0, 0};  Point(3) = {-R0, 0, 0};  Point(4) = {0, -R0, 0};
Point(5) = {0, R1, 0};  Point(6) = {-R1, 0, 0};  Point(7) = {0, -R1, 0};
Circle(1) = {2, 1, 3}; Circle(2) = {3, 1, 4};
Circle(3) = {5, 1, 6}; Circle(4) = {6, 1, 7};
Line(5) = {2, 5}; Line(6) = {3, 6}; Line(7) = {4, 7};
Curve Loop(1) = {5, 3, -6, -1}; Plane Surface(1) = {1};
Curve Loop(2) = {6, 4, -7, -2}; Plane Surface(2) = {2};
Transfinite Curve{1:4} = N/2 + 1;
Transfinite Curve{5:7} = N + 1 Using Progression 1.04^(40/N);
Transfinite Surface{1:2};
Recombine Surface{1:2};
Physical Curve("wall") = {1, 2};
Physical Curve("farfield") = {3, 4};
Physical Curve("outlet") = {5, 7};
Physical Surface("fluid") = {1, 2};
