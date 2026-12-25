"""Set O, NASA TM X-3309 figs. 3-7 and 13-17 (a): C_N of the body N1C1 with wings W1 to W5, alpha up to 15.5 deg. Start positions by eye."""
import os
import sys, json
S=os.environ['C107_WORK'] + '/'
sys.path.insert(0,S+'repo/tools')
import numpy as np
from PIL import Image
from c107_digitize_common import DARK_BELOW, calibrate, read_marker
Z=2800/2576
O={19:(853,1565,54,310,0),23:(852,1565,575,307,1),27:(888,1593,1090,291,2),31:(811,1527,1603,309,3),35:(951,1518,2117,305,4),59:(891,1567,48,321,0),63:(937,1567,580,323,1),67:(935,1501,1092,323,2),71:(858,1435,1600,313,3),75:(923,1529,2119,307,4)}
M={19:.6,23:.9,27:1.2,31:1.5,35:2.0,59:.6,63:.9,67:1.2,71:1.5,75:2.0}
F={19:'3a',23:'4a',27:'5a',31:'6a',35:'7a',59:'13a',63:'14a',67:'15a',71:'16a',75:'17a'}
P={19:('108,387 190,344 270,303 375,258','194,329 267,285 377,245','190,336 268,277 376,253'),
23:('626,378 710,325 791,279 897,235','711,289 791,253 899,213','695,294 773,232 870,225 966,193'),
27:('1221,312 1302,262 1410,205','1220,305 1302,248 1414,184','1204,317 1281,264 1380,203 1480,149'),
31:('1656,392 1737,351 1820,316 1926,268','1737,351 1820,306 1932,253','1721,358 1798,319 1897,265 1998,212'),
35:('2228,376 2310,345 2418,308','2229,375 2310,340 2418,301','2215,380 2288,350 2387,311 2486,271'),
59:('172,366 243,321 342,276 440,247','187,339 264,294 373,255','104,400 187,340 264,294 373,256'),
63:('700,353 772,307 878,260 970,229','716,304 796,270 904,232','632,389 718,295 799,236 904,220'),
67:('1211,354 1279,306 1386,247 1482,201','1220,337 1301,280 1415,218','1220,337 1301,280 1411,216'),
71:('1722,361 1795,326 1899,279 1999,234','1736,352 1817,311 1932,259','1654,397 1735,352 1817,311 1927,257'),
75:('2218,382 2292,357 2390,322 2492,284','2234,375 2313,344 2421,304','2235,374 2313,344 2421,304')}
raw=[]
for p,(ox,oy,ax,y10,k) in O.items():
    im=np.array(Image.open(f'ot/o-{p:03d}.png').convert('L'))<DARK_BELOW
    X=lambda x:ox+x*Z-560*k; Y=lambda y:oy+y*Z
    cal=calibrate(im,[(X(ax+64.6*i),2.5*i) for i in range(1,6)],[(Y(y10+55.3*i),10-5*i) for i in(-4,-3,-2,-1,0,1)],int(Y(y10-28)),int(X(ax+32)))
    print(p,'residual',cal['residual'].round(3),'px per unit',cal['scale'].round(2))
    first={'circle':'W1','square':'W2','diamond':'W3'} if p<50 else {'circle':'W5','square':'W2','diamond':'W4'}
    for kind,s in zip(('circle','square','diamond'),P[p]):
        for q in s.split():
            x,y=map(float,q.split(',')); r={'circle':12,'square':11,'diamond':12}[kind]
            a=read_marker(im,cal,kind,X(x),Y(y),r,5); b=read_marker(im,cal,kind,X(x)+1,Y(y)+1,r-1,5)
            near=[t for j,u in enumerate(P[p]) for t in u.split() if t!=q or j!=('circle','square','diamond').index(kind)]
            overlap=any(abs(float(t.split(',')[0])-x)<20 and abs(float(t.split(',')[1])-y)<20 for t in near)
            e=max(a['dy'],abs(a['y']-b['y']))+(2/cal['scale'][1] if overlap else 0)
            raw.append(dict(p=p,mach=M[p],wing=first[kind],alpha=a['x'],value=a['y'],reading=e,alpha_reading=max(a['dx'],abs(a['x']-b['x'])),score=a['score'],overlap=overlap,figure=F[p]))
            print('  ',M[p],first[kind],round(a['x'],2),round(a['y'],2),'err',round(e,2),round(a['dx'],2),'score',round(a['score'],2),'overlap' if overlap else '')
json.dump(raw,open('o_raw.json','w'))
import itertools
d=[(a['value']-b['value'],a['alpha']-b['alpha'],a['mach'],a['alpha']) for a,b in itertools.combinations([r for r in raw if r['wing']=='W2'],2) if a['mach']==b['mach'] and a['p']!=b['p'] and abs(a['alpha']-b['alpha'])<1]
print('W2 drawn twice',[tuple(round(v,2) for v in q) for q in d])
