import numpy as np
from PIL import Image
a=np.array(Image.open('h20-20.png').convert('L'))<140
yr=np.array([829.5,1061,1293,1524,1756]); yv=np.array([5,0,-5,-10,-15.]); b,c0=np.polyfit(yr,yv,1)
xr=np.array([1134.5,1367,1601,1830.5,2062,2291.5,2527,2756.5,2990.5,3224.5]); xv=np.arange(0,181,20.); k,m=np.polyfit(xr,xv,1)
def runs(col,y0=420,y1=1972):
    idx=np.where(a[y0:y1,col])[0]+y0
    out=[]
    if len(idx)==0: return out
    s=p=idx[0]
    for y in idx[1:]:
        if y!=p+1: out.append((s,p)); s=y
        p=y
    out.append((s,p)); return out
for t in list(range(20,181,5)):
    c=int(round((min(t,179.3)-m)/k))
    print(t, [ (round(c0+b*(s+e)/2,2), e-s+1) for s,e in runs(c)])
