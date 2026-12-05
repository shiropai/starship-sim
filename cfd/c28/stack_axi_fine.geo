// C28 / ruling 17 cross-check: axisymmetric Euler flow over the Starship V3
// stack forebody (nose cone + cylinder), body of revolution about the x axis
// (SU2 AXISYMMETRIC: y is the radius). Nose: cone of length Ln and radius R
// (data/models/dimensions.yaml ship.nose_length 10.1 m, ship.diameter 9 m;
// the measured nose is curved, so a cone is an approximation, stated in the
// findings). The cylinder continues as a sting to the outflow, so no base
// flow is computed: the result is the forebody pressure (wave) drag only.
// Run: gmsh stack_axi.geo -2 -format su2 -o stack_axi.su2
R = 4.5; Ln = 10.1;
Xu = -150; Xd = 250; Rf = 200;
h0 = 0.025; h1 = 0.3; h2 = 12.5;
Point(1) = {0, 0, 0, h0};
Point(2) = {Ln, R, 0, h0};
Point(3) = {Xd, R, 0, h1*4};
Point(4) = {Xd, Rf, 0, h2};
Point(5) = {Xu, Rf, 0, h2};
Point(6) = {Xu, 0, 0, h2};
Point(7) = {60, R, 0, h1};
Line(1) = {1, 2}; Line(2) = {2, 7}; Line(3) = {7, 3};
Line(4) = {3, 4}; Line(5) = {4, 5}; Line(6) = {5, 6}; Line(7) = {6, 1};
Curve Loop(1) = {1, 2, 3, 4, 5, 6, 7};
Plane Surface(1) = {1};
Field[1] = Distance; Field[1].CurvesList = {1, 2}; Field[1].Sampling = 400;
Field[2] = Threshold; Field[2].InField = 1; Field[2].SizeMin = h0*4; Field[2].SizeMax = h2;
Field[2].DistMin = 0.5; Field[2].DistMax = 120;
Background Field = 2;
Physical Curve("wall") = {1, 2, 3};
Physical Curve("farfield") = {5, 6};
Physical Curve("outlet") = {4};
Physical Curve("axis") = {7};
Physical Surface("fluid") = {1};
