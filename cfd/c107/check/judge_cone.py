"""Cone, ruling 55 addition 3: 4 lengths x windward/side/lee, 5 % cut at tip and base, area mean of each patch within 2 % of Taylor-Maccoll."""
import csv,math,sys
CP=0.15034
def load(tag):
    pts=[];wall=[];mode=None
    for l in open(tag+'.su2'):
        if l.startswith('NPOIN'): mode='p';continue
        if l.startswith('MARKER_TAG'): mode='w' if 'wall' in l else None;continue
        if l.startswith('MARKER_ELEMS'): continue
        if '=' in l: mode=None;continue
        q=l.split()
        if mode=='p': pts.append(tuple(map(float,q[:3])))
        elif mode=='w': wall.append(tuple(map(int,q[1:4])))
    cp={}
    for r in csv.DictReader(open('s_'+tag+'.csv')):
        d,a,b,c,e=(float(r[k]) for k in('Density','Momentum_x','Momentum_y','Momentum_z','Energy')); cp[int(r['PointID'])]=((.4*(e-(a*a+b*b+c*c)/2/d)/1000-1)/(.7*36))/CP-1
    return pts,wall,cp
for tag in sys.argv[1:]:
    pts,wall,cp=load(tag); patch={};sq=0;ar=0
    for t in wall:
        p=[pts[i] for i in t]; x,y,z=(sum(q[k] for q in p)/3 for k in range(3))
        if not .05<x<.95: continue
        u=[p[1][k]-p[0][k] for k in range(3)];v=[p[2][k]-p[0][k] for k in range(3)]
        A=math.dist((u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]),(0,0,0))/2
        e=sum(cp[i] for i in t)/3; az=math.degrees(math.atan2(abs(y),-z)); k=(int((x-.05)/.225),int(az//60) if az<180 else 2)
        a=patch.setdefault(k,[0,0]);a[0]+=A;a[1]+=A*e; sq+=A*e*e;ar+=A
    ok=True
    print(tag)
    for i in range(4):
        row=[100*patch[(i,j)][1]/patch[(i,j)][0] for j in range(3)]; ok&=all(abs(q)<2 for q in row); print('  x %.3f-%.3f  windward %+.2f  side %+.2f  lee %+.2f %%'%(.05+.225*i,.275+.225*i,*row))
    inside={i:e for i,e in cp.items() if .05<pts[i][0]<.95}; lo=min(inside,key=inside.get);hi=max(inside,key=inside.get)
    print('  rms %.2f %%, lowest %+.1f %% at x %.3f y %.3f z %.3f, highest %+.1f %% at x %.3f y %.3f z %.3f'%(100*math.sqrt(sq/ar),100*inside[lo],*pts[lo],100*inside[hi],*pts[hi]),'PASS' if ok else 'FAIL')
