import sys,json,itertools; import numpy as np
from PIL import Image,ImageDraw
KINDS=['circle','square','diamond','triangle','right']
def poly(kind):
    if kind=='circle': t=np.linspace(0,2*np.pi,41); return np.c_[10.5*np.cos(t),10.5*np.sin(t)]
    P={'square':[(-10,-10.5),(10,-10.5),(10,10.5),(-10,10.5)],'diamond':[(-13,0),(0,-13),(13,0),(0,13)],
       'triangle':[(-10.5,7.5),(10.5,7.5),(0,-14)],'right':[(-10.5,8.5),(11.5,8.5),(-10.5,-12.5)]}[kind]
    return np.array(P+P[:1],float)
def pts(kind):
    p=poly(kind); out=[]
    for a,b in zip(p[:-1],p[1:]):
        n=max(int(np.hypot(*(b-a))),1); out+=[a+(b-a)*k/n for k in range(n)]
    return np.array(out)
PT={k:pts(k) for k in KINDS}
def column(im,cx,cy,kinds,half,dxs=range(-4,7),win=65):
    """joint fit: y of every marker and one x for the column"""
    ys=np.arange(cy-half,cy+half+1); best=None
    dark=im; 
    for dx in dxs:
        x0=cx+dx; own={}; masks={}
        for k in kinds:
            s=[];m=[]
            for y in ys:
                c=np.rint(PT[k][:,0]+x0).astype(int); r=np.rint(PT[k][:,1]+y).astype(int)
                v=dark[r,c]; s.append(v.mean()); 
                M=np.zeros((2*win+1,61),bool); rr=r-int(cy)+win; cc=c-int(cx)+30
                for a in (-1,0,1):
                    for b in (-1,0,1): M[np.clip(rr+a,0,2*win),np.clip(cc+b,0,60)]=True
                m.append(M)
            own[k]=np.array(s); masks[k]=np.array(m)
        D=dark[int(cy)-win:int(cy)+win+1,int(cx)-30:int(cx)+31].astype(float)
        good={k:np.nonzero(own[k]>=max(own[k].max()-.18,.6*own[k].max()))[0] for k in kinds}
        for start in range(4):
            rng=np.random.default_rng(start); pos={k:(good[k][own[k][good[k]].argmax()] if start==0 else rng.choice(good[k])) for k in kinds}
            last=-1
            for it in range(8):
                for k in kinds:
                    oth=np.zeros_like(D,bool)
                    for j in kinds:
                        if j!=k: oth|=masks[j][pos[j]]
                    free=D*(~oth); cand=good[k]
                    sc=(masks[k][cand]*free).sum((1,2))/60+4*own[k][cand]
                    pos[k]=cand[sc.argmax()]
                un=np.zeros_like(D,bool)
                for j in kinds: un|=masks[j][pos[j]]
                tot=(D*un).sum()/60+4*sum(own[j][pos[j]] for j in kinds)
                if tot<=last+1e-9: break
                last=tot
            if best is None or last>best[0]: best=(last,x0,{k:float(ys[pos[k]]) for k in kinds},{k:float(own[k][pos[k]]) for k in kinds})
    return best
COL=dict(circle=(230,0,0),square=(0,0,255),diamond=(0,150,0),triangle=(200,0,200),right=(230,130,0))
def overlay(p,cells,fits,out,W=50,H=130,F=4):
    g=Image.open(f'k/XR{p}.png'); n=max(map(len,cells)); o=Image.new('RGB',(n*(W*F+4),len(cells)*(H*F+4)),(255,255,255))
    for r,row in enumerate(cells):
        for c,(x,y) in enumerate(row):
            q=g.crop((x-W//2,y-H//2,x+W//2,y+H//2)).resize((W*F,H*F),0).point(lambda v:195 if v<128 else 255).convert('RGB'); d=ImageDraw.Draw(q)
            x0,Y=fits[r][c]
            for k,yy in Y.items(): d.line([tuple(((a-x+W//2+.5)*F,(b-y+H//2+.5)*F)) for a,b in poly(k)+[x0,yy]],fill=COL[k],width=2)
            for t in range(-H//2,H//2):
                if (y+t)%20==0: d.text((2,(t+H//2+.5)*F-5),str(y+t),fill=0)
            o.paste(q,(c*(W*F+4),r*(H*F+4)))
    o.save(out)
