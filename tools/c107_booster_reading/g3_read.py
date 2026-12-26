"""Set G3 (ARL-TR-2318 fig. 16, PDF p. 30, reprinted DERA points): fins 1 and 3, read twice. Usage: g3_read.py crop.png out.json; the crop is
x 250-2350, y 200-1700 of `pdftoppm -r 300 -gray`. First reading: the marker outline that covers most ink; second: outer edge of the marker."""
import sys
import numpy as np, json
from PIL import Image
a=(np.asarray(Image.open(sys.argv[1]).convert('L'))<128).astype(float)
yt=[(150,.8),(249.5,.7),(348.5,.6),(445.5,.5),(541.5,.4),(639.5,.3),(737.5,.2),(834.5,.1),(930.5,0),(1026.5,-.1),(1122.5,-.2)]
xt=[(512.5,-5),(895.5,5),(1088.5,10),(1281.5,15),(1474.5,20),(1668,25)]
py=np.polyfit([p for p,_ in yt],[v for _,v in yt],1); px=np.polyfit([p for p,_ in xt],[v for _,v in xt],1)
print('scatter of ticks: y %.4f, x %.3f'%(np.std(np.polyval(py,[p for p,_ in yt])-[v for _,v in yt]),np.std(np.polyval(px,[p for p,_ in xt])-[v for _,v in xt])))
# the x axis falls 931 -> 927 px between the ends, so the paper is turned; take it out about the y axis
turn=(927-931)/(1668-513)
def value(x,y): return float(np.polyval(px,x)), float(np.polyval(py,y-turn*(x-520)))
N=[(551,1072),(628,999),(783,850),(859,777),(1012,631),(1167,497),(1322,384),(1477,278),(1632,187)]
R=10.4
def ring(kind,cx,cy):
    t=np.linspace(0,2*np.pi,160,endpoint=False)
    if kind=='o': return cx+R*np.cos(t),cy+R*np.sin(t)
    r=R/(abs(np.cos(t))+abs(np.sin(t))); return cx+r*np.cos(t),cy+r*np.sin(t)
def score(kind,cx,cy,a=a):
    x,y=ring(kind,cx,cy); x0=np.floor(x).astype(int); y0=np.floor(y).astype(int); u=x-x0; v=y-y0
    return (a[y0,x0]*(1-u)*(1-v)+a[y0,x0+1]*u*(1-v)+a[y0+1,x0]*(1-u)*v+a[y0+1,x0+1]*u*v).mean()
out={'fin1':[],'fin3':[]}
for x,y in N:
    for kind,name,lo,hi in (('o','fin1',-10,4),('d','fin3',-6,14)):
        best=max((score(kind,cx,cy),cx,cy) for cx in np.arange(x-4,x+4.1,.5) for cy in np.arange(y+lo,y+hi,.5))
        s,cx,cy=best
        # second reading: outer edge on the marker's own axis, top of the circle or bottom corner of the diamond, less half its height
        c=int(round(cx)); col=a[:,c-1:c+2].max(1)
        if kind=='o':
            k=int(cy-R)-4
            while not col[k]: k+=1
            cy2=k+R+.5-1.0+.5
        else:
            k=int(cy+R)+5
            while not col[k]: k-=1
            cy2=k-R-.5+1.0-.5
        A=value(cx,cy); B=value(cx,cy2); out[name].append((round(A[0],2),round(A[1],4),round(B[1],4))); print(name,'score %.2f'%s,cx,cy,cy2,'alpha %.2f'%A[0],'%.4f %.4f'%(A[1],B[1]))
d=np.array([p[1]-p[2] for v in out.values() for p in v]); print('mean diff %.4f rms/sqrt2 %.4f; half a marker %.4f'%(d.mean(),np.sqrt((d**2).mean()/2),abs(R*py[0])))
json.dump(out,open(sys.argv[2],'w'))
