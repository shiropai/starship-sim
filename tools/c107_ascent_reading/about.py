import json
R=json.load(open('ab_raw.json')); L={33:'a',34:'b',35:'c',36:'d'}; out=[]
for r in R:
    e=max(r['e'],abs(r['v']-r['eye'])); v=r['v']
    if r['item']=='CP': v,e=(10-v)/10,e/10
    out.append(dict(set='AB',shape='AB O/C',mach=r['mach'],item=r['item'],alpha=r['alpha'],value=round(v,4),reading=round(e,4),alpha_reading=0.0,figure='4'+L[r['p']]+(' force' if r['kind']=='circle' else ' pressure'),reynolds=float(f"{r['re']:.3g}")))
json.dump(out,open('ab_points.json','w')); print(len(out))
A=json.load(open('../c107n/ac_rows.json')); print(A[0])
