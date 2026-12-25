import json,numpy as np
A,B=(json.load(open(f'b/r{t}.json')) for t in (128,170)); K=sorted({(r['page'],r['config']) for r in A})
for k in K:
    q=sorted([r for r in A if (r['page'],r['config'])==k and r['alpha']>55],key=lambda r:r['alpha']); lim=.10 if q and q[0]['coef']=='CN' else .025; msg=[]
    for i,r in enumerate(q):
        if 0<i<len(q)-1:
            a,b=q[i-1],q[i+1]; e=r['value']-(a['value']+(b['value']-a['value'])*(r['alpha']-a['alpha'])/(b['alpha']-a['alpha']))
            if abs(e)>lim: msg.append((round(r['alpha'],1),round(r['value'],3),round(e,3),r['score']))
        if i and r['alpha']-q[i-1]['alpha']<.3: msg.append(('double',round(r['alpha'],1)))
    print(k,len(q),'%.1f-%.1f'%(q[0]['alpha'],q[-1]['alpha']),msg) if q else print(k,0)
for c in('CN','CM'):
    d=[];b=[]
    for r in A:
        m=[s for s in B if s['page']==r['page'] and s['config']==r['config'] and abs(s['alpha']-r['alpha'])<.25]
        if m and r['coef']==c: d.append(min(m,key=lambda s:abs(s['alpha']-r['alpha']))['value']-r['value'])
        if r['config']=='B1' and r['coef']==c and r['page']%100<60 or r['config']=='B1' and r['page'] in range(60,65) and c=='CM':
            m=[s for s in A if s['page']==r['page']+60 and s['config']=='B1' and abs(s['alpha']-r['alpha'])<.25]
            if m: b.append((m[0]['value']-r['value'],m[0]['alpha']-r['alpha'],r['page'],r['alpha']))
    x=np.array([q[0] for q in b]); print(c,'two darkness levels: n',len(d),'rms/sqrt2 %.4f max %.4f'%(np.sqrt(np.mean(np.square(d))/2),np.max(np.abs(d))),'| B1 two prints n',len(b),'rms/sqrt2 %.4f max %.4f'%(np.sqrt(np.mean(x**2)/2),abs(x).max()), 'angle rms %.3f'%np.std([q[1] for q in b]))
