import sys
from PIL import Image
import numpy as np
im=np.asarray(Image.open(sys.argv[1]).convert('RGB')).astype(int)
r,g,b=im[...,0],im[...,1],im[...,2]
m=(b>180)&(r>90)&(r<190)&(g<140)&(b-g>80)
y0,y1,x0,x1=240,262,242,262
sub=m[y0:y1,x0:x1]
yy,xx=np.mgrid[y0:y1,x0:x1]
best=None
for rad in np.arange(4.2,5.4,0.2):
  for ax in np.arange(250,258,0.5):
    for ay in np.arange(243,252,0.5):
      da=(xx-ax)**2+(yy-ay)**2<=rad*rad
      for bx in np.arange(246,254,0.5):
        for by in np.arange(249,258,0.5):
          d=da|((xx-bx)**2+(yy-by)**2<=rad*rad)
          e=(d!=sub).sum()
          if best is None or e<best[0]: best=(e,rad,ax,ay,bx,by)
print(best)
