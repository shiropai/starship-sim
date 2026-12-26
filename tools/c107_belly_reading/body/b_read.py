import sys,json; import numpy as np
from PIL import Image,ImageDraw
M=(.8,.9,.95,1.05,1.1,2.0,2.7,3.5,4.0); P={**{40+k:M[k] for k in range(9)},**{100+k:M[k] for k in range(9)}}
def groups(v,need):
    q=np.nonzero(v>need)[0]; g=np.split(q,np.nonzero(np.diff(q)>3)[0]+1); return [float(a.mean()) for a in g if len(a)]
def comb(v,pitch,n):
    """offset and pitch of n equally spaced lines that catch most of the profile"""
    best=(-1,)
    k=np.convolve(v,np.ones(5)/5,'same')
    for q in np.arange(pitch-1.5,pitch+1.51,.1):
        for o in range(int(len(v)-q*(n-1))):
            t=k[np.rint(o+q*np.arange(n)).astype(int)].sum()
            if t>best[0]: best=(t,o,q)
    return best
BOTTOM={40:2231,41:2270,42:2227,43:2285,44:2208,45:2268,46:2216,47:2278,48:2216,100:2203,101:2293,102:2218,103:2285,104:2214,105:2272,106:2214,107:2272,108:2218}   # read by eye from the axis labels
def frame(im,p):
    v=np.mean([im[:2500,x:x+40].mean(1) for x in (620,760,900)],0); t,o,q=min((comb(v[400+d:400+d+1795+45],111.7,17)[:1]+(comb(v[400+d:400+d+1795+45],111.7,17)[1]+d,comb(v[400+d:400+d+1795+45],111.7,17)[2]) for d in [BOTTOM[p]-1787-400-25]),key=lambda z:0); ys=[400+o+q*k for k in range(16,-1,-1)]
    bot=int(ys[0]); w=im[bot-95:bot-15].mean(0); t2,o2,q2=comb(w[200:2520],236.5,10); xs=[200+o2+q2*k for k in range(10)]
    print('   frame',round(t,1),round(q,1),round(ys[-1]),bot,'|',round(t2,1),round(q2,1),round(xs[0])); return ys,xs
def fit(im,ys,xs):
    out=[]
    for hor,lines,vals in ((1,ys,[4.5+.5*k for k in range(17)]),(0,xs,[45+5*k for k in range(10)])):
        obs=[]
        span=np.linspace(xs[0]+20,xs[-1]-20,90) if hor else np.linspace(ys[-1]+20,ys[0]-20,90)
        for g,v in zip(lines,vals):
            c0=None
            for t in span:
                t=int(t); s=int(round(g)); w=30; pr=im[s-w:s+w+1,t] if hor else im[t,s-w:s+w+1]; q=np.nonzero(pr)[0]
                if len(q) and q[-1]-q[0]<=7: obs.append((s-w+(q[0]+q[-1])/2,t,v))
        o=np.array(obs); keep=np.ones(len(o),bool); 
        for tol in (30,15,8,5,4,3,3):
            A=np.c_[np.ones(keep.sum()),o[keep,0],o[keep,1],o[keep,0]*o[keep,1]/1e6]; p=np.linalg.lstsq(A,o[keep,2],rcond=None)[0]
            r=o[:,2]-(p[0]+p[1]*o[:,0]+p[2]*o[:,1]+p[3]*o[:,0]*o[:,1]/1e6); keep=abs(r/p[1])<tol
        out.append((p,float(np.sqrt((r[keep]**2).mean())),int(keep.sum()),len(set(o[keep,2]))))
    return out
def value(c,x,y): 
    (p,*_),(q,*_)=c; return q[0]+q[1]*x+q[2]*y+q[3]*x*y/1e6, p[0]+p[1]*y+p[2]*x+p[3]*x*y/1e6
t=np.linspace(0,2*np.pi,48,endpoint=False)
def ringmean(im,r):
    s=np.zeros(im.shape,np.float32)
    for a in t: s+=np.roll(im,(-int(round(r*np.sin(a))),-int(round(r*np.cos(a)))),(0,1))
    return s/len(t)
if __name__=='__main__':
    R=float(sys.argv[1]) if len(sys.argv)>1 else 13; res={}
    for p,m in P.items():
        im=(np.array(Image.open(f'b/h{p}.png').convert('L'))<128).astype(np.float32); ys,xs=frame(im,p); B=im>0
        c=fit(B,ys,xs); y0,y1,x0,x1=int(ys[-1])+20,int(ys[0])-20,int(xs[0])+20,int(xs[-1])-20
        sub=im[y0:y1,x0:x1]; ring=np.maximum(ringmean(sub,R),ringmean(sub,R-1)); s=ring-.35*ringmean(sub,R-5)-.35*ringmean(sub,R+5)
        pk=[]; w=s.copy()
        while len(pk)<90:
            i=np.unravel_index(w.argmax(),w.shape); 
            if w[i]<.6: break
            pk.append((round(float(w[i]),2),round(float(ring[i]),2),int(i[1])+x0,int(i[0])+y0)); w[max(0,i[0]-12):i[0]+13,max(0,i[1]-12):i[1]+13]=-1
        pk.sort(key=lambda q:q[2]); res[p]=dict(mach=m,peaks=pk,cal=[(list(map(float,a[0])),a[1]) for a in c])
        print(p,m,'cal rms %.4f %.3f lines %d %d'%(c[0][1],c[1][1],c[0][3],c[1][3]),len(pk),[tuple(round(float(z),2) for z in value(c,q[2],q[3])) for q in pk])
    json.dump(res,open('b/peaks.json','w'))
