"""Reads every symbol of the C_N and C_m charts of DMS-DR-1228 (Mach 0.8 to 1.1): python fin.py THRESHOLD OUT.json"""
import json,sys; import numpy as np
from PIL import Image,ImageDraw
sys.path.insert(0,'b'); from read import comb,fit,value,BOTTOM
M=(.8,.9,.95,1.05,1.1); TH=int(sys.argv[1])
PAGES={**{40+k:('CN',m,'basic') for k,m in enumerate(M)},**{60+k:('CM',m,'basic') for k,m in enumerate(M)},**{100+k:('CN',m,'small') for k,m in enumerate(M)},**{120+k:('CM',m,'small') for k,m in enumerate(M)}}
NAMES={'basic':dict(circle='B1',triangle='B1S1',diamond='B1S1V1',square='B2S1V1'),'small':dict(circle='B1',triangle='B1V2',diamond='B1S1V2',square='B2V2')}
def frame(im,p,coef):
    n,q0=(17,111.7) if coef=='CN' else (19,99.4)
    v=np.mean([im[:2500,x:x+40].mean(1) for x in (620,760,900)],0)
    if coef=='CN': bot=BOTTOM[p]
    else: bot=max(y for y in range(2100,2330) if v[y]>.8)      # the bottom axis is the last full line above the lettering
    a=int(bot-q0*(n-1)-25); t,o,q=comb(v[a:a+int(q0*(n-1))+45],q0,n); ys=[a+o+q*k for k in range(n-1,-1,-1)]
    b=int(ys[0]); w=im[b-95:b-15].mean(0); t2,o2,q2=comb(w[200:2520],236.5,10); xs=[200+o2+q2*k for k in range(10)]
    return ys,xs,round(t/n,2),round(t2/10,2),bot
def fitted(B,ys,xs,coef):
    import read
    if coef=='CN': return fit(B,ys,xs)
    # the same fit with the moment values: feed 17 of the 19 lines twice would lose the ends, so rescale the labels
    src=read.fit.__code__
    vals=[-.5+.1*k for k in range(19)]
    out=[]
    for hor,lines,v_ in ((1,ys,vals),(0,xs,[45+5*k for k in range(10)])):
        obs=[]; span=np.linspace(xs[0]+20,xs[-1]-20,90) if hor else np.linspace(ys[-1]+20,ys[0]-20,90)
        for g,v in zip(lines,v_):
            for t in span:
                t=int(t); s=int(round(g)); w=30; pr=B[s-w:s+w+1,t] if hor else B[t,s-w:s+w+1]; q=np.nonzero(pr)[0]
                if len(q) and q[-1]-q[0]<=7: obs.append((s-w+(q[0]+q[-1])/2,t,v))
        o=np.array(obs); keep=np.ones(len(o),bool)
        for tol in (30,15,8,5,4,3,3):
            A=np.c_[np.ones(keep.sum()),o[keep,0],o[keep,1],o[keep,0]*o[keep,1]/1e6]; p=np.linalg.lstsq(A,o[keep,2],rcond=None)[0]
            r=o[:,2]-(p[0]+p[1]*o[:,0]+p[2]*o[:,1]+p[3]*o[:,0]*o[:,1]/1e6); keep=abs(r/p[1])<tol
        out.append((p,float(np.sqrt((r[keep]**2).mean())),int(keep.sum()),len(set(o[keep,2]))))
    return out
S=8
def template(kind,h):
    n=45; im=Image.new('L',(n*S,n*S),0); d=ImageDraw.Draw(im); c=(n//2+.5)*S; H=h*S; w=int(5*S)
    P={'circle':[(H*np.cos(a),H*np.sin(a)) for a in np.linspace(0,2*np.pi,60)],'diamond':[(0,-H),(H,0),(0,H),(-H,0),(0,-H)],
       'square':[(-H,-H),(H,-H),(H,H),(-H,H),(-H,-H)],'triangle':[(0,-H),(H,H*.72),(-H,H*.72),(0,-H)]}[kind]
    d.line([(c+x,c+y) for x,y in P]+[(c+P[1][0],c+P[1][1])],fill=255,width=w,joint='curve')
    return np.array(im.resize((n,n),Image.BOX),float)/255
SIZES={'circle':(12,13,14),'diamond':(12.5,13.5),'square':(11,12,13),'triangle':(12,13,14)}
def ncc(im,t):
    m=np.ones_like(t); yy,xx=np.mgrid[:45,:45]-22; m[(np.abs(yy)>18)|(np.abs(xx)>18)]=0
    n=m.sum(); T=(t-(t*m).sum()/n)*m; F=np.fft.rfft2; sh=im.shape; I=F(im)
    cor=lambda k: np.roll(np.fft.irfft2(I*np.conj(F(k,sh)),sh),(22,22),(0,1))
    mean=cor(m)/n; var=np.maximum(cor(m)/n-mean**2,1e-3)          # the image is 0 or 1
    return cor(T)/np.sqrt(var*n*(T**2).sum())
if __name__=='__main__':
    out=[]; TT=[(k,h,template(k,h)) for k,v in SIZES.items() for h in v]
    for p,(coef,mach,fins) in PAGES.items():
        g=np.array(Image.open(f'b/h{p}.png').convert('L')); im=(g<TH).astype(float); ys,xs,a,b,bot=frame(im,p,coef); c=fitted(im>0,ys,xs,coef)
        best={}
        for k,h,t in TT:
            s=ncc(im,t); best[k]=np.maximum(best.get(k,-1),s)
        K=list(best); A=np.stack([best[k] for k in K]); w=A.max(0); w[:int(ys[-1])+12]=-1; w[int(ys[0])-12:]=-1; w[:,:int(xs[0])+12]=-1; w[:,int(xs[-1])-12:]=-1; pk=[]
        while True:
            i=np.unravel_index(w.argmax(),w.shape)
            if w[i]<.45 or len(pk)>85: break
            k=int(A[:,i[0],i[1]].argmax()); order=np.sort(A[:,i[0],i[1]])
            # sub-pixel: parabola
            f=A[k]; y,x=map(int,i); dy=(f[y-1,x]-f[y+1,x])/(2*(f[y-1,x]-2*f[y,x]+f[y+1,x])-1e-9); dx=(f[y,x-1]-f[y,x+1])/(2*(f[y,x-1]-2*f[y,x]+f[y,x+1])-1e-9)
            pk.append((K[k],round(float(w[i]),2),round(float(order[-1]-order[-2]),2),x+float(np.clip(dx,-1,1)),y+float(np.clip(dy,-1,1)))); w[max(0,y-9):y+10,max(0,x-9):x+10]=-1
        for k,s,d,x,y in pk:
            al,v=value(c,x,y); out.append(dict(page=p,coef=coef,mach=mach,shape=k,config=NAMES[fins][k],score=s,margin=d,x=round(x,1),y=round(y,1),alpha=round(float(al),3),value=round(float(v),4)))
        print(p,coef,mach,'frame',a,b,bot,'cal %.4f %.3f lines %d %d'%(c[0][1],c[1][1],c[0][3],c[1][3]),{k:sum(q[0]==k for q in pk) for k in K},'scores',sorted(q[1] for q in pk)[:14])
    json.dump(out,open(sys.argv[2],'w'))
