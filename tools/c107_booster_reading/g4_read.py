"""Set G4 (ARL-TR-3162 fig. 26, PDF p. 41, reprinted from AIAA 93-0035 fig. 6): centres of the solid squares, read twice, and the curve at Mach 0.7.
Usage: g4_read.py image.png out.json; image.png from `pdfimages -png`. `sq`: centre of the ink left after a 13 x 13 px erosion; `eye`: by eye."""
import sys
import numpy as np, json
from PIL import Image
g=(np.asarray(Image.open(sys.argv[1]).convert('L'))<128).astype(float)
def line(axis,lo,hi,a,b):
    w=g[lo:hi,a:b] if axis=='y' else g[a:b,lo:hi]; m=w.mean(1 if axis=='y' else 0); k=np.argwhere(m>.5*m.max()).ravel(); return lo+(k*m[k]).sum()/m[k].sum()
Y=[(.030,42,(320,390)),(.025,151,(320,390)),(.020,260,(320,390)),(.010,472,(575,650)),(.005,580,(560,650)),(0,688,(320,400))]
X=[(0,305,(200,240)),(.5,399,(55,95)),(1.0,491,(55,110)),(1.5,583,(60,130)),(2.0,675,(230,290)),(2.5,767,(360,430)),(3.0,854,(220,300)),(3.5,948,(200,300))]
yt=[(line('y',p-8,p+9,*r),v) for v,p,r in Y]; xt=[(line('x',p-8,p+9,*r),v) for v,p,r in X]
print([round(p,1) for p,_ in yt],[round(p,1) for p,_ in xt])
py=np.polyfit(*zip(*yt),1); px=np.polyfit(*zip(*xt),1)
print('ticks scatter y %.5f x %.3f'%(np.std(np.polyval(py,[p for p,_ in yt])-[v for _,v in yt]),np.std(np.polyval(px,[p for p,_ in xt])-[v for _,v in xt])))
sq=[(400.8,106.1),(448.6,161.8),(463.5,120.0),(483.0,261.2),(516.5,333.5),(555.7,360.0),(647.3,213.3),(769.7,324.2),(942.1,426.1)]
eye=[(401,106),(449,163),(465,120),(484,262),(518,335),(556,361),(647,213),(770,325),(942,427)]
pts=[(round(float(np.polyval(px,x)),3),round(float(np.polyval(py,y)),5),round(float(np.polyval(py,e[1])),5)) for (x,y),e in zip(sq,eye)]
for p in pts: print(p)
print('half a symbol',abs(12*py[0]))
x7=(0.7-px[1])/px[0]; print('M .7 at px',x7)
for c in range(int(x7)-3,int(x7)+5):
    k=np.argwhere(g[95:165,c]).ravel()+95; print(c,round(float(np.polyval(px,c)),3),k.min(),k.max(),round(float(np.polyval(py,(k.min()+k.max())/2)),5))
json.dump(pts,open(sys.argv[2],'w'))
