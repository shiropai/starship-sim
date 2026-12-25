import os
import json,sys
sys.path.insert(0,os.environ['C107_WORK'] + '/repo/tools')
import c107_ascent_shapes as sh
R=json.load(open('k_raw.json')); keep=[];rep=[]
from collections import defaultdict
D=defaultdict(dict)
for r in R:
    k=(r['mach'],r['shape'],r['item']); D[k].setdefault(r['fig'],[]).append(r)
for (m,s,i),figs in D.items():
    fs=sorted(figs,key=lambda f:int(f[:-1])); a=figs[fs[0]]
    for n,r in enumerate(a):
        others=[r['y2']]+[figs[f][n]['y'] for f in fs[1:]]
        gap=max(abs(o-r['y']) for o in others)
        if len(fs)>1: rep.append((i,figs[fs[1]][n]['x']-r['x'],figs[fs[1]][n]['y']-r['y']))
        if r['score']<0.3 and i=='CN': print('left out, hidden:',m,s,i,round(r['x'],1)); continue
        # the diagram gives the distance ahead of the base; the angle of a hidden C_N marker is that of its centre of pressure marker
        L=sh.SHAPES['K '+s]['length']; v=r['y'] if i=='CN' else (L-r['y'])/L; e=max(r['dy'],gap); e=e if i=='CN' else e/L
        keep.append(dict(set='K',shape='K '+s,mach=m,item=i,alpha=round(r['x'],2),value=round(v,4),reading=round(e,4),alpha_reading=round(r['dx'],3),figure=r['fig']))
import numpy as np
for i in('CN','CP'):
    q=np.array([x[1:] for x in rep if x[0]==i]); print(i,'same points in two figures: n',len(q),'rms alpha',np.sqrt((q[:,0]**2).mean()).round(3),'rms value',np.sqrt((q[:,1]**2).mean()).round(3),'largest',abs(q[:,1]).max().round(3))
print(len(keep)); json.dump(keep,open('k_points.json','w'))
