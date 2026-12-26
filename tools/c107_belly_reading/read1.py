from plain import *
from seeds1 import *
from c107_digitize_common import read_marker
import json
KIND={'c':('circle',15),'s':('square',14),'t':('triangle',(16,28))}
CASE={'c':'B8W4V3','s':'tail 0','t':'tail -20'}
out=[]
for p in list(CN)+list(CM):
    k,g,im,cal=setup(p); base=p if k=='N' else PAIR[p]; marks={}
    for s in 'cst':
        if (base,s) not in X: continue
        xs=[float(v) for v in X[base,s].split()]
        ys=[float(v)+OFF.get(p,0) for v in CNY[p,s].split()] if k=='N' else [None if v=='-' else 2.4-.004*float(v) for v in CMR[p,s].split()]
        assert len(xs)==len(ys),(p,s,len(xs),len(ys))
        for x,y in zip(xs,ys):
            if y is None: continue
            a=56+x/1899*32; c,r=inverse(cal,a,y); kind,size=KIND[s]
            if kind=='triangle':   # seeds were put on the middle of the height
                pass
            m=read_marker(im,cal,kind,round(c),round(r),size,win=9)
            out.append(dict(page=p,mach=(CN if k=='N' else CM)[p],coef='CN' if k=='N' else 'CLM',case=CASE[s],seed=[round(a,2),round(y,3)],**{q:m[q] for q in ('x','y','dx','dy','px','score')}))
    print(p,cal['residual'].round(4))
json.dump(out,open('n1.json','w'))
for p in list(CN)+list(CM):
    for c in CASE.values(): 
        q=[d for d in out if d['page']==p and d['case']==c]
        if q: print(p,c,' '.join(f"{d['x']:.1f}:{d['y']:.3f}({d['score']:.2f})" for d in q))
