import json,pickle,numpy as np
R=json.load(open('m_raw.json')); cal=pickle.load(open('mcal.pkl','rb')); out=[];seen=set(); acc=[]
for r in R:
    if r['kind']!='circle': continue
    if r['score']-r['rscore']<0.10: print('not told apart, left out:',r['p'],r['shape'],r['mach'],r['item'],round(r['alpha'],1)); continue
    k=(r['p'],r['item'],tuple(r['px']));
    if k in seen: continue
    seen.add(k); c=cal[r['p']]
    # largest grid residual + the larger of 2 px and the shift between equally good places
    sh=max(2.0,r['spread'])
    out.append(dict(set='M',shape='M '+r['shape'],mach=r['mach'],item=r['item'],alpha=round(r['alpha'],2),value=round(r['value'],3),reading=round(float(c['residual'][1]+sh/c['scale'][1]),3),alpha_reading=round(float(c['residual'][0]+2/c['scale'][0]),3),figure=f"{r['fig']}{'abcd'[(r['p']-15)%4]}"))
print(len(out),'typical reading error',out[0]['reading'],out[0]['alpha_reading']); json.dump(out,open('m_points.json','w'))
