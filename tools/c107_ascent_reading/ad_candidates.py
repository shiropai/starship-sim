"""AD (NASA CR-413) fig 7 and 8, solid symbols only. Two readings per symbol. usage: ad_candidates.py, in a folder with ad/p-NN.pgm (pdftoppm -r 300 -gray)"""
import json, sys, numpy as np
from PIL import Image, ImageDraw
# page: (width of view, mach, top label (value, view y), bottom label, left, right edge in view)
V=1300
PAGES={68:('CN',.7,(2.8,197*V/1500),(-.8,874*V/1500),238*V/1500,1378*V/1500),69:('CN',.8,(2.8,179),(-.8,764),189,1190),70:('CN',.9,(3.2,124),(-.4,706),208,1192),
71:('CN',.95,(2.8,228),(-.4,740),212,1202),72:('CN',1.,(3.6,184),(0,771),208,1195),73:('CN',1.1,(3.2,252),(0,763),213,1197),74:('CN',1.2,(3.2,216),(0,744),203,1197),
75:('CN',1.5,(3.2,250),(0,766),203,1202),76:('CN',2.,(3.2,237),(0,759),223,1210),
77:('CM',.7,(3,211),(-5,723),217,1208),78:('CM',.8,(3,121),(-6,705),213,1201),79:('CM',.9,(2,234),(-5,676),210,1184),80:('CM',.95,(4,145),(-5,733),216,1200),
81:('CM',1.,(1.6,202),(-2,791),205,1210),82:('CM',1.1,(1.6,145),(-2,729),211,1198),83:('CM',1.2,(2,174),(-1.6,743),213,1191),84:('CM',1.5,(1.6,127),(-2,711),224,1210),85:('CM',2.,(1.6,203),(-2,783),213,1204)}
def dark(p): return (np.array(Image.open(f'ad/p-{p}.pgm'))<128).astype(float)
def line_y(d,x,y,reach,half=60):
    x0,x1=max(0,int(x-half)),int(x+half); y=int(round(y)); r=d[y-reach:y+reach+1,x0:x1].mean(1)
    k=int(np.argmax(np.convolve(r,np.ones(3)/3,'same')-0.004*abs(np.arange(-reach,reach+1)))); w=r[max(0,k-2):k+3]**4
    if w.sum()==0: return None  # a white box covers the line
    return y-reach+float((np.arange(max(0,k-2),max(0,k-2)+len(w))*w).sum()/w.sum())
def axes(d,p):
    item,m,(v1,y1),(v2,y2),l,r=PAGES[p]; f=d.shape[1]/V; step=1. if (v1-v2)>5 else .4
    vals=np.arange(round((v1-v2)/step)+1)*-step+v1; rows=[]
    for v in vals:
        y=(y1+(v1-v)/(v1-v2)*(y2-y1))*f; prev=None
        for q in np.linspace(.04,.96,12):
            x=(l+q*(r-l))*f; got=line_y(d,x,y if prev is None else prev,9 if prev is None else 6); 
            if got is not None: prev=got; rows.append((x,got,v))
    a=np.array(rows)
    # the pair of labelled lines with which most others agree within 2 px (a seed can snap to a neighbouring line)
    med={v:np.median(a[a[:,2]==v][:,1]) for v in set(a[:,2])}; ks=sorted(med); best=(-1,0,0)
    for i1 in ks:
        for i2 in ks:
            if i2<=i1: continue
            k=(med[i2]-med[i1])/(i2-i1); n=sum(abs(med[v]-med[i1]-k*(v-i1))<2 for v in ks); best=max(best,(n,i1,k))
    n,v0,k=best; good=[v for v in ks if abs(med[v]-med[v0]-k*(v-v0))<2]
    tilt=np.polyfit(np.concatenate([a[a[:,2]==v][:,0] for v in good]),np.concatenate([a[a[:,2]==v][:,1]-med[v] for v in good]),1)
    rows=[]
    for v in vals:
        for q in np.linspace(.03,.97,16):
            x=(l+q*(r-l))*f; got=line_y(d,x,med[v0]+k*(v-v0)+np.polyval(tilt,x),4,50)
            if got is not None: rows.append((x,got,v))
    a=np.array(rows); keep=np.ones(len(a),bool)
    for _ in range(6):
        A=np.c_[np.ones(len(a)),a[:,0],a[:,1],a[:,0]*a[:,1]*1e-3]; c=np.linalg.lstsq(A[keep],a[keep,2],rcond=None)[0]; e=a[:,2]-A@c; keep=abs(e)<max(2*abs(c[2]),2.5*e[keep].std())
    return (lambda x,y:float(c@[1,x,y,x*y*1e-3])), abs(c[2]), float(e[keep].std()), int(keep.sum()), len(a), len(good)
def masks(theta,s):
    n=int(2*s)+8; g=np.arange(-n,n+1); X,Y=np.meshgrid(g,g)
    if theta==10: f=lambda k:X**2+Y**2<=(s*k)**2
    elif theta==20: f=lambda k:((X**2+Y**2<=(s*k)**2)&(Y<=0))|((abs(X)<=s*k)&(Y>=0)&(Y<=.75*s*k))
    elif theta==33: f=lambda k:(X>=-s*k*.8)&(Y<=s*k*.8)&((Y+s*k*.8)>=(X+s*k*.8)*1.0-1e-9)&(Y>=-s*k*.8)
    else: f=lambda k:(abs(X)/(.72*s*k)+abs(Y)/(1.15*s*k))<=1
    i=f(1.); o=f(1.35)&~f(1.12); return i,o,n
def fit(d,theta,x,y,rx,ry,sizes,half=False):
    best=(-9,)
    for s in sizes:
        i,o,n=masks(theta,s)
        if half: X=np.arange(-n,n+1)[None,:]; i=i&(X>2); o=o&(X>2)
        for cy in range(int(y-ry),int(y+ry)+1):
            for cx in range(int(x-rx),int(x+rx)+1):
                w=d[cy-n:cy+n+1,cx-n:cx+n+1]
                if w.shape!=(2*n+1,2*n+1): continue
                q=w[i].mean()*1.6-w[o].mean()
                if q>best[0]: best=(q,cx,cy,s,w[i].mean(),w[o].mean())
    return best
def erode(d,x,y,k=13,reach=14):
    c=np.cumsum(np.cumsum(np.pad(d[int(y)-reach-k:int(y)+reach+k,int(x)-reach-k:int(x)+reach+k],((1,0),(1,0))),0),1)
    m=(c[k:,k:]-c[:-k,k:]-c[k:,:-k]+c[:-k,:-k])>=.95*k*k; ys,xs=np.nonzero(m)
    if len(ys)<4: return None
    return int(x)-reach-k+xs.mean()+k/2-.5,int(y)-reach-k+ys.mean()+k/2-.5,len(ys)
if __name__=='__main__':
    out=[]
    for p in PAGES:
        d=dark(p); f=d.shape[1]/V; item,m,_,_,l,r=PAGES[p]; val,px,rms,kept,total,ticks=axes(d,p); print(f'== p{p} {item} M{m}: {ticks} labelled lines agree, {px:.5f}/px, line rms {rms/px:.2f} px, {kept}/{total}')
        U=(r-l)/6.285*f; coarse=[]
        for t in (10,20,33,40):
            for xd in (0,2.5,5):
                x=l*f+(t-10)/25*U+xd*U; half=t==10 and xd==0; c=[]
                H=d.shape[0]; ys=range(int(.1*H),int(.84*H),4)
                for y in ys:
                    b=fit(d,t,x,y,10,1,(14,),half); c.append((b[0],b[1],b[2]))
                c.sort(reverse=True); pick=[]
                for q in c:
                    if all(abs(q[2]-z[2])>25 for z in pick): pick.append(q)
                    if len(pick)==4: break
                out.append(dict(page=p,item=item,mach=m,theta=t,xd=xd,x=x,cands=[(round(q[0],2),q[1],q[2],round(val(q[1],q[2]),3)) for q in pick]))
                print(f'  {t} {xd}: '+'  '.join(f'{q[0]:.2f}@{q[1]-x:+.0f} {val(q[1],q[2]):.3f}' for q in pick))
    json.dump(out,open('ad_cands.json','w'))
