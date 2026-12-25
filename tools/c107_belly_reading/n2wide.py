from t3 import *; import collections
r=json.load(open('n2b.json')); C={}
def cal_of(p):
    if p not in C: C[p]=setup2(p)[1:3]
    return C[p]
out=[]; moved=[]
for d in r:
    if d.get('eye') or d['sym']=='r': out.append(d); continue
    im,cal=cal_of(d['page']); kind,size=KIND[d['sym']]; c,rr=map(int,d['px']); size=14 if d['page'] in (164,165) and kind=='circle' else size
    near=[e for e in r if e['page']==d['page'] and e is not d and np.hypot(e['px'][0]-c,e['px'][1]-rr)<36]
    if near: out.append(d); continue
    n=read_marker(im,cal,kind,c,rr,size,win=11); m=np.hypot(n['px'][0]-c,n['px'][1]-rr) if 'px' in n else 0
    if n['score']>d['score']+.02 or size==14: moved.append((d['page'],d['sym'],d['mach'],d['want'],round(float(m),1),round(d['score'],2),round(n['score'],2))); d={**d,**n}
    out.append(d)
json.dump(out,open('n2c.json','w')); print(len(moved)); [print(*m) for m in moved if m[4]>4]

for p in sorted({d['page'] for d in out}):
    g,im,cal,_,_=setup2(p); q=[d for d in out if d['page']==p]; z=Image.fromarray(g).convert('RGB'); z=Image.blend(z,Image.new('RGB',z.size,'white'),.5); D=ImageDraw.Draw(z)
    for d in q:
        c,r=d['px']; col={'c':(255,0,0),'t':(0,0,255),'d':(0,140,0),'s':(200,0,200),'r':(255,120,0)}[d['sym']]; D.line([c-9,r,c+9,r],fill=col,width=3); D.line([c,r-9,c,r+9],fill=col,width=3)
    A=np.array([d['px'] for d in q]); z.crop((int(A[:,0].min())-60,int(A[:,1].min())-50,int(A[:,0].max())+60,int(A[:,1].max())+50)).save(f'n2/w{p}.png')
by={}
for d in out: by.setdefault((d['coef'],d['case'],round(d['mach'],1),d['want']),{})[d['page']]=d
diff={}
for k,v in by.items():
    v=list(v.values())
    for i in range(1,len(v)): diff.setdefault((k[0],v[0]['page'],v[i]['page'],k[1],k[2]),[]).append((v[i]['y']-v[0]['y'],k[3]))
for k,v in diff.items():
    a=np.array(v); print(*k,len(a),'mean %.4f rms %.4f max %.4f'%(a[:,0].mean(),np.sqrt((a[:,0]**2).mean()),abs(a[:,0]).max()))
