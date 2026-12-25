"""corrections by eye (3x crops), then a second reading with another mask and symbol size"""
from n3b import *
R=json.load(open('n3.json'))
def f(p,kind,x0,y0,l): 
    return [(p,kind,x0+x/3,y0+y/3) for x,y in l]
EYE=f(85,'right',1700,1150,[(98,785),(208,710),(307,647),(421,565),(533,490),(641,419),(753,346),(861,278),(975,210),(1077,158),(1188,111),(1298,67)])\
+f(55,'right',1330,1380,[(707,613),(810,553),(926,499),(1037,441),(1149,375),(1255,317)])+f(55,'tri',1330,1380,[(572,317),(915,83)])\
+f(55,'diamond',1330,1380,[(403,392),(517,300),(640,210),(752,118),(860,35)])+f(85,'circle',1200,1350,[(1052,92)])+f(85,'diamond',1200,1350,[(428,187),(541,102)])+f(85,'tri',1200,1350,[(602,155),(714,85)])
DROP={(55,'tri'):(0,38.5),(55,'diamond'):(0,33),(85,'tri'):(0,32.5)}   # symbols on top of one another
out=[]; cals={}
for p in N:
    g=cm.read_pgm(f'n3/q{p}.pgm'); im=g<140; cals[p]=(g,im,calib(im,p))
def val(p,k,x,y): u,c=inv(cals[p][2],x,y); z=next(q[2] for q in CUR[p] if q[0]==k); return round(u-z,2),round(c,4)
for d in R:
    k=(d['page'],d['kind']); near=[e for e in EYE if e[:2]==k and np.hypot(e[2]-d['px'][0],e[3]-d['px'][1])<14]
    if near: d=dict(d,px=[round(near[0][2],1),round(near[0][3],1)],eye=True); d['alpha'],d['CN']=val(*k,*d['px'])
    lo,hi=DROP.get(k,(0,0))
    if not lo<d['alpha']<hi: out.append(d)
print('eye',sum(1 for d in out if d.get('eye')),'of',len(EYE),'points',len(out),'dropped',len(R)-len(out))
# second reading: wider mask, template 1 px larger, 7 px window around the first
def m3(cal,n,shape):
    m=grid_mask(cal,n,shape); q=m.copy(); q[:,1:]|=m[:,:-1]; q[:,:-1]|=m[:,1:]; return q
for p in N:
    g,im,cal=cals[p]; mask=m3(cal,N[p],im.shape)
    for d in (q for q in out if q['page']==p):
        x,y=map(round,d['px']); M=smap(im,mask,(y-7,y+8,x-7,x+8),d['kind'],SIZE[d['kind']]+1); yy,xx=np.mgrid[-7:8,-7:8]; M=M-.004*np.hypot(xx,yy); r,c=np.unravel_index(int(np.argmax(M)),M.shape); a,v=val(p,d['kind'],x-7+c,y-7+r); d['second']=[a,v]
for (p,k) in dict.fromkeys((d['page'],d['kind']) for d in out):
    q=[d for d in out if (d['page'],d['kind'])==(p,k)]; a=np.array([d['alpha'] for d in q]); v=np.array([d['CN'] for d in q]); s=np.gradient(v,a); e=np.array([d['second'][1]-d['CN']-sl*(d['second'][0]-d['alpha']) for d,sl in zip(q,s)])
    bend=np.abs(v[1:-1]-(v[:-2]+(v[2:]-v[:-2])*(a[1:-1]-a[:-2])/(a[2:]-a[:-2]))); print(p,k,len(q),'two-reading rms',round(float(np.sqrt(np.mean(e**2))),4),'max kink',round(float(bend.max()),3),'at',a[1:-1][bend.argmax()])
    for d,x in zip(q,e): d['diff']=round(float(x),4)
E_=np.array([d['diff'] for d in out]); print('all rms/sqrt2',np.sqrt(np.mean(E_**2)/2))
for p in N: draw(out,p,f'n3/v{p}.png',cals[p][0],grid_mask(cals[p][2],N[p],cals[p][1].shape))
json.dump(out,open('n3c.json','w'))
