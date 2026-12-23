import numpy as np
from PIL import Image, ImageDraw
a=np.array(Image.open('h23-23.png').convert('L'))<140
kx,mx,ky,my=np.load('cal14.npy')
T=np.load('trace14.npy'); St,X,F=T[:,0],T[:,1],T[:,2]
# last measured point
i=np.where(F==1)[0][-1]; print('last measured',St[i],X[i])
c=(np.log10(St[i])-mx)/kx; y=(np.log10(X[i])-my)/ky
pts=[(c,y)]
for r in range(int(y)+1,1715):
    h=pts[-40:]
    if len(h)>=8: pred=np.polyval(np.polyfit([p[1]-r for p in h],[p[0] for p in h],2),0)
    else: pred=pts[-1][0]
    idx=np.where(a[r,int(pred)-60:int(pred)+60])[0]+int(pred)-60
    runs=[];
    if len(idx):
        s=p=idx[0]
        for q in idx[1:]:
            if q!=p+1: runs.append((s,p)); s=q
            p=q
        runs.append((s,p))
    cand=[((s+e)/2,e-s+1) for s,e in runs if e-s+1<=20]
    if cand:
        xx,t=min(cand,key=lambda q:abs(q[0]-pred))
        if abs(xx-pred)<8: pts.append((xx,r)); continue
    pts.append((pred,r))
P=np.array(pts)
St2=10**(mx+kx*P[:,0]); X2=10**(my+ky*P[:,1])
for xv in [4,3,2,1.5,1,0.7,0.5,0.4,0.3,0.25]:
    j=np.argmin(abs(np.log10(X2)-np.log10(xv))); print(xv, round(St2[j],3))
im=Image.open('h23-23.png').convert('RGB'); dr=ImageDraw.Draw(im)
T0=[((np.log10(s)-mx)/kx,(np.log10(x)-my)/ky) for s,x,f in T if s<St[i]]
dr.line(T0,fill=(255,0,0),width=2); dr.line([tuple(p) for p in P],fill=(0,160,0),width=2)
im.crop((2300,800,2830,1740)).save('ov14b.png')
np.save('trace14c.npy',np.c_[St2,X2])
