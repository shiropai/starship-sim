import numpy as np
from PIL import Image
a=np.array(Image.open('h16-16.png').convert('L')); d=a<140
top,bot,left,right=2063,3530,1157.5,3247
def y2db(y): return 20-(y-top)/(bot-top)*60
def x(St): return left+np.log10(St/0.002)/np.log10(2500)*(right-left)
for St in [0.002,0.0025,0.003,0.004,0.005,0.007,0.01,0.012,0.015,0.02,0.025,0.03,0.04,0.05,0.07,0.1,0.15,0.2,0.3,0.4,0.5,0.7,1.0,1.5,2.0,3.0,4.0,5.0]:
    c=int(round(x(St)))
    c=min(max(c,int(left)+6),int(right)-6)
    ys=np.where(d[top+6:bot-6,c])[0]+top+6
    runs=[];
    if len(ys):
        s=p=ys[0]
        for y in ys[1:]:
            if y!=p+1: runs.append((s,p)); s=y
            p=y
        runs.append((s,p))
    print(St,c,[(round(y2db((s+e)/2),2),e-s+1) for s,e in runs])
