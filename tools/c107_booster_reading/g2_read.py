"""Set G2 (ICAS 2004-092, fig. 8, PDF p. 6): centres of the open squares from the vector drawing. Usage: g2_read.py page6.svg out.json, with
page6.svg from `pdftocairo -svg -f 6 -l 6`. Paths that reach x > 297 pt are dropped before anything is looked at: the right column holds the
hinge-moment figure, which rulings 60 and 77 keep unread."""
import re, sys
s=open(sys.argv[1]).read(); LIMIT=297.0
items=[]
for m in re.finditer(r'<path\b([^>]*)/>',s):
    a=dict(re.findall(r'([\w-]+)="([^"]*)"',m.group(1)))
    if 'd' not in a: continue
    t=[1,0,0,1,0,0]
    if 'transform' in a:
        g=re.search(r'matrix\(([^)]*)\)',a['transform'])
        if g: t=list(map(float,re.split('[ ,]+',g.group(1).strip())))
    n=list(map(float,re.findall(r'-?\d+\.?\d*(?:e-?\d+)?',a['d']))); pts=[(t[0]*x+t[2]*y+t[4],t[1]*x+t[3]*y+t[5]) for x,y in zip(n[::2],n[1::2])]
    if not pts or max(p[0] for p in pts)>LIMIT: continue
    items.append((a,a['d'],pts))
import json
kind=lambda d:re.sub('[^A-Za-z]','',d)
box=lambda p:(min(q[0] for q in p),min(q[1] for q in p),max(q[0] for q in p),max(q[1] for q in p))
frames=sorted({tuple(round(v,3) for v in box(p)) for a,d,p in items if 178<box(p)[2]-box(p)[0]<179 and 136.5<box(p)[3]-box(p)[1]<137.5},key=lambda b:b[1])
fr=[]
for f in frames:
    if not fr or abs(f[1]-fr[-1][1])>5: fr.append(f)
out={}
for a,d,p in items:
    if kind(d)!='MLLLZM' or 'stroke' not in a or a.get('fill','')[:9]!='rgb(100%,': continue
    b=box(p); w=b[2]-b[0]
    if not 4<w<4.5: continue
    # centre from the four corners: the last M repeats a corner, the box centre is the centre
    x=(b[0]+b[2])/2; y=(b[1]+b[3])/2
    k=[i for i,f in enumerate(fr) if f[1]-3<=y<=f[3]+3]
    if not k: print('outside',x,y); continue
    f=fr[k[0]]
    out.setdefault([.5,.8,1.2,2.0][k[0]],[]).append((-5+35*(x-f[0])/(f[2]-f[0]),2-3.5*(y-f[1])/(f[3]-f[1])))
res={}
for m,q in out.items():
    runs=[[q[0]]]
    for u in q[1:]:
        (runs.append([u]) if u[0]<runs[-1][-1][0]-3 else runs[-1].append(u))
    print(m,[len(r) for r in runs])
    for r in runs: print('   ',' '.join(f'{x:.2f}:{y:.3f}' for x,y in r))
    res[m]=runs
json.dump(res,open(sys.argv[2],'w'))
