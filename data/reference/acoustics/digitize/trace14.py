import numpy as np
from PIL import Image, ImageDraw
a=np.array(Image.open('h23-23.png').convert('L'))<140
xt=np.array([1074,1231.5,1441.5,1597.5,1758,1966.5,2128.5,2285,2495.5,2654.5,2815.5]); xs=np.log10([1e-3,2e-3,5e-3,1e-2,2e-2,5e-2,.1,.2,.5,1,2])
yt=np.array([303,463.5,670.5,834.5,988,1199,1353.5,1518,1725]); ysv=np.log10([100,50,20,10,5,2,1,.5,.2])
kx,mx=np.polyfit(xt,xs,1); ky,my=np.polyfit(yt,ysv,1)
print('x resid',np.round(xs-(mx+kx*xt),4),'y resid',np.round(ysv-(my+ky*yt),4))
def runs(col,y0,y1):
    idx=np.where(a[y0:y1,col])[0]+y0; out=[]
    if len(idx)==0: return out
    s=p=idx[0]
    for y in idx[1:]:
        if y!=p+1: out.append((s,p)); s=y
        p=y
    out.append((s,p)); return out
# print runs at a few columns to find the solid line
for St in [0.0015,0.002,0.005,0.01,0.02,0.05,0.1,0.2,0.5,1.0,1.5,1.9]:
    c=int(round((np.log10(St)-mx)/kx))
    print(St,c,[(round(10**(my+ky*(s+e)/2),2),e-s+1) for s,e in runs(c,310,1720)])
np.save('cal14.npy',np.array([kx,mx,ky,my]))
