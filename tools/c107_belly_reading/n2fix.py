"""Applies the by-eye corrections to n2.json -> n2b.json and lists points off a smooth curve."""
from t3 import *
d0=json.load(open('n2.json')); out=[]
# page 102, 103: triangles (F2, 45 deg) from the outer apex ('a') or the outer base ('b') of the symbol, full-page pixels
Z=lambda ox,oy,l:[(ox+x/2,oy+y/2) for x,y in l]
T102=[(c,r-10.5) for c,r in Z(886,1620,[(79,1104),(204,1003),(335,885),(468,762),(600,650),(730,493),(865,387),(993,278),(1125,155),(1258,33)])]+[None]+[(c,r+18) for c,r in Z(1580,1109,[(119,770),(248,648),(382,547)])]+[None]+[(c,r+18) for c,r in Z(1580,1109,[(644,332),(774,240),(904,160),(1037,110),(1163,62),(1287,25)])]
T103=[(c,r+18) for c,r in Z(924,920,[(65,700),(195,628),(323,565),(457,500),(587,430),(717,410),(851,333),(981,270),(1111,218),(1246,180),(1368,142)])]+[(c,r+18) for c,r in Z(1616,858,[(109,235),(240,195),(372,178),(504,175),(637,183),(767,155),(897,143),(1027,145),(1157,133),(1279,150)])]
C232={43.9:(1672,1180),50.1:(1868,965),52.2:(1934,904),54.3:(1998,870),56.2:(2063,856),58.2:(2122,931),60.1:(2184,981),61.9:(2243,998)}
E130={('c',.6,26.8):(1122,1385),('t',.899,60.):(2163,705+4),('t',.899,37.3):(1450,1070),('d',1.101,41.8):(1588,945),('s',1.2,54.1):(1978,913)}
# seen on the overlay sheets v169, v233: place on the sheet
SHEET={(169,'d',41.4):(705,353),(169,'t',49.7):(968,447),(169,'t',60.):(1295,327),(233,'t',23.4):(133,633),(233,'c',61.9):(1362,384),(62,'c',35.2):(508,486),(62,'c',60.):(1289,61),(62,'d',49.7):(966,525),(164,'c',37.):(610,27)}
def off(p):
    q=np.array([d['px'] for d in d0 if d['page']==p]); return int(q[:,0].min())-60,int(q[:,1].min())-50
cals={}
def cal_of(p):
    if p not in cals: cals[p]=setup2(p)[1:3]
    return cals[p]
def eye(d,px):
    im,cal=cal_of(d['page']); x,y=cm.to_data(cal['coef'],*px); sx,sy=cal['scale'][:2]
    return {**d,'x':float(x),'y':float(y),'px':[float(px[0]),float(px[1])],'dx':float(np.hypot(cal['residual'][0],1.5/abs(sx))),'dy':float(np.hypot(cal['residual'][1],1.5/abs(sy))),'eye':True}
drop=[]
for d in d0:
    p,s,w,m=d['page'],d['sym'],d['want'],round(d['mach'],3)
    if p in (102,103) and s=='c': continue          # body alone: read on pages 60, 88 (C_N), 63, 89 (C_m)
    if p in (102,103) and s=='t':
        q=(T102 if p==102 else T103)[A12.index(w)]
        if q is None: drop.append((p,s,w)); continue
        d=eye(d,q)
    elif p==232 and s=='c' and w in C232: d=eye(d,C232[w])
    elif p==232 and s=='d' and w==50.3: d=eye(d,(1877,916))
    elif p==130 and (s,m,w) in E130: d=eye(d,E130[(s,m,w)])
    if (p,s,w) in SHEET: o=off(p); a=SHEET[(p,s,w)]; d=eye(d,(a[0]+o[0],a[1]+o[1]))
    out.append(d)
json.dump(out,open('n2b.json','w')); print(len(d0),len(out),'dropped',drop)
if __name__=='__main__':
    for k in dict.fromkeys((d['page'],d['case'],d['mach'],d['sym']) for d in out):
        q=[d for d in out if (d['page'],d['case'],d['mach'],d['sym'])==k]; x=np.array([d['x'] for d in q]); y=np.array([d['y'] for d in q])
        sy=abs(cal_of(k[0])[1]['scale'][1]); bad=[]
        for i in range(len(q)):
            j=[a for a in range(max(0,i-3),min(len(q),i+4)) if a!=i]
            if len(j)<4: continue
            r=(y[i]-np.polyval(np.polyfit(x[j]-x[i],y[j],2),0))*sy
            if abs(r)>7: bad.append((round(x[i],1),round(y[i],3),round(r)))
        if bad: print(*k,bad)
        o=[(round(d['x'],1),d['want']) for d in q if abs(d['x']-d['want'])>.45]
        if o: print('   angle',*k,o)
