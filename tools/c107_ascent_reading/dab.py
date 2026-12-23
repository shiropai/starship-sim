"""Set AB, NASA CR-61365 fig. 4: C_N and CP/D (from the base) over the Reynolds number, alpha 10 and 15 deg. Start positions by eye on the 1.5x crops."""
import os
import sys, json
S=os.environ['C107_WORK'] + '/'
sys.path.insert(0, S+'repo/tools')
import numpy as np
from PIL import Image
from c107_digitize_common import DARK_BELOW, calibrate, read_marker
B={33:((560,1440),(1800,970),510),34:((580,1250),(1830,810),585),35:((580,1330),(1830,890),600),36:((560,1230),(1780,890),720)}
MACH={33:.4,34:.8,35:1.2,36:2.0}
# column of 1e6 and 1e7; row of C_N 0 and 1; row of CP/D 8 and 5 on the scale of 10 deg (crop pixels)
AX={33:((841,1642,450,128),(829,1630,547,1033)),34:((834,1637,521,203),(832,1637,633,1118)),35:((828,1628,541,222),(829,1630,671,1157)),36:((824,1625,680,358),(886,1692,785,1270))}
T=lambda s:[tuple(map(float,q.split(','))) for q in s.split()]
P={
(33,'CN',10,'circle'):'85,288 283,311 321,308 437,312 467,312',(33,'CN',15,'circle'):'85,92 192,146 282,186 321,199 437,221 473,219 526,216',
(33,'CN',10,'square'):'285,300 321,317 527,290',(33,'CN',15,'square'):'85,145 285,219 322,232 527,175',
(33,'CP',10,'circle'):'70,690 179,642 268,629 308,626 428,665 458,677 511,693',(33,'CP',15,'circle'):'70,1034 180,982 270,940 308,911 428,874 458,888 511,946',
(33,'CP',10,'square'):'74,805 271,758 313,567 521,793',(33,'CP',15,'square'):'72,1076 270,970 312,848 521,1031',
(34,'CN',10,'circle'):'240,370 355,376 452,366 465,376 484,371 597,366 696,361 849,356 1093,346 1108,352 1335,352',
(34,'CN',15,'circle'):'239,157 356,257 455,263 466,266 484,268 597,231 696,235 849,219 1093,218 1107,218 1334,226',
(34,'CN',10,'square'):'239,350 452,344 485,349 696,331',(34,'CN',15,'square'):'238,238 453,231 485,237 696,199',
(34,'CP',10,'circle'):'241,776 355,749 451,812 464,797 484,803 596,822 692,826 849,805 1090,836 1106,786 1332,825',
(34,'CP',15,'circle'):'240,1160 353,1001 449,1012 465,1008 484,998 596,1075 693,1062 848,1055 1089,1063 1105,1040 1331,1054',
(34,'CP',10,'square'):'239,883 453,899 480,866 693,903',(34,'CP',15,'square'):'236,1116 441,1101 480,1090 693,1105',
(35,'CN',10,'circle'):'276,351 391,365 459,366 493,365 519,366 632,366 727,360 919,367 1136,366 1372,371',
(35,'CN',15,'circle'):'274,128 389,189 458,226 492,228 517,214 632,203 727,184 918,210 1137,201 1372,219',
(35,'CN',10,'square'):'276,363 511,319 728,328',(35,'CN',15,'square'):'275,205 492,190 511,169 727,150',
(35,'CP',10,'circle'):'282,825 391,815 460,815 497,832 521,841 632,856 732,870 921,858 1142,850 1377,839',
(35,'CP',15,'circle'):'284,1142 396,1072 459,1039 497,1050 522,1071 632,1100 734,1106 921,1096 1143,1087 1377,1081',
(35,'CP',10,'square'):'280,876 497,900 511,932 732,871',(35,'CP',15,'square'):'282,1118 497,1119 516,1135 736,1103',
(36,'CN',10,'circle'):'308,417 400,437 455,461 512,470 551,474 652,461 886,449 1135,480 1200,445 1446,462',
(36,'CN',15,'circle'):'308,103 401,115 455,134 514,154 551,168 650,149 758,152 886,150 1136,199 1200,151 1441,150',
(36,'CN',10,'square'):'308,438 757,439',(36,'CN',15,'square'):'308,160 512,172 758,135',
(36,'CP',10,'circle'):'370,1032 464,989 517,923 578,917 615,954 711,979 820,997 947,999 1197,975 1264,996 1502,969',
(36,'CP',15,'circle'):'371,1321 466,1312 515,1288 578,1278 613,1274 711,1279 819,1284 947,1289 1199,1274 1264,1290 1503,1283',
(36,'CP',10,'square'):'577,1029 616,996 820,1011',(36,'CP',15,'square'):'371,1333 819,1297'}
im={p:np.array(Image.open(f'{S}c107n/ab3-{p}.png').convert('L'))<DARK_BELOW for p in B}
cals={}; out=[]
import c132_digitize_common as cm
def line(img, vertical, start, span, reach=5):
    # the straight line, moved up to `reach` px at each end, that covers the most ink (these grids are too dense to follow line by line)
    t=np.arange(*span); u=(t-span[0])/(span[1]-span[0]); best=(-1,)
    for d0 in np.arange(-reach,reach+.5,.5):
        for d1 in np.arange(-reach,reach+.5,.5):
            c=np.rint(start+d0+(d1-d0)*u).astype(int); v=(img[t,c] if vertical else img[c,t]).mean()
            if v-1e-4*(abs(d0)+abs(d1))>best[0]: best=(v-1e-4*(abs(d0)+abs(d1)),d0,d1)
    k=(best[2]-best[1])/(span[1]-span[0]); return (start+best[1]-k*span[0],k),best[0]
def calibrate(img, cols, rows, *_):
    rs=(int(min(r for r,_ in rows)),int(max(r for r,_ in rows))); cs=(int(min(c for c,_ in cols)),int(max(c for c,_ in cols)))
    V=[(*line(img,True,c,rs),v) for c,v in cols]; H=[(*line(img,False,r,cs),v) for r,v in rows]
    print('   ink on the lines',[round(q[1],2) for q in V],[round(q[1],2) for q in H])
    coef,res=cm.affine([cm.axes_crossing(v[0],h[0]) for v in V for h in H],[(v[2],h[2]) for v in V for h in H])
    return dict(coef=coef,residual=np.abs(res).max(axis=0),scale=np.array(cm.scales(coef)))
for p in B:
    for item in('CN','CP'):
        o=B[p][item=='CP']; off=B[p][2] if item=='CP' else 0
        a,b,r0,r1=AX[p][item=='CP']
        X=lambda x,o=o:o[0]+x/1.5; Y=lambda y,o=o,off=off:o[1]+(y-off)/1.5
        cols=[(X(a+(b-a)*np.log10(k)),6+np.log10(k)) for k in(1,2,3)]+[(X(a+(b-a)*(np.log10(k)-1)),5+np.log10(k)) for k in(2,3,4)]
        rows=[(Y(r0+(r1-r0)*k/5),k/5) for k in range(1,5)] if item=='CN' else [(Y(r0+(r1-r0)*k/6),8-k/2) for k in (0,2,4,6)]
        try: cal=calibrate(im[p],cols,rows,int(Y(r0+(r1-r0)*.33)),int(X(a+(b-a)*.12)))
        except Exception as e: print('CAL FAIL',p,item,e); continue
        cals[p,item]=(cal,X,Y); print(p,item,'grid residual log Re, value',cal['residual'].round(4),'px per unit',np.round(cal['scale'],1))
for (p,item,al,kind),s in P.items():
    if (p,item) not in cals: continue
    cal,X,Y=cals[p,item]
    for x,y in T(s):
        r=10 if kind=='circle' else 9
        a=read_marker(im[p],cal,kind,X(x),Y(y),r,4); b=read_marker(im[p],cal,kind,X(x)+1,Y(y)-1,r-.7,4)
        v,w=a['y'],b['y']; e=max(a['dy'],abs(v-w))
        eye=1-(y-AX[p][0][3])/(AX[p][0][2]-AX[p][0][3]) if item=='CN' else 8-(y-AX[p][1][2])*3/(AX[p][1][3]-AX[p][1][2])
        if item=='CP' and al==15: v+=1; eye+=1
        out.append(dict(p=p,mach=MACH[p],item=item,alpha=al,kind=kind,re=10**a['x'],v=v,e=e,eye=eye,score=a['score']))
        flag=' <<' if abs(v-eye)>.05 or a['score']<.3 else ''
        print(p,item,al,kind,f"Re {10**a['x']:.3g} v {v:.3f} eye {eye:.3f} err {e:.3f} score {a['score']:.2f}{flag}")
json.dump(out,open('ab_raw.json','w'))
