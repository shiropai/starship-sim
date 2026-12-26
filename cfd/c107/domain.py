"""Adds the flow domain, markers and size fields to a body from shape.py. usage: domain.py BODY.geo LEVEL OUT.geo, LEVEL 1, 1/1.32, 1/1.32^2"""
import os,sys
import numpy as np
body,r,out=sys.argv[1],float(sys.argv[2]),sys.argv[3]
f=.67*r  # .67 gives about 0.6 million tetrahedra at r = 1
g=open(body).read()
g+='''
Box(2000)={-.20,0,-.45, 2.0,.95,1.65};
BooleanDifference(3000)={Volume{2000};Delete;}{Volume{1000};Delete;};
s()=Abs(Boundary{Volume{3000};});
far()={};outl()={};sym()={};base()={};wall()={};
e=1e-4;
For i In {0:#s()-1}
 b()=BoundingBox Surface{s(i)};
 If (b(3)<-.20+e || b(1)>.95-e || b(5)<-.45+e)
  far()+=s(i);
 ElseIf (b(0)>1.80-e || b(2)>1.20-e)
  outl()+=s(i);
 ElseIf (b(4)<e)
  sym()+=s(i);
 ElseIf (b(0)>1.0-e && b(3)<1.0+e)
  base()+=s(i);
 Else
  wall()+=s(i);
 EndIf
EndFor
Printf("markers far %g outlet %g sym %g base %g wall %g",#far(),#outl(),#sym(),#base(),#wall());
area=0; For i In {0:#base()-1}
 a=Mass Surface{base(i)}; area+=a;
EndFor
Printf("base area %g",area);
Physical Surface("farfield")=far();Physical Surface("outlet")=outl();Physical Surface("sym")=sym();Physical Surface("base")=base();Physical Surface("wall")=wall();Physical Volume("fluid")={3000};
'''
X,Y=np.loadtxt(os.path.join(os.path.dirname(os.path.abspath(__file__)),'planform_edge.csv'),delimiter=',',skiprows=2).T; YC=float(np.interp(.919,X,Y))
edge=[(x,float(np.interp(x,X,Y))) for x in np.arange(.02,.919,.008)]+[(x,YC+(x-.919)*(.2665-YC)/.194) for x in np.arange(.919,1.113,.008)]
g+=''.join('Point(%d)={%.6f,%.6f,%.6f};\n'%(900001+i,x,y-.005,max(.007,.0418*(1-x/.353))) for i,(x,y) in enumerate(edge))
n=len(edge)
g+=f'''
Field[1]=Distance; Field[1].SurfacesList={{wall(),base()}}; Field[1].Sampling=60;
Field[2]=MathEval; Field[2].F="Min({.0125*f:.6f}+{.13*r:.6f}*F1,{.09*r:.6f})";
Field[3]=Distance; Field[3].PointsList={{900001:{900000+n}}};
Field[4]=MathEval; Field[4].F="{.0042*f:.6f}+{.22*r:.6f}*F3";
Field[5]=Box; Field[5].XMin=.90;Field[5].XMax=1.13;Field[5].YMin=.06;Field[5].YMax=.285;Field[5].ZMin=-.05;Field[5].ZMax=.03;Field[5].VIn={.0052*f:.6f};Field[5].VOut={.1*r:.6f};Field[5].Thickness=.35;
Field[6]=MathEval; Field[6].F="{.0030*f:.6f}+{.20*r:.6f}*Sqrt((x-.01)^2+y^2+(z-.0518)^2)";
Field[7]=Min; Field[7].FieldsList={{2,4,5,6}};
Background Field=7;
Mesh.MeshSizeExtendFromBoundary=0;Mesh.MeshSizeFromPoints=0;Mesh.MeshSizeFromCurvature=0;Mesh.MeshSizeMin={.0012*f:.6f};
Mesh.Algorithm=6;Mesh.Algorithm3D=10;Mesh.Optimize=1;
'''
open(out,'w').write(g)
