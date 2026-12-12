import sys
from PIL import Image
import numpy as np
def label(m):
    H,W=m.shape; lab=np.zeros((H,W),int); n=0
    for y in range(H):
        for x in range(W):
            if m[y,x] and not lab[y,x]:
                n+=1; st=[(y,x)]; lab[y,x]=n
                while st:
                    cy,cx=st.pop()
                    for dy in(-1,0,1):
                        for dx in(-1,0,1):
                            yy,xx=cy+dy,cx+dx
                            if 0<=yy<H and 0<=xx<W and m[yy,xx] and not lab[yy,xx]:
                                lab[yy,xx]=n; st.append((yy,xx))
    return lab,n
im=np.asarray(Image.open(sys.argv[1]).convert('RGB')).astype(int)
r,g,b=im[...,0],im[...,1],im[...,2]
purple=(b>180)&(r>90)&(r<190)&(g<140)&(b-g>80)
red=(r>190)&(g<120)&(b<120)
for name,m in (('purple',purple),('red',red)):
    lab,n=label(m)
    out=[]
    for i in range(1,n+1):
        ys,xs=np.nonzero(lab==i)
        if len(xs)<6: continue
        out.append((xs.mean(),ys.mean(),len(xs),xs.min(),xs.max(),ys.min(),ys.max()))
    print(name,n)
    for o in sorted(out): print('  %.2f %.2f n=%d x[%d,%d] y[%d,%d]'%o)
