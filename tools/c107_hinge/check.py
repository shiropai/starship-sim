import math,numpy as np, pose
from pose import *
g=np.degrees
def show(tag,q): print(f'{tag:26s} chi2 {2*q.cost:5.1f} f {q.x[0]*1000:.0f} phi aft {180-g(q.x[3]):.1f} e {q.x[4]:.2f} phi fwd {180-g(q.x[5]):.1f} e {q.x[6]:.2f} zfwd {q.x[7]:.2f}')
late={t:O[t].pop('fh') for t in (84276,84280)}   # sideways position beyond 0.95 of the radius: report only (method section 7)
b=run(1500); show('main (rule 0.95 kept)',b); J=b.jac; sd=np.sqrt(np.diag(np.linalg.pinv(J.T@J))); print('   1 sigma: aft %.1f fwd %.1f zfwd %.2f f %.0f'%(g(sd[3]),g(sd[5]),sd[7],sd[0]*1000))
for t in (84272,84300):
    v=O[t].pop('fh'); show(f'fwd without {t}',run(1500)); O[t]['fh']=v
v=O[84260].pop('fh'); show('fwd without 84260',run(1500)); O[84260]['fh']=v
orig=pose.res
for e in (0,.4):
    pose.res=lambda p,*a,e=e,**k:np.append(orig(p,*a,**k),(p[6]-e)*1e3); show(f'fwd stand-off {e}',pose.run(1500))
pose.res=orig
# axial stations in 84260 from the solved camera: height where the line (radius, azimuth) meets the pixel row
f=b.x[0]*1000; q=b.x[9:15].copy(); q[0]*=100; q[2]*=10; k=cam(q)
from scipy.optimize import brentq
def z(row,r,a): return brentq(lambda h: proj(pt(r,a,h),k,f)[1]-row,-10,60)
ba,bf,Rn=b.x[3],b.x[5],b.x[8]
print('camera 84260 azimuth',g(k[5]),'px/m',f/k[4])
for n,row,r,a in (('fwd hinge aft end',303,Rn,bf),('fwd light line ends',225,2.6,bf),('fwd flap LE leaves outline',241.5,3.2,bf),('aft flap crease start',660,4.5,ba),('aft LE meets body outline',676,4.5,ba),('aft fairing ramp start',622,4.5,ba),('aft flap lower end',832.5,4.5,ba)): print(f'{n:28s} z {z(row,r,a):.2f} m ({z(row-1.5,r,a)-z(row,r,a):+.2f} for 1.5 px)')
