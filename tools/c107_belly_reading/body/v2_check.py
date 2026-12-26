Q={}
for l in open('v2/q.txt'):
    if l[0]=='#': continue
    t=[float(x) for x in l.split()]; Q[t[0]]=list(zip(t[1::2],t[2::2]))
    r=[q/n for n,q in Q[t[0]]]; print(t[0],'q/RN',round(min(r),2),round(max(r),2))
for l in open('v2/rows.txt'):
    if l[0]=='#': continue
    p,m,a,c,cm,x,re=[float(v) for v in l.split()]
    n=min(Q,key=lambda k:abs(k-m)); k=min(Q[n],key=lambda z:abs(z[0]-re))
    calc=(986.705-cm*142/c)/1741.6
    f=[]
    if abs(calc-x)>.0008: f.append(f'xcp {calc:.4f} printed {x}')
    if abs(k[0]-re)>.06: f.append(f'RN nearest in table I {k[0]}')
    if f: print(int(p),m,a,re,'; '.join(f))
