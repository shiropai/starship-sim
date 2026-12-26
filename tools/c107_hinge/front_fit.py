"""Azimuth of the forward hinge line (flap-fairing line) along its length. Cameras from pose.py; the nose is a body of revolution whose radius is
fitted to the far outline in three frames. Rows and x read on the enlarged frames; the line centre and the far outline."""
import math,sys
import numpy as np, pose
from pose import *
from scipy.interpolate import CubicSpline
[pose.O[t].pop('fh') for t in (84276,84280)]
LINE={84260:[(300,914.5),(280,911),(260,906.5),(250,903.8)],
      84272:[(290,990.5),(280,988.5),(270,985),(260,981.5),(250,979),(243,977.5)],
      84300:[(300,878.5),(290,881),(280,884),(270,887),(260,890.5),(250,892.5),(240,895.5),(230,897.5),(220,901)]}
FAR={84260:[(220,850),(240,841),(250,837.5),(260,834),(270,831),(280,829),(290,826.5),(300,824.5)],
     84272:[(230,915.5),(240,911.5),(250,909.5),(260,907),(270,903.5),(280,900.5),(290,900),(300,898)],
     84300:[(220,979.5),(230,982.5),(240,987),(250,990),(260,992.5),(270,995),(280,997.5),(290,1000)]}
KN=np.array([38,41,44,46,48,50,51.5]); Z=np.linspace(38,51.5,109)
def line_x(k,f,q,a,row):  # image x of the curve (q(z), a(z), z) at a row
    p=np.column_stack([q*np.cos(a),q*np.sin(a),Z])-k[0]; w=p@k[1]; x=960+f*(p@k[2])/w; y=540-f*(p@k[3])/w; o=np.argsort(y); return np.interp(row,y[o],x[o])
def far_x(k,f,rz,row,sg):
    return max((sg*line_x(k,f,rz,np.full_like(Z,k[5]+sg*a),row) for a in np.radians(np.arange(60,121,3))))*sg
main=pose.res
def go(e,linear=True,only=None):
    pose.res=lambda p,*a,**kw:np.append(main(p,*a,**kw),(p[6]-e)*1e3); b=pose.run(1500); pose.res=main
    f=b.x[0]*1000; K={}
    for t in LINE: q=b.x[9+6*T.index(t):15+6*T.index(t)].copy(); q[0]*=100; q[2]*=10; K[t]=cam(q)
    def prof(p): return CubicSpline(KN,p)(Z)
    r=least_squares(lambda p:[(far_x(K[t],f,prof(p),row,-1 if t<84290 else 1)-x)/1. for t in FAR for row,x in FAR[t]]+list(np.diff(p,2)*.3),[4.5,4.4,4,3.5,2.8,1.9,.9])
    rz=prof(r.x); fr=[t for t in LINE if only in (None,t)]
    g=lambda c:[line_x(K[t],f,rz+e,(1 if t<84290 else -1)*(c[0]+(c[1]*(Z-42.2) if linear else 0)),row)-x for t in fr for row,x in LINE[t]]
    s=least_squares(g,[1.9,0.]); d=np.degrees; cov=np.linalg.pinv(s.jac.T@s.jac)*max(1,2*s.cost/(len(s.fun)-2)); at=lambda z:(180-d(s.x[0]+s.x[1]*(z-42.2)),d(math.sqrt(np.array([1,z-42.2])@cov@np.array([1,z-42.2]))))
    zz={t:round(float(np.interp(row,*zip(*sorted(zip(*( (lambda p:(540-f*((p-K[t][0])@K[t][3])/((p-K[t][0])@K[t][1]),Z))(np.column_stack([(rz+e)*np.cos(s.x[0]),(1 if t<84290 else -1)*(rz+e)*np.sin(s.x[0]),Z]))))))) ),1) for t in fr for row,_ in LINE[t][-1:]}
    print(f'e {e}: pose phi {180-d(b.x[5]):.1f}; line: aft end (42.2 m) {at(42.2)[0]:.1f}+-{at(42.2)[1]:.1f}, at 47 m {at(47)[0]:.1f}+-{at(47)[1]:.1f}, slope {-d(s.x[1]):.2f} deg/m, rms {math.sqrt(2*s.cost/len(s.fun)):.2f} px, outline rms {math.sqrt(np.mean(r.fun[:-5]**2)):.2f} px, radius at 42/44/46/48 {np.round(np.interp([42,44,46,48],Z,rz),2)}, front reading at z {zz}, frames {only or "all"}')
    return s
for e in (0,.3,.6): go(e)
go(.3,only=84272); go(.3,only=84300); go(.3,only=84260)
