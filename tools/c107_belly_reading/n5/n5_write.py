import json
R=[r for r in json.load(open('b/r128.json')) if r['alpha']>55 and not((r['page'],r['config']) in((44,'B1'),(103,'B1')) and (abs(r['value']-10.089)<.01 or abs(r['value']-9.53)<.01))]
HALF=7.0   # px: half the radius of a symbol
E={'CN':HALF*.5/111.7,'CM':HALF*.1/99.4}; A=HALF*5/236.5
rows=[dict(report='N5',page=r['page'],coef=r['coef'],config=r['config'],mach=r['mach'],alpha=round(r['alpha'],3),value=round(r['value'],5),alpha_error=round(A,3),error=round(E[r['coef']],5)) for r in sorted(R,key=lambda r:(r['page'],r['config'],r['alpha']))]
open('rs_c107d/data/reference/c107/belly/readings_n5.json','w').write('[\n'+',\n'.join(json.dumps(q) for q in rows)+'\n]\n'); print(len(rows))
