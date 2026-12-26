import numpy as np
from PIL import Image, ImageDraw
a=np.array(Image.open('h23-23.png').convert('L'))<140
kx,mx,ky,my=np.load('cal14.npy')
def runs(col,y0,y1):
    idx=np.where(a[y0:y1,col])[0]+y0; out=[]
    if len(idx)==0: return out
    s=p=idx[0]
    for y in idx[1:]:
        if y!=p+1: out.append((s,p)); s=y
        p=y
    out.append((s,p)); return out
c0=int(round((np.log10(0.0015)-mx)/kx))
y=(np.log10(36.34)-my)/ky
pts=[(c0,y)]; flags=[1]
cend=int(round((np.log10(1.95)-mx)/kx))
for c in range(c0+1,cend):
    h=[p for p,f in zip(pts[-60:],flags[-60:]) if f]
    if len(h)>=10:
        X=np.array([p[0] for p in h]);Y=np.array([p[1] for p in h]); pred=np.polyval(np.polyfit(X-c,Y,2),0)
    else: pred=pts[-1][1]
    rs=runs(c,max(310,int(pred)-80),min(1720,int(pred)+80))
    cand=[((s+e)/2,e-s+1) for s,e in rs]
    if cand:
        yy,t=min(cand,key=lambda q:abs(q[0]-pred))
        tol=6+0.0*c
        if abs(yy-pred)<tol and t<=16: pts.append((c,yy)); flags.append(1); continue
        if abs(yy-pred)<tol+12 and t>16: pts.append((c,pred)); flags.append(0); continue
    pts.append((c,pred)); flags.append(0)
P=np.array(pts); F=np.array(flags)
St=10**(mx+kx*P[:,0]); X=10**(my+ky*P[:,1])
print('measured frac',F.mean())
im=Image.open('h23-23.png').convert('RGB'); dr=ImageDraw.Draw(im)
dr.line([tuple(p) for p in P],fill=(255,0,0),width=2)
im.crop((1060,290,2830,1740)).resize((885,725)).save('ov14.png')
for s in [0.0015,0.002,0.003,0.005,0.007,0.01,0.015,0.02,0.03,0.05,0.07,0.1,0.15,0.2,0.3,0.5,0.7,1.0,1.2,1.5,1.7,1.9]:
    i=np.argmin(abs(np.log10(St)-np.log10(s))); print(s, round(X[i],2), 'meas' if F[max(0,i-3):i+4].all() else 'coast')
np.save('trace14.npy',np.c_[St,X,F])
