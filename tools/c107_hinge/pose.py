"""Camera solution for the seven Flight 15 frames, then both hinge azimuths. Ship axis = z (0 base, 52 m nose tip), azimuth 0 = windward midline.
Pinhole, image centre (960, 540), one focal length. Every observation is a pixel position; limbs are the tangent lines of the 4.5 m cylinder."""
import math,sys
import numpy as np
from scipy.optimize import least_squares
R,L=4.5,52.0
O={ # tip, dot, limbs (row, left, right), nose limbs just aft of the forward flap, base lowest edge (row), aft hinge (row, x), forward hinge aft end
 84260:dict(tip=(875,187),limb=[(470,821.8,934.7),(800,825.2,934.8)],nl=(310,823.5,926.5),base=832.5,fh=(914.5,303)),
 84272:dict(tip=(949.8,183),dot=(907,544.9),limb=[(510,900.3,999.8),(575,903.5,999.5),(740,906,None)],nl=(303,897.5,996.2),ah=(703,979),fh=(991.2,299)),
 84276:dict(tip=(978.8,197),dot=(944.7,559.5),limb=[(510,931,1028.8),(580,932,1028)],ah=(703,1017.5),fh=(1029,313)),
 84280:dict(tip=(954,213),dot=(929.8,574.3),limb=[(530,907,1004.8),(590,908,1004)],ah=(713,1000.5),fh=(1006,326)),
 84288:dict(tip=(855,191),dot=(861.3,596),limb=[(560,808.5,918),(780,None,919.3)],base=799,ah2=(690,810,924.5)),
 84296:dict(tip=(938,141.5),dot=(966.6,583.3),limb=[(540,875.2,992.7),(600,876,992),(770,None,988.5)],base=799,ah=(713,886)),
 84300:dict(tip=(938.5,157),dot=(983.3,597.3),limb=[(570,877.8,998.2),(630,880,997),(785,None,992)],nl=(320,873,None),base=820,ah=(713,903.5),fh=(878.1,312))}
T=list(O); G=8
def cam(p):
    D,c,h,yaw,pit,rol=p; C=np.array([D*math.cos(c),D*math.sin(c),h]); fw=np.array([-math.cos(c),-math.sin(c),0.]); rt=np.array([-math.sin(c),math.cos(c),0.]); up=np.array([0,0,1.])
    # looking at the axis; image right = increasing azimuth when seen from outside
    f1=math.cos(yaw)*fw+math.sin(yaw)*rt; r1=math.cos(yaw)*rt-math.sin(yaw)*fw; f2=math.cos(pit)*f1-math.sin(pit)*up; u2=math.cos(pit)*up+math.sin(pit)*f1
    return C,f2,math.cos(rol)*r1+math.sin(rol)*u2,math.cos(rol)*u2-math.sin(rol)*r1,D,c
def proj(P,k,f):
    C,F,r,u=k[:4]; d=np.asarray(P)-C; w=d@F; return 960+f*(d@r)/w,540-f*(d@u)/w
pt=lambda q,a,z: (q*math.cos(a),q*math.sin(a),z)
def at_row(q,a,k,f,row,z0=0.,z1=45.):   # x where the straight line (q, a, all z) crosses an image row
    A,B=proj(pt(q,a,z0),k,f),proj(pt(q,a,z1),k,f); return A[0]+(row-A[1])/(B[1]-A[1])*(B[0]-A[0])
def limb(q,side,k,f,row): D,c=k[4:]; return at_row(q,c+side*math.acos(q/D),k,f,row)
NAME=['f','zdot','streak','b_aft','e_aft','b_fwd','e_fwd','z_fwd','R_nose']
def res(p,ffix=None,skip=(),lab=False):
    f=ffix or p[0]*1000; zd,s,b,e,bf,ef,zf,Rn=p[1:9]; o=[]; n=[]
    def add(v,sd,name): o.append(v/sd); n.append(name)
    for i,t in enumerate(T):
        if t in skip: continue
        q=p[9+6*i:15+6*i].copy(); q[0]*=100; q[2]*=10; k=cam(q); d=O[t]; side=1 if t<84290 else -1
        x,y=proj((0,0,L),k,f); add(x-d['tip'][0],1,f'{t} tip x'); add(y-d['tip'][1],2,f'{t} tip y')
        if 'dot' in d: x,y=proj(pt(R,s,zd),k,f); add(x-d['dot'][0],1,f'{t} dot x'); add(y-d['dot'][1],1,f'{t} dot y')
        for row,l,r in d['limb']:
            for sg,v in ((-1,l),(1,r)):
                if v is not None: add(limb(R,sg,k,f,row)-v,1.2,f'{t} limb {row}')
        if 'nl' in d:
            for sg,v in ((-1,d['nl'][1]),(1,d['nl'][2])):
                if v is not None: add(limb(Rn,sg,k,f,d['nl'][0])-v,1.5,f'{t} nose limb')
        if 'base' in d: add(max(proj(pt(R,k[5]+a,0),k,f)[1] for a in np.linspace(-1.2,1.2,13))-d['base'],2,f'{t} base')
        if 'ah' in d: add(at_row(R+e,side*b,k,f,d['ah'][0],0,14)-d['ah'][1],1,f'{t} aft hinge')
        if 'ah2' in d:
            for sg,v in ((-1,d['ah2'][1]),(1,d['ah2'][2])): add(at_row(R+e,sg*b,k,f,d['ah2'][0],0,14)-v,1,f'{t} aft hinge')
        if 'fh' in d: x,y=proj(pt(Rn+ef,side*bf,zf),k,f); add(x-d['fh'][0],1.2,f'{t} fwd hinge x'); add(y-d['fh'][1],1.5,f'{t} fwd hinge y')
    add(e-0,1,'prior'); add(ef-.2,.2,'prior')   # weak: the fairing stands 0-0.4 m proud; the forward one cannot be separated from the azimuth otherwise
    if ffix: add(p[0]-1,1e3,'prior')
    return (np.array(o),n) if lab else np.array(o)
C0={84260:75,84272:56,84276:40,84280:26,84288:-3,84296:-38,84300:-51}
def run(f0,ffix=None,skip=()):
    best=None
    for hz in (35,60):
        p=[f0/1000,26,-.1,1.5,.2,1.9,.2,43,4.3]
        for t in T: D=f0*9/110; p+=[D/100,math.radians(C0[t]),hz/10,0.,math.atan2(hz-26,D),0.]
        q=least_squares(res,p,kwargs=dict(ffix=ffix,skip=skip),x_scale='jac',max_nfev=400)
        if best is None or q.cost<best.cost: best=q
    return best
if __name__=='__main__':
    assert abs(proj(pt(4.5,.3,20),cam([80,.3,20,0,0,0]),1000)[0]-960)<1e-6
    for f0,fx in ((1000,None),(2000,None),(924,924),(1232,1232),(2567,2567),(8000,8000)):
        q=run(f0,fx); r,n=res(q.x,fx,lab=True); J=q.jac; cov=np.linalg.pinv(J.T@J); d=len(r)-len(q.x); sd=np.sqrt(np.diag(cov))*max(1,math.sqrt(2*q.cost/d))
        P=q.x; g=np.degrees
        print(f'f {fx or P[0]*1000:.0f}{" fixed" if fx else f" +- {sd[0]*1000:.0f}"}: chi2 {2*q.cost:.1f}/{d}; phi aft {180-g(P[3]):.1f}+-{g(sd[3]):.1f} e {P[4]:.2f}+-{sd[4]:.2f}; phi fwd {180-g(P[5]):.1f}+-{g(sd[5]):.1f} e {P[6]:.2f}; streak {g(P[2]):.1f}; zfwd {P[7]:.2f}+-{sd[7]:.2f}; Rn {P[8]:.2f}; D',[round(P[9+6*i]*100) for i in range(7)],'down',[round(g(math.atan2(P[11+6*i]*10-26,P[9+6*i]*100))) for i in range(7)])
        if fx is None: print('   worst',sorted(((round(float(v),1),m) for v,m in zip(r,n)),key=lambda a:-abs(a[0]))[:8])
