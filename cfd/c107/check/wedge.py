"""2-D: plate at 20 deg to a Mach 6 stream, then a 10 deg turn. sign +1 turns into the flow, -1 away from it."""
import sys, math
sign=int(sys.argv[1]); h=float(sys.argv[2]); name=sys.argv[3]
t=sign*math.radians(10); L=1.0
ex,ey=1+L*math.cos(t),L*math.sin(t); H=0.75
open(name+'.geo','w').write(f"""
Point(1)={{0,0,0,{h/2}}};Point(2)={{1,0,0,{h/2}}};Point(3)={{{ex},{ey},0,{h/2}}};Point(4)={{{ex},{H},0,{2*h}}};Point(5)={{0,{H},0,{2*h}}};
Line(1)={{1,2}};Line(2)={{2,3}};Line(3)={{3,4}};Line(4)={{4,5}};Line(5)={{5,1}};
Curve Loop(1)={{1,2,3,4,5}};Plane Surface(1)={{1}};
Physical Curve("wall")={{1,2}};Physical Curve("outlet")={{3}};Physical Curve("farfield")={{4,5}};Physical Surface("fluid")={{1}};
""")
