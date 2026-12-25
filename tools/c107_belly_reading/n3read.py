import n3; from n3 import *
def outline(kind,s=11):
    P=[]; h=s
    if kind=='circle': P=[(h*np.cos(t),h*np.sin(t)) for t in np.linspace(0,2*np.pi,90)]
    else:
        V={'tri':[(0,-h),(.87*h,h),(-.87*h,h)],'diamond':[(0,-h),(.83*h,0),(0,h),(-.83*h,0)],'square':[(-h,-h),(h,-h),(h,h),(-h,h)],'right':[(-h,-h),(h,h),(-h,h)]}.get(kind)
        if kind=='dee': P=[(-h,y) for y in np.linspace(-h,h,23)]+[(x,-h) for x in np.linspace(-h,0,11)]+[(x,h) for x in np.linspace(-h,h,23)]+[(h*np.sin(t),-h*np.cos(t)) for t in np.linspace(0,np.pi/2,18)]+[(h,y) for y in np.linspace(0,h,11)]
        else:
            for a,b in zip(V,V[1:]+V[:1]): P+=[tuple(np.add(a,np.multiply(t,np.subtract(b,a)))) for t in np.linspace(0,1,24,endpoint=False)]
    edge={(int(round(x))+dx,int(round(y))+dy) for x,y in P for dx in (0,) for dy in (0,)}
    fat={(x+a,y+b) for x,y in edge for a in range(-3,4) for b in range(-3,4)}
    c=np.mean(P,axis=0); inner={(int(round(c[0]+(x-c[0])*f)),int(round(c[1]+(y-c[1])*f))) for x,y in P for f in (.2,.35,.5,.6)}-fat
    return np.array(sorted(edge)),np.array(sorted(inner))
def grid_mask(cal,n,shape):
    m=np.zeros(shape,bool)
    for u in range(0,n+1):
        q=[pos(cal,u,4-.25*j) for j in range(23)]
        for (x0,y0),(x1,y1) in zip(q,q[1:]):
            for y in range(int(y0),int(y1)+1): x=x0+(x1-x0)*(y-y0)/(y1-y0); m[y,max(0,int(round(x))-2):int(round(x))+3]=True
    for i in range(56):
        q=[pos(cal,u,4-.1*i) for u in range(0,n+1,5)]
        for (x0,y0),(x1,y1) in zip(q,q[1:]):
            for x in range(int(x0),int(x1)+1): y=y0+(y1-y0)*(x-x0)/(x1-x0); m[max(0,int(round(y))-2):int(round(y))+3,x]=True
    return m
def smap(im,mask,box,kind,s):
    r0,r1,c0,c1=box; e,i=outline(kind,s); a=(im&~mask).astype(np.float32); w=(~mask).astype(np.float32)
    def f(o):
        t=np.zeros((r1-r0,c1-c0),np.float32); v=t.copy()
        for dx,dy in o: t+=a[r0+dy:r1+dy,c0+dx:c1+dx]; v+=w[r0+dy:r1+dy,c0+dx:c1+dx]
        return t/np.maximum(v,.62*len(o))
    return f(e)-.5*f(i)
KN=['circle','tri','diamond','square','right','dee']
# page: (kind, mach, zero of alpha on the axis, first alpha, last alpha, C_N at first, at last)
CUR={55:[('circle',.599,15,20.5,60.3,.25,1.14),('tri',.896,20,20.5,59.9,.3,1.65),('diamond',1.202,25,20.6,61.3,.35,1.93),('square',1.957,30,20.6,61.6,.35,1.89),('right',3.48,35,20.7,60.8,.45,1.73),('dee',4.959,40,20.7,59.9,.38,1.61)],
 85:[('circle',.599,15,20.7,61.1,.82,1.64),('tri',.900,20,20.7,62,.87,2.0),('diamond',1.201,25,20.7,63,.95,2.27),('square',1.961,30,20.7,62.6,.82,2.3),('right',3.48,35,20.7,61.7,.5,2.15),('dee',4.959,40,20.7,60.4,.54,2.03)],
 95:[('circle',1.196,15,21.2,61.9,1.2,3.17),('tri',1.949,20,21.2,62,1.05,3.16),('diamond',3.48,25,42.9,61.2,2.04,2.96),('square',4.95,30,20.7,60.5,.8,2.83)]}
CASE={55:'B2',85:'W9B2V1',95:'W6B2'}
def trace(im,mask,cal,cur,p):
    kind,m,z,a0,a1,c0,c1=cur; n=int(round((a1-a0)/2.02))+1; al=np.linspace(a0,a1,n); S=[]
    for a in al:
        t=(a-a0)/(a1-a0); mid=c0+(c1-c0)*t; x,y=pos(cal,a+z,mid); r0,r1=int(y)-100,int(y)+100; M=smap(im,mask,(r0,r1,int(x)-15,int(x)+16),kind,11); 
        k=np.dstack(np.unravel_index(np.argsort(-M,axis=None),M.shape))[0]; keep=[]
        for r,c in k[:4000]:
            if all(abs(r-q[0])>5 or abs(c-q[1])>5 for q in keep): keep.append((r,c))
            if len(keep)>=30: break
        S.append([(r+r0,c+int(x)-15,float(M[r,c]),(c-15)) for r,c in keep])
    best={(None,i):(q[2]-.004*abs(q[3]),[i]) for i,q in enumerate(S[0])}
    for k in range(1,n):
        new={}
        for (g,i),(v,path) in best.items():
            for j,q in enumerate(S[k]):
                b=S[k-1][i]; pen=.02*abs(q[3]-b[3])+.004*abs(q[3])+(5 if abs(q[0]-b[0])>60 else 0)
                if g is not None: d=S[k-2][g]; pen+=.012*abs((q[0]-b[0])-(b[0]-d[0]))
                t=v+q[2]-pen
                if (i,j) not in new or new[(i,j)][0]<t: new[(i,j)]=(t,path+[j])
        best=new
    v,path=max(best.values(),key=lambda t:t[0]); return [S[k][i] for k,i in enumerate(path)]
if __name__=='__main__':
    res=[]
    for p in N:
        g=cm.read_pgm(f'n3/q{p}.pgm'); im=g<140; cal=calib(im,p); mask=grid_mask(cal,N[p],im.shape); z=Image.fromarray(g).convert('RGB'); z=Image.blend(z,Image.new('RGB',z.size,'white'),.35); a=np.array(z); a[mask]=(np.array(z)[mask]//2+128); z=Image.fromarray(a); D=ImageDraw.Draw(z)
        for cur,col in zip(CUR[p],((255,0,0),(0,0,255),(0,140,0),(200,0,200),(255,120,0),(0,150,170))):
            for r,c,s,_ in trace(im,mask,cal,cur,p):
                u,cn=inv(cal,c,r); res.append(dict(page=p,case=CASE[p],kind=cur[0],mach=cur[1],alpha=round(u-cur[2],2),CN=round(cn,4),px=[int(c),int(r)],score=round(s,2)))
                D.line([c-7,r,c+7,r],fill=col,width=3); D.line([c,r-7,c,r+7],fill=col,width=3)
            q=[d for d in res if d['page']==p and d['kind']==cur[0]]; print(p,cur[:2],' '.join(f"{d['alpha']}:{d['CN']:.3f}({d['score']})" for d in q))
        P=np.array([d['px'] for d in res if d['page']==p]); z.crop((P[:,0].min()-40,P[:,1].min()-40,P[:,0].max()+40,P[:,1].max()+40)).save(f'n3/v{p}.png'); print(P[:,0].min()-40,P[:,1].min()-40)
    json.dump(res,open('n3.json','w'))
