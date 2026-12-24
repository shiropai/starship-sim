from t2 import *
from n1 import clean
L=lambda t:[float(v) for v in t.split()]
A6=L('20.8 22.7 24.75 26.8 28.8 30.9 32.9 35 37 39 40.9 42.8 44.8 46.9 48.9 51 53.1 55.2 57.2 59.3 61.2')
A9=L('20.9 22.9 24.9 27 29.1 31.1 33.2 35.2 37.3 39.4 41.4 43.4 45.5 47.6 49.7 51.8 53.9 56 58 60 62')
A12=L('21.05 23.05 25.15 27.25 29.3 31.4 33.5 35.6 37.7 39.8 41.8 43.7 45.8 47.9 49.9 52 54.1 56.2 58.2 60.3 62.2')
A196=L('21.1 23.1 25.3 27.3 29.3 31.4 33.4 35.6 37.6 39.7 41.6 43.7 45.7 47.8 49.7 52 54 56.1 58.2 60.4 62.3')
A27=L('20.9 22.9 24.9 26.9 29 31 33.1 35.1 37.1 39.2 41.1 43.1 45.2 47.3 49.2 51.3 53.4 55.5 57.5 59.6 61.5')
A5=L('20.8 22.7 24.7 26.7 28.7 30.7 32.7 34.7 36.8 38.8 40.7 42.7 44.8 46.8 48.8 50.9 52.9 55 57 59 61')
B9=L('21.1 23.1 25.2 27.2 29.2 31.4 33.5 35.7 37.7 39.8 41.9 43.9 46 48.1 50.1 52.2 54.3 56.2 58.2 60.1 61.9')
B12=L('21.4 23.4 25.5 27.6 29.6 31.8 34 36 38.1 40.2 42.2 44.1 46.2 48.3 50.4 52.4 54.5 56.5 58.6 60.6 62.5')
B196=L('42.0 44 46.1 48.2 50.3 52.3 54.4 56.5 58.5 60.6 62.6')
B27=L('41.4 43.4 45.4 47.5 49.5 51.6 53.6 55.7 57.7 59.8 61.8'); B5=L('40.9 42.9 44.9 46.9 48.9 51 53 55 57.1 59.2 61.1')
def alphas(case,m,x,e):
    t={.6:A6,.9:A9,1.1:A12,1.2:A12,2.0:A196,2.7:A27,5.0:A5} if case.startswith('N1') else {.9:B9,1.2:B12,2.0:B196,2.7:B27,5.0:B5}
    return [a for a in t[round(m,1)] if x-.8<=a<=e+.8]
def dp(im,cal,kind,size,al,y0,yr,taken=()):
    """best path: one marker at every angle"""
    dx={'right':5}.get(kind,0); H=np.arange(0,im.shape[0]); S=[];C=[]
    lo=int(min(inverse(cal,al[0],yr[1])[1],inverse(cal,al[-1],yr[1])[1])); hi=int(max(inverse(cal,al[0],yr[0])[1],inverse(cal,al[-1],yr[0])[1]))
    lo=max(lo,60); hi=min(hi,im.shape[0]-60)
    rows=np.arange(lo,hi)
    for a in al:
        s=np.full(len(rows),-9.); cc=np.zeros(len(rows),int)
        c0=inverse(cal,a,(yr[0]+yr[1])/2)[0]; tilt=(inverse(cal,a,yr[1])[0]-inverse(cal,a,yr[0])[0])
        w=12; pad=int(abs(tilt)/2)+w; M=smap(im,(lo,hi,int(c0)-pad,int(c0)+pad+1),kind,size)
        for i in range(len(rows)):
            y=cm.to_data(cal['coef'],c0,rows[i])[1]; c=int(round(inverse(cal,a,y)[0]+dx))-(int(c0)-pad)
            l=max(c-w,0); q=M[i,l:c+w+1]; k=int(np.argmax(q-.006*np.abs(np.arange(len(q))+l-c))); s[i]=q[k]-.004*abs(k+l-c); cc[i]=k+l+int(c0)-pad
        for tc,tr in taken:
            if abs(tc-c0)<40: s=np.where(np.hypot(rows-tr,cc-tc)<7,s-.3,s)
        S.append(s);C.append(cc)
    # keep the 25 best local peaks per angle, second-difference penalty
    cand=[]
    for s in S:
        o=np.argsort(-s); keep=[]
        for i in o:
            if all(abs(i-j)>5 for j in keep): keep.append(int(i))
            if len(keep)>=25: break
        cand.append(keep)
    r0=inverse(cal,al[0],y0)[1]
    best_={(None,i):(S[0][i]-.01*abs(rows[i]-r0),[i]) for i in cand[0]}
    for k in range(1,len(al)):
        new={}
        for (p,i),(v,path) in best_.items():
            for j in cand[k]:
                d=abs(rows[j]-rows[i]); 
                pen=0 if p is None and d<130 else (9 if d>170 else 0)
                if p is not None: pen+=.006*abs((rows[j]-rows[i])-(rows[i]-rows[p]))
                t=v+S[k][j]-pen
                if (i,j) not in new or new[(i,j)][0]<t: new[(i,j)]=(t,path+[j])
        best_=new
    v,path=max(best_.values(),key=lambda t:t[0])
    return [(C[k][i],int(rows[i]),float(S[k][i])) for k,i in enumerate(path)]
def run(p):
    coef,m,txt=SER[p]; g,im,cal,_,_=setup2(p); n,sp,y0,dy=spec(p); yr=(y0+n*dy,y0)
    e=clean(im,cal,range(0,66,5),[y0+i*dy for i in range(n+1)]); res=[]
    taken=[]
    for q in sorted(txt.split('|'),key=lambda q:q[0]=='c'):
        k=q[0]; x,y,en,case=q[1:].split(','); mach=m
        if '@' in case: case,mach=case.split('@'); mach=float(mach)
        kind,size=KIND[k]; al=alphas(case,mach,float(x),float(en))
        for a,(c,r,s) in zip(al,dp(e,cal,kind,size,al,float(y),yr,taken)):
            if kind=='right': v=cm.to_data(cal['coef'],c,r); d=dict(x=float(v[0]),y=float(v[1]),px=[int(c),int(r)],score=s)
            else: d=read_marker(im,cal,kind,int(c),int(r),size,win=4)
            taken2=(int(c),int(r)); taken.append(taken2) if k!='c' else None
            res.append(dict(page=p,coef=coef,mach=mach,case=case,sym=k,want=a,clean=round(s,2),**d))
    return g,cal,res
if __name__=='__main__':
    ps=[int(a) for a in sys.argv[1:]] or list(SER); allr=[]
    for p in ps:
        g,cal,res=run(p); allr+=res; print(p,cal['residual'].round(4))
        for c in dict.fromkeys((d['case'],d['mach'],d['sym']) for d in res):
            q=[d for d in res if (d['case'],d['mach'],d['sym'])==c]; print('  ',c,len(q),'min',min(d['clean'] for d in q),' '.join(f"{d['x']:.1f}:{d['y']:.3f}{'' if d['clean']>.35 else '(%.2f)'%d['clean']}" for d in q))
        z=Image.fromarray(g).convert('RGB'); z=Image.blend(z,Image.new('RGB',z.size,'white'),.5); D=ImageDraw.Draw(z)
        for d in res:
            c,r=d['px']; col={'c':(255,0,0),'t':(0,0,255),'d':(0,140,0),'s':(200,0,200),'r':(255,120,0)}[d['sym']]; D.line([c-9,r,c+9,r],fill=col,width=3); D.line([c,r-9,c,r+9],fill=col,width=3)
        P=np.array([d['px'] for d in res]); z.crop((int(P[:,0].min())-60,int(P[:,1].min())-50,int(P[:,0].max())+60,int(P[:,1].max())+50)).save(f'n2/v{p}.png')
    if len(ps)>5: json.dump(allr,open('n2.json','w'))
