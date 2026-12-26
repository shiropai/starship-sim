import sys,os
sys.path.insert(0,str(__import__('pathlib').Path(__file__).resolve().parent.parent))
import numpy as np, c132_digitize_common as cm
from c107_digitize_common import follow
def peaks(im, vertical, at, half=10):
    p=(im[at-half:at+half,:].mean(0) if vertical else im[:,at-half:at+half].mean(1))
    on=np.nonzero(p>0.55)[0]; out=[]
    for k in on:
        if out and k-out[-1][-1]<=3: out[-1].append(k)
        else: out.append([k])
    return [ (g[0]+g[-1])/2 for g in out if g[-1]-g[0]<14]
def regular(ps, spacing, count):
    """count+1 lines evenly spaced: best chain"""
    best=None
    for s in ps:
        for sp in np.arange(spacing*0.96,spacing*1.04,spacing*0.004):
            got=[]; 
            for i in range(count+1):
                near=[q for q in ps if abs(q-(s+i*sp))<spacing*0.08]
                got.append(min(near,key=lambda q:abs(q-(s+i*sp))) if near else None)
            n=sum(g is not None for g in got)
            err=sum(abs(g-(s+i*sp)) for i,g in enumerate(got) if g is not None)
            if best is None or (n,-err)>(best[0],-best[1]): best=(n,err,got)
    return best
