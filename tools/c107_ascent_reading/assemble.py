"""Puts the readings of the ten sets into the input of c107_ascent.py. Set X has no angle below 30 deg; set N is read last."""
import os
import json, sys, collections
sys.path[:0]=[os.environ['C107_WORK'] + '/dig',os.environ['C107_WORK'] + '/repo/tools']
import v_table, w_table, c107_ascent_shapes as sh
D=os.environ['C107_WORK'] + '/'
out=[]
for k in ('k','l','m','ab'): out+=json.load(open(D+f'dig/{k}_points.json'))
def table(T,nom,s,shape):
    for (m,src),rows in T.items():
        for r in rows.split('|'):
            a,c,k,x=map(float,r.split())
            for item,v in (('CN',c),('Cm',k)): out.append(dict(set=s,shape=shape,mach=nom(m),item=item,alpha=a,value=v,reading=5e-5,alpha_reading=.005,figure='table, PDF p. '+src.split()[0]))
table(v_table.T,v_table.NOM.get,'V','V clean'); table(w_table.T,lambda m:2.74,'W','W clean')
for r in json.load(open(D+'dig/o_raw.json')): out.append(dict(set='O',shape='O '+r['wing'],mach=r['mach'],item='CN',**{k:round(r[k],3) for k in ('alpha','value','reading','alpha_reading')},figure=r['figure']))
for r in json.load(open(D+'c107n/ac_rows.json')):
    out.append(dict(set='AC',shape='AC body 1',mach=2.01,item='CN',alpha=r['alpha'],value=r['CN'],reading=r['err_CL'],alpha_reading=r['err_alpha'],figure='3, 4'))
    out.append(dict(set='AC',shape='AC body 1',mach=2.01,item='Cm',alpha=r['alpha'],value=r['Cm'],reading=r['err_Cm'],alpha_reading=r['err_alpha'],figure='3, 4'))
n=0
for r in json.load(open(D+'repo/data/reference/c107/ascent/aa.json'))['rows']:
    if r['mach'] not in sh.DERIVATIVE_ERROR: n+=1; continue
    shape=f"AA {r['nose']}+{r['afterbody']}"; L=sh.SHAPES[shape]['length']
    for item,v,e in (('CN slope',r['slope'],.005),('CP slope',r['centre_d']/L,.005/L)):
        if v is not None: out.append(dict(set='AA',shape=shape,mach=r['mach'],item=item,alpha=0.0,value=v,reading=e,alpha_reading=0.0,figure='tables I, II'))
print('AA outside',n); bad=[q for q in out if q['shape'] not in sh.SHAPES and q['shape'] not in sh.WINGS or q['mach'] not in sh.REYNOLDS[q['set']]]
print('unknown',{(q['shape'],q['mach']) for q in bad}); print(collections.Counter((q['set'],q['item']) for q in out),len(out))
with open(D+'repo/data/reference/c107/ascent/points.json','w') as f: f.write('[\n'+',\n'.join(json.dumps(q) for q in out)+'\n]\n')
