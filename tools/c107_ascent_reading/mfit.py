import sys,pickle,json
exec(open('mz.py').read().split("if __name__")[0])
cal=pickle.load(open('mcal.pkl','rb'))
# rough angle of each cluster, by eye (degrees)
AL={15:(-3.2,-.3,2.6,5.6,10.5,15.6),16:(-2.6,1,5.8,10.8,15.8),17:(-2.4,.7,4.6,11.6,16.6),18:(-3.4,.3,5.4,10.4,15.4),
19:(-3.2,.6,5.5,10.5,15.5),20:(-2.8,.8,5.7,10.7,15.7),21:(-2.4,.4,6.5,11.6,16.5),22:(-3.1,.4,5.5,10.4,15.4),
23:(-3.1,.8,2.6,5.6,10.7,15.6),24:(-3,.6,5.7,10.7,15.7),25:(-2.4,.4,3.5,6.6,11.6,16.5),26:(-3.2,.5,5.6,10.6,15.7),
27:(-3.2,-.3,.8,2.6,5.6,10.5,15.6),28:(-3,1,5.7,10.7,15.7),29:(-2.4,.5,3.5,4.6,6.6,11.6,16.5),30:(-3.3,.4,5.5,10.5,15.5)}
SH={4:{'circle':'cone 3+4','square':'cone 3+6','triangle':'cone 3+8'},5:{'circle':'ogive 5+2','square':'ogive 5+4','triangle':'ogive 5+6'},
6:{'circle':'ogive 3+6','square':'ogive 5+6'},7:{'circle':'cone 3+6','square':'ogive 3+6'}}
MA=(1.50,1.90,2.36,2.86)
def template(kind,s):
    r=int(s*1.5)+6; y,x=np.mgrid[-r:r+1,-r:r+1]
    if kind=='circle': d=np.hypot(x,y)-s
    elif kind=='square': d=np.maximum(abs(x),abs(y))-s*0.93
    else:  # equilateral about its centroid, half width s
        h=s*1.75; sl=h/s; d=np.maximum(y-h/3,(sl*abs(x)-(y+2*h/3))/np.hypot(1,sl))
    e=abs(d)<=1.2; i=(abs(d)>3)&(abs(d)<=5); return (x[e],y[e]),(x[i],y[i])
def nogrid(im,c):
    """True where no grid line runs: minor lines every 1 deg and every 0.5"""
    H,W=im.shape; A=np.array(c['coef']); X,Y=np.meshgrid(np.arange(W),np.arange(H)); a=A[0,0]*X+A[1,0]*Y+A[2,0]; v=A[0,1]*X+A[1,1]*Y+A[2,1]
    return (abs(a-np.rint(a))>0.23)&(abs(v*2-np.rint(v*2))>0.27)
def run(p,sizes,write=False):
    im=load(S+'c107d',SRC,p)<DARK_BELOW; c=cal[p]; free=nogrid(im,c); A=np.array(c['coef'])[:2].T; b=np.array(c['coef'])[2]
    fig=4+(p-15)//4; mach=MA[(p-15)%4]; out=[]
    for off,item,lo,hi in ((0,'Cm',-1.6,2.0),(80,'CN',-1.4,3.6)):
        for al in AL[p]:
            for kind,shape in SH[fig].items():
                best=[]
                for s in sizes:
                    (ox,oy),(ix,iy)=template(kind,s)
                    x0,y0=np.linalg.solve(A,np.array([al,(lo+hi)/2-off])-b); n=int((hi-lo)/2*c['scale'][1])
                    for dy in range(-n,n+1):
                        for dx in range(-6,7):
                            X,Y=int(round(x0))+dx,int(round(y0))+dy
                            f=free[Y+oy,X+ox]; g=free[Y+iy,X+ix]
                            if f.sum()<12 or g.sum()<8: continue
                            sc=im[Y+oy,X+ox][f].mean()-0.6*im[Y+iy,X+ix][g].mean(); best.append((sc,X,Y,s))
                best.sort(reverse=True); sc,X,Y,s=best[0]; v=np.array([X,Y,1.])@np.array(c['coef'])
                rival=next((q for q in best if abs(q[2]-Y)>4),(0,0,0,0)); w=np.array([rival[1],rival[2],1.])@np.array(c['coef'])
                near=[q for q in best if q[0]>=sc-0.05 and abs(q[2]-Y)<=4]; spread=max(abs(q[2]-Y) for q in near)
                out.append(dict(p=p,fig=fig,mach=mach,shape=shape,kind=kind,item=item,alpha=float(v[0]),value=float(v[1]+off),score=float(sc),size=s,rival=float(w[1]+off),rscore=float(rival[0]),spread=float(spread),px=(X,Y)))
    return out
if __name__=='__main__':
    from collections import Counter
    allr=[]
    for p in [int(a) for a in sys.argv[1:]]:
        r=run(p,(10,11,12)); allr+=r; print(p,Counter((q['kind'],q['size']) for q in r))
        for q in r: print('  ',q['shape'],q['item'],*(f"{q[k]:.2f}" for k in ('alpha','value','score','rival','rscore','spread')))
    json.dump(allr,open('m_raw.json','w'))
