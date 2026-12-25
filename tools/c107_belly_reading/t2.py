from n2 import *
import c107_digitize_common as dc
from c107_digitize_common import read_marker
def right_tri(size):
    w,h=size; r=int(max(w,h))+3; y,x=np.mgrid[-r:r+1,-r:r+1]   # right angle bottom left; origin = middle of the box
    a=x+w/2; b=h/2-y; c=(w/2-x)*h/np.hypot(w,h)-0*y; s=((y+h/2)*w-(x+w/2)*h)/np.hypot(w,h)
    d=np.minimum(np.minimum(a,b),s); e=(d>=0)&(d<3); i=(d>=5)&(d<7)
    return (x[e],y[e]),(x[i],y[i])
KIND={'c':('circle',13),'s':('square',13),'d':('diamond',17),'t':('triangle',(15,27)),'r':('right',(27,27))}
def smap(im,box,kind,size):
    r0,r1,c0,c1=box
    if kind=='triangle': return tri_map(im,box,size)
    if kind=='right':
        e,i=right_tri(size); f=lambda o:sum(im[r0+dy:r1+dy,c0+dx:c1+dx].astype(np.float32) for dx,dy in zip(*o))/len(o[0]); return f(e)-.5*f(i)
    return cm.score_map(im,box,kind,size)
def best(im,kind,size,c,r,w,h):
    box=(int(r)-h,int(r)+h+1,int(c)-w,int(c)+w+1); M=smap(im,box,kind,size)
    yy,xx=np.mgrid[-h:h+1,-w:w+1]; Q=M-.004*np.abs(yy)-.003*np.abs(xx)
    k=np.unravel_index(int(np.argmax(Q)),Q.shape); return box[2]+k[1],box[0]+k[0],float(M[k])
def trace(im,cal,kind,size,x,y,end,step=2.07):
    c,r=inverse(cal,x,y); out=[]; c,r,s=best(im,kind,size,c,r,30,40); out.append((c,r,s)); px=cal['scale'][0]
    while True:
        dc_=step*px if len(out)<2 else np.median([out[i+1][0]-out[i][0] for i in range(max(0,len(out)-4),len(out)-1)])
        dc_=float(np.clip(dc_,1.85*px,2.3*px))
        dr=0 if len(out)<2 else out[-1][1]-out[-2][1]
        if cm.to_data(cal["coef"],out[-1][0]+dc_,out[-1][1])[0]>end+1.1 or not 150<out[-1][1]<im.shape[0]-150: break
        w=(14 if len(out)>1 else 24); h=(26 if len(out)>1 else 60)
        c,r,s=best(im,kind,size,out[-1][0]+dc_,out[-1][1]+dr,w,h); out.append((c,r,s))
    return out
def run(p):
    coef,m,txt=SER[p]; g,im,cal,_,_=setup2(p); res=[]
    for q in txt.split('|'):
        k=q[0]; x,y,e,case=q[1:].split(','); mach=m
        if '@' in case: case,mach=case.split('@'); mach=float(mach)
        kind,size=KIND[k]
        for c,r,s in trace(im,cal,kind,size,float(x),float(y),float(e)):
            if kind=='right': v=cm.to_data(cal['coef'],c,r); d=dict(x=float(v[0]),y=float(v[1]),px=[c,r],score=s)
            else: d=read_marker(im,cal,kind,c,r,size,win=4)
            res.append(dict(page=p,coef=coef,mach=mach,case=case,sym=k,**d))
    return g,cal,res
if __name__=='__main__':
    ps=[int(a) for a in sys.argv[1:]] or list(SER); allr=[]
    for p in ps:
        g,cal,res=run(p); allr+=res; print(p,cal['residual'].round(4))
        for c in dict.fromkeys((d['case'],d['mach'],d['sym']) for d in res):
            q=[d for d in res if (d['case'],d['mach'],d['sym'])==c]; print('  ',c,len(q),' '.join(f"{d['x']:.1f}:{d['y']:.3f}{'' if d['score']>.6 else '(%.2f)'%d['score']}" for d in q))
        z=Image.fromarray(g).convert('RGB'); z=Image.blend(z,Image.new('RGB',z.size,'white'),.5); D=ImageDraw.Draw(z)
        for d in res:
            c,r=d['px']; col={'c':(255,0,0),'t':(0,0,255),'d':(0,140,0),'s':(200,0,200),'r':(255,120,0)}[d['sym']]; D.line([c-9,r,c+9,r],fill=col,width=3); D.line([c,r-9,c,r+9],fill=col,width=3)
        P=np.array([d['px'] for d in res]); z.crop((int(P[:,0].min())-60,int(P[:,1].min())-50,int(P[:,0].max())+60,int(P[:,1].max())+50)).save(f'n2/v{p}.png')
    if len(ps)>5: json.dump(allr,open('n2.json','w'))
