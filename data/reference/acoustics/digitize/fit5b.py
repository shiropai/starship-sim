import numpy as np
from PIL import Image, ImageDraw
a=np.array(Image.open('h16-16.png').convert('L')); d=a<140
top,bot,left,right=2063,3530,1157.5,3247
xs=[];ys=[]
for c in range(int(left)+8,int(right)-4):
    col=d[top+6:bot-6,c]; idx=np.where(col)[0]+top+6
    if not len(idx): continue
    s=p=idx[0]
    runs=[]
    for y in idx[1:]:
        if y!=p+1: runs.append((s,p)); s=y
        p=y
    runs.append((s,p))
    for s,e in runs:
        t=e-s+1
        if 8<=t<=18: xs.append(c); ys.append((s+e)/2)
xs=np.array(xs,float);ys=np.array(ys,float)
u=(np.log10(0.002)*0+(-4.5749258859034345+0.0016251195848278762*xs)-np.log10(0.002))/np.log10(2500)
mask=np.ones(len(u),bool)
# initial: points near a rough guess from visual
def rough(uu):
    St=10**(np.log10(0.002)+uu*np.log10(2500))
    pts=[(0.002,-0.6),(0.003,2.3),(0.005,6.3),(0.01,9.8),(0.02,10.7),(0.05,8.7),(0.1,5.4),(0.2,0.5),(0.5,-6.5),(1,-12),(2,-18.5),(5,-27)]
    return np.interp(np.log10(St),np.log10([p[0] for p in pts]),[p[1] for p in pts])
yd=104.75666519834749-0.04095841242599516*ys
mask=np.abs(yd-rough(u))<2.0
for it in range(8):
    coef=np.polyfit(u[mask],yd[mask],6)
    r=yd-np.polyval(coef,u)
    sig=np.std(r[mask]); mask=np.abs(r)<max(2.5*sig,0.4)
print('n',mask.sum(),'sigma dB',np.std(r[mask]))
np.save('pts5.npy',np.c_[u[mask],yd[mask]])
for St in [0.002,0.003,0.005,0.007,0.01,0.015,0.02,0.03,0.05,0.07,0.1,0.15,0.2,0.3,0.5,0.7,1,1.5,2,3,5]:
    uu=np.log10(St/0.002)/np.log10(2500)
    near=mask&(np.abs(u-uu)<0.006)
    print(St, round(float(np.polyval(coef,uu)),2), 'raw', np.round(yd[near],2)[:6])
im=Image.open('h16-16.png').convert('RGB'); dr=ImageDraw.Draw(im)
for x,y in zip(xs[mask],ys[mask]): dr.point((x,y),fill=(255,0,0))
uu=np.linspace(0,1,600); X=(np.log10(0.002)+uu*np.log10(2500)+4.5749258859034345)/0.0016251195848278762; Y=(104.75666519834749-np.polyval(coef,uu))/0.04095841242599516
dr.line(list(zip(X,Y)),fill=(0,200,0),width=2)
im.crop((1140,2040,3260,3540)).resize((1060,750)).save('ov5b.png')
np.save('coef5b.npy',coef)
