import json,sys; sys.path.insert(0,'b'); import numpy as np
from read import value
R=json.load(open('b/peaks.json')); rows=[]
for p in range(40,49):
    a,b=[[(*value([(c[0],) for c in R[str(q)]['cal']],k[2],k[3]),k[0],k[1]) for k in R[str(q)]['peaks'] if k[1]>=.9] for q in (p,p+60)]
    m=[]
    for u in a:
        c=[v for v in b if abs(v[0]-u[0])<.2 and abs(v[1]-u[1])<.05]
        if c: v=min(c,key=lambda v:abs(v[0]-u[0])+abs(v[1]-u[1])); m.append((u,v))
    m.sort(key=lambda t:-t[0][2]-t[1][2]); keep=[]
    for u,v in m:
        if all(abs(u[0]-k[0][0])>.4 for k in keep): keep.append((u,v))
        else: print('   dropped',p,R[str(p)]['mach'],[round(float(z),2) for z in (*u,*v)])
    keep.sort(); rows+=[dict(mach=R[str(p)]['mach'],pages=[p,p+60],first=[round(float(z),3) for z in u[:2]],second=[round(float(z),3) for z in v[:2]]) for u,v in keep]
    print(p,R[str(p)]['mach'],len(keep),[(round(float((u[0]+v[0])/2),1),round(float((u[1]+v[1])/2),2),round(float(u[2]),2)) for u,v in keep])
d=np.array([[r['first'][0]-r['second'][0],r['first'][1]-r['second'][1]] for r in rows]); print(len(rows),'mean',d.mean(0),'rms',np.sqrt((d**2).mean(0)),'max',abs(d).max(0))
json.dump(rows,open('b/rows.json','w'),indent=0)
