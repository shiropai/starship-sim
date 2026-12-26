import os
import sys,json
S=os.environ['C107_WORK'] + '/'
sys.path.insert(0,S+'repo/tools')
import numpy as np
from c107_digitize_common import DARK_BELOW, load, calibrate, read_marker
SRC=dict(ntrs='19770026166',sha256='ddab387548811ed386b885b77bef8432ee62e8f964399370277c0153c1c9f59b')
# page: mach, letter, origin of the crop, upper and lower rows of crop, markers in crop pixels, first column / first inner row
P={106:(0.6,'a',(1295,620),(1295,1350),'271,195 388,260','270,1151 389,1136'),107:(0.9,'b',(1330,535),(1330,1260),'820,229 936,265','819,1151 936,1133'),
108:(1.2,'c',(1330,660),(1330,1380),'1380,206 1497,210','1378,1144 1495,1131'),109:(2.0,'d',(1340,540),(1340,1260),'1934,187 2051,264','1934,1141 2050,1105')}
C0={106:(92,92),107:(647,647),108:(1208,1208),109:(1771,1769)}
R0={106:(101,1103),107:(98,1103),108:(97,1102),109:(97,1101)}
out=[]
for k,(p,(m,l,o1,o2,cp,cn)) in enumerate(P.items()):
    im=load(S+'c107d',SRC,p,-1)<DARK_BELOW
    for item,o,ms,yo,c0,r0,vals in (('CP',o1,cp,0,C0[p][0],R0[p][0],[(1,-64.5)]),('CN',o2,cn,620,C0[p][1],R0[p][1],None)):
        X=lambda x:x-560*k+o[0]; Y=lambda y:y-yo+o[1]
        cols=[(X(c0)+59*i,2.5*(i+1)) for i in range(8)]
        rows=[(Y(r0)+64.7*i,11-i) for i in range(6)] if item=='CP' else [(Y(r0)-64.7*i,2+2*i) for i in range(6)]
        cal=calibrate(im,cols,rows,int(Y(r0)+(150 if item=='CP' else -100)),int(X(c0)+(88 if p==106 and item=="CN" else 430)))
        for t in ms.split():
            x,y=map(float,t.split(',')); a=read_marker(im,cal,'circle',X(x),Y(y),14.5,6); b=read_marker(im,cal,'circle',X(x)+2,Y(y)-2,13.5,7)
            v,e=a['y'],max(a['dy'],abs(a['y']-b['y'])); 
            if item=='CP': v,e=(13.5-v)/13.5,e/13.5
            print(p,m,item,round(a['x'],2),round(v,4),'err',round(e,4),round(a['dx'],3),'second',round(b['x'],2),round(b['y'],3),'first',round(a['y'],3),'score',round(a['score'],2),'resid',cal['residual'].round(3))
            out.append(dict(set='L',shape='L N7C1C3',mach=m,item=item,alpha=round(a['x'],2),value=round(v,4),reading=round(e,4),alpha_reading=round(a['dx'],3),figure='22'+l,reynolds=4.3e5))
json.dump(out,open('l_points.json','w'))
