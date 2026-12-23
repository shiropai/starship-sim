SetFactory("OpenCASCADE");
r=Tan(15*Pi/180);
Cone(1)={0,0,0, 1,0,0, 0, r, Pi};
Cone(2)={-0.03,0,0, 1.03,0,0, 0, 0.42, Pi};
BooleanDifference(3)={ Volume{2}; Delete; }{ Volume{1}; Delete; };
Mesh.MeshSizeMax=0.04; Mesh.MeshSizeMin=0.0002;
Field[1]=MathEval; Field[1].F="0.5*(0.0008+0.013*Fabs(x))+0.09*(Sqrt(y^2+z^2)-0.36*x+Fabs(Sqrt(y^2+z^2)-0.36*x))/2"; Background Field=1;
Mesh.MeshSizeExtendFromBoundary=0; Mesh.MeshSizeFromPoints=0; Mesh.Algorithm3D=10;
s()=Boundary{Volume{3};};
For i In {0:#s()-1}
 bb()=BoundingBox Surface{s(i)}; Printf("surf %g: x %g %g y %g %g z %g %g",s(i),bb(0),bb(3),bb(1),bb(4),bb(2),bb(5));
EndFor
Physical Surface("farfield")={1};Physical Surface("outlet")={2};Physical Surface("sym")={3,4};Physical Surface("wall")={5};Physical Volume("fluid")={3};
