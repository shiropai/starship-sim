import sys,pickle
exec(open('mcal.py').read().split('out={}')[0])
from PIL import ImageDraw
def edge(im,axis,sign):
    """line through the first gridded pixel along rows (axis 0) or columns (axis 1)"""
    a=im if axis==0 else im.T
    if sign<0: a=a[:,::-1]
    k=60; s=np.cumsum(np.pad(a.astype(float),((0,0),(1,0))),1); share=(s[:,k:]-s[:,:-k])/k
    pts=[]
    for t in range(0,a.shape[0],7):
        ok=np.nonzero((share[t]>0.2)&a[t,:share.shape[1]])[0]
        if len(ok): pts.append((t,ok[0]))
    p=np.array(pts,float); m=np.median(p[:,1]); p=p[abs(p[:,1]-m)<60]
    for tol in (30,12,5,2.5):
        f=np.polyfit(p[:,0],p[:,1],1); p=p[abs(np.polyval(f,p[:,0])-p[:,1])<tol]
    if sign<0: f=np.array([-f[0],a.shape[1]-1-f[1]])
    return (f[1],f[0]),len(p)
def grid(im):
    L,R=edge(im,0,1),edge(im,0,-1); T,B=edge(im,1,1),edge(im,1,-1)
    c=lambda v,h: cm.axes_crossing(v,h)
    px=[c(L[0],T[0]),c(R[0],T[0]),c(L[0],B[0]),c(R[0],B[0])]; coef,res=cm.affine(px,[(-20,10),(200,10),(-20,-90),(200,-90)])   # tens of units below the top
    # refine on the heavy lines at alpha 0,20 .. and every 10 units
    for _ in range(3):
        A=np.array(coef)[:2].T; b=np.array(coef)[2]; inv=lambda u:np.linalg.solve(A,np.array(u,float)-b)
        P,D=[],[]
        for al in range(-10,60,10):
            for y in (0,-10,-60,-70,-80):
                x0,y0=inv((al,y)); X,Y=int(round(x0)),int(round(y0)); w=9; h=42
                sub=im[Y-h:Y+h,X-w:X+w+1].mean(0)+0; row=im[Y-w:Y+w+1,X-h:X+h].mean(1)
                f=lambda v:(lambda g:(np.arange(-w,w+1)*g).sum()/g.sum() if g.sum()>0 else 0)(np.clip(v-0.8*v.max(),0,None))
                P.append((X+f(sub),Y+f(row))); D.append((al,y))
        P,D=np.array(P),np.array(D,float)
        keep=np.ones(len(P),bool)
        for _ in range(3):
            coef,_r=cm.affine(P[keep],D[keep]); r=np.hstack([P,np.ones((len(P),1))])@coef-D; keep=(abs(r)<[0.3,0.15]).all(1)
    return coef,abs(r[keep]).max(0),keep.sum()
if __name__=='__main__':
    P=[int(a) for a in sys.argv[1:]]; W=760; o=Image.new('RGB',(W*len(P),1130),'white'); cal={}
    for k,p in enumerate(P):
        im=load(S+'c107d',SRC,p)<DARK_BELOW; coef,res,n=grid(im); sc=np.array(cm.scales(coef))
        cal[p]=dict(coef=coef,residual=res,scale=sc); print(p,'residual',res.round(3),'lines',n,'scale',sc.round(2))
        for j,(off,lo,hi) in enumerate(((0,-2.2,3.2),(80,-1.8,4.4))):
            ys=np.arange(hi,lo,-(hi-lo)/(520 if j==0 else 600)); xs=np.arange(-7,19,26/W)
            A=np.array(coef)[:2].T; b=np.array(coef)[2]; X,Y=np.meshgrid(xs,ys-off); q=np.linalg.solve(A,np.stack([X.ravel()-b[0],Y.ravel()-b[1]]))
            v=im[np.rint(q[1]).astype(int),np.rint(q[0]).astype(int)].reshape(X.shape); H=520 if j==0 else 600
            o.paste(Image.fromarray(np.where(v,0,255).astype('uint8')),(W*k,0 if j==0 else 530)); D=ImageDraw.Draw(o)
            for g in range(int(np.ceil(lo)),int(hi)+1): D.text((W*k+2,(0 if j==0 else 530)+(hi-g)/(hi-lo)*H-5),str(g),fill='red')
            for g in (0,5,10,15): D.text((W*k+(g+7)/26*W-4,(0 if j==0 else 530)+2),str(g),fill='red')
    o.save(f'Mz{P[0]}.png')
    try: old=pickle.load(open('mcal.pkl','rb'))
    except Exception: old={}
    pickle.dump({**old,**cal},open('mcal.pkl','wb'))
