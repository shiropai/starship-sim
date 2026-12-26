import re
rows=[];h=None
for l in open('v/rows.txt'):
    l=l.strip()
    if not l or l[0]=='#': continue
    if l[0]=='@': h=l.split()[1:]; continue
    inf=l[0]=='~'; f=[None if t=='-' else float(t) for t in l.lstrip('~').split()]
    a,cn,cm,ca,x=f
    c=None if cn is None or cm is None else 5.721/9.806-cm*.8/(cn*9.806)
    if c and x and abs(c-x)>1.01e-4: print(h,a,cn,cm,x,round(c,5))
    rows.append((h,inf,a,cn,cm,ca,x,c))
print(len(rows),sum(1 for r in rows if r[3] is None),sum(1 for r in rows if r[7] and r[6]))
