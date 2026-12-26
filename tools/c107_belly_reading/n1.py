from det import *
import sys
CN={293:.301,295:.600,299:.800,301:.899,302:.950,303:.999,304:1.050,305:1.099}
CM={306:.301,308:.600,312:.800,314:.899,315:.951,316:1.001,317:1.050,318:1.100}
YSHIFT={295:-.5,301:-.5,303:-.5,308:-.5,315:-.5}   # the line of the title was taken as the frame (checked against the printed labels)
SHIFT={295:2.0}   # first line found was the paper edge, not the frame (checked against the printed frame)
def clean(im,cal,xs,ys):
    out=im.copy()
    for x in xs:
        a=inverse(cal,x,ys[0]);b=inverse(cal,x,ys[-1])
        for r in range(int(min(a[1],b[1])),int(max(a[1],b[1]))):
            c=a[0]+(b[0]-a[0])*(r-a[1])/(b[1]-a[1]); w=im[r,int(c)-9:int(c)+10]; run=np.nonzero(w)[0]
            if len(run) and run[-1]-run[0]<=7: out[r,int(c)-9:int(c)+10]=False
    for y in ys:
        a=inverse(cal,xs[0],y);b=inverse(cal,xs[-1],y)
        for c in range(max(0,int(a[0])),min(im.shape[1],int(b[0]))):
            r=a[1]+(b[1]-a[1])*(c-a[0])/(b[0]-a[0]); w=im[int(r)-8:int(r)+9,c]; run=np.nonzero(w)[0]
            if len(run) and run[-1]-run[0]<=7: out[int(r)-8:int(r)+9,c]=False
    return out
def setup(p):
    k='N' if p<306 else 'M'
    a=(16,12,56,2,5.0,-.5) if k=='N' else (16,9,56,2,2.5,-.5)
    g,im,cal,nc,nr=page(f'q{p}.pgm',*a,rowspace=143 if k=='N' else 191)
    if p in SHIFT:
        c=np.array(cal['coef']); (c if c.shape[0]==2 else c.T)[0,2]+=SHIFT[p]; cal['coef']=c
    if p in YSHIFT:
        c=np.array(cal['coef']); (c if c.shape[0]==2 else c.T)[1,2]+=YSHIFT[p]; cal['coef']=c
    return k,g,im,cal
if __name__=='__main__':
  for p in map(int,sys.argv[1:]):
    k,g,im,cal=setup(p)
    xs=list(range(56,89,2)); ys=[5-.5*i for i in range(13)] if k=='N' else [2.5-.5*i for i in range(10)]
    t=inverse(cal,56,ys[0]); b=inverse(cal,88,ys[-1])
    box=(int(t[1])+25,int(b[1])-25,max(45,int(min(t[0],b[0]))-20),min(im.shape[1]-45,int(b[0])))
    e=clean(im,cal,xs,ys)
    f={'circle':detect(e,box,'circle',.45),'square':detect(e,box,'square',.45),'tri':detect(e,box,'tri',.5)}
    print(p,cal['residual'].round(4),{q:len(v) for q,v in f.items()})
    lo=int(np.percentile([r for v in f.values() for _,r,_ in v],1))-60; hi=int(np.percentile([r for v in f.values() for _,r,_ in v],99))+60
    overlay(g,cal,f,f'o{p}.png',(lo,hi,box[2],box[3]),xs,ys,.85)
