"""Ruling 105 section 3: flip speed and moment ranges of C136 part 1 with the lateral logic against those without any reversal, from the stored result file.

    python3 tools/c136_compare_reversals.py RESULT.json

Passes when every flip speed differs by less than 0.1 % and both ends of every moment range by less than 1 % of its width.
"""
import sys
import json,collections as C
d=json.load(open(sys.argv[1])); P=d['sets']['plain']; N=d['sets']['never reverses']
speed=[]; mom=C.defaultdict(list)
for i,(a,b) in enumerate(zip(P,N)):
    assert a['case']==b['case']
    w=a['result']['within_reach']
    speed.append((abs(a['result']['flip']['speed_m_s']/b['result']['flip']['speed_m_s']-1),i,w))
    A={x['band']:x['body_moment_N_m'] for x in a['along']['bands']}; B={x['band']:x['body_moment_N_m'] for x in b['along']['bands']}
    assert A.keys()==B.keys()
    for k in A:
        width=A[k][1]-A[k][0]; mom[k].append((max(abs(A[k][j]-B[k][j]) for j in (0,1))/width,i,w))
print('speed: largest',max(speed),'not passing',sum(s[0]>=1e-3 for s in speed),'of',len(speed))
for k,v in mom.items(): print(k,'largest',max(v),'not passing',sum(x[0]>=1e-2 for x in v),'of',len(v), 'median',sorted(v)[len(v)//2][0])
bad={x[1] for v in mom.values() for x in v if x[0]>=1e-2}; print('cases with any band failing',len(bad), C.Counter(P[i]['case']['alpha_belly_deg'] for i in bad),C.Counter(P[i]['case']['belly_below_mach'] for i in bad))
