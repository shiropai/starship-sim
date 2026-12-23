"""AE (NASA TM X-53770) figs 25a-c, 26: reading 1 = centre placed by eye on an enlarged picture, reading 2 = outline fit near it."""
import json, numpy as np
from PIL import Image, ImageDraw
import ad_candidates as R
Z=lambda t:[(float(a)/3+820,(float(b)/3+960) if float(b)<780 else (float(b)-790)/3+1540) for a,b in (q.split(',') for q in t.split())]
V=lambda t:[(2*float(a),2*float(b)) for a,b in (q.split(',') for q in t.split())]
T={153:dict(fig='25a',shape='AE 4',ax=((10,312),(0,977),362,1420),sym={
 'MSFC':(Z('93,425 246,451 321,492 399,530 485,555 561,302 638,260 723,234 844,99 1245,136')+V('757,534 891,552 1018,547'),Z('101,1143 254,1161 324,1147 409,1131 488,1057 570,1138 650,1151 730,1118 853,1156 1251,1113')+V('758,808 892,803 1018,800')),
 'CAL':(Z('89,583 249,609 330,627 408,634 487,553 564,454 647,377 727,297'),Z('94,1094 254,1067 331,1066 415,1061 490,1057 576,1061 650,1069 730,1098')),
 'LTV':(Z('244,540 322,560 404,579 487,553 561,427 644,352 806,362 964,142 1285,217')+V('678,518 757,534'),Z('252,1083 328,1112 409,1131 490,1062 570,1138 650,1092 813,1018 965,1137 1298,935')+V('678,814 758,808')),
 'AEDC A':(Z('914,240 1285,216')+V('691,526 757,534'),Z('919,1060 1292,1058')+V('691,811 758,806')),
 'AEDC E':(V('1030,590'),V('1030,799'))}),
154:dict(fig='25b',shape='AE 4',ax=((10,131),(2,927),460,1350),sym={'MSFC':(V('558,490 598,502 616,516 636,524 655,528 674,477 694,468 713,454 746,423 846,444 1051,485 1252,505'),V('556,906 596,901 616,889 635,892 655,872 674,895 694,882 715,889 745,896 846,882 1053,867 1253,861'))}),
155:dict(fig='25c',shape='AE 4',ax=((10,201),(2,1021),459,1380),sym={'MSFC':(V('561,582 601,585 622,598 641,604 660,618 682,563 703,560 722,539 755,513 859,528 1073,562 1279,576'),V('561,986 602,997 623,989 641,986 662,957 682,981 702,967 723,979 757,978 859,968 1072,953 1278,957')),
 'LTV':(V('600,593 620,604 642,604 663,600 682,542 703,560 745,528 787,527 869,529 951,531 1073,562'),V('600,982 620,990 642,987 664,985 682,998 704,984 745,980 787,972 869,966 951,969 1072,960'))}),
156:dict(fig='26',shape='AE 5',ax=((10,110),(0,962),398,738),sym={'LTV':(V('516,426 532,440 550,447 567,438 601,404 635,369'),V('515,777 532,780 549,778 567,771 600,771 634,779'))})}
M0={153:(360,1424,8),154:(458,1353,4.5),155:(457,1382,4.5),156:(396,738,2)}
NOMINAL=(.5,.7,.8,.9,1.,1.1,1.2,1.3,1.4,1.46,1.53,1.6,1.96,2.,2.4,2.5,2.99,4.,4.96,5.04)
def outline(kind,s):
    n=int(s)+5; g=np.arange(-n,n+1); X,Y=np.meshgrid(g,g)
    if kind=='CAL': r=np.maximum(abs(X),abs(Y))
    elif kind=='AEDC A': r=np.maximum(Y*1.6,abs(X)*1.05-Y*.55)*1.0
    elif kind=='LTV': r=np.where(Y<0,np.hypot(X,Y*1.25),abs(X)*.9+abs(Y)*.9)
    else: r=np.hypot(X,Y)
    return abs(r-s)<=1.1,(r<s-2.2),(r>s+2.2)&(r<s+3.8),n
def fit(d,kind,x,y,reach,sizes):
    best=(-9,)
    for s in sizes:
        on,inn,out,n=outline(kind,s)
        for cy in range(round(y)-reach,round(y)+reach+1):
            for cx in range(round(x)-reach-1,round(x)+reach+2):
                w=d[cy-n:cy+n+1,cx-n:cx+n+1]; q=w[on].mean()-.35*w[inn].mean()-.35*w[out].mean()
                if q>best[0]: best=(q,cx,cy,s)
    return best
if __name__=='__main__':
    out=[]; items=[]
    for p,t in T.items():
        img=Image.open(f'ae/h-{p}.pgm').rotate(270,expand=True); d=(np.array(img)<128).astype(float); f=d.shape[1]/R.V
        (v1,y1),(v2,y2),l,r=t['ax']; k=2/f; R.PAGES[p]=('AE',0,(v1,y1*k),(v2,y2*k),l*k,r*k); val,px,rms,kept,total,good=R.axes(d,p)
        print(p,good,'lines',round(px,5),'per px, rms px',round(rms/px,2),kept,total)
        x0,x1,m=M0[p]; col=d[int(y1*2+60):int(y2*2-60)].mean(0); snap=lambda x:int(2*x)-8+int(np.argmax(col[int(2*x)-8:int(2*x)+9])); 
        for tunnel,(cp,cn) in t['sym'].items():
            for item,pts in (('CP slope',cp),('CN slope',cn)):
                for x,y in pts:
                    b=fit(d,tunnel,x,y,4,(7,7.5,8,8.5,9,9.5,10) if p==153 else tuple(np.arange(10,16,.5))); mach=(x-2*x0)/(2*(x1-x0))*m; near=min(NOMINAL,key=lambda q:abs(q-mach))
                    a,c=val(x,y),val(b[1],b[2]); out.append(dict(page=p,fig=t['fig'],shape=t['shape'],tunnel=tunnel,item=item,mach_read=round(mach,3),mach=near,eye=a,fit=c,score=round(float(b[0]),2),px=px,rms=rms,size=b[3]))
                    items.append((img,b[1],b[2],f"{t['fig']} {tunnel[:6]} {near} {c:.2f}",(x,y)))
    json.dump(out,open('ae_read.json','w'))
    import ad_read
    for k in range(0,len(items),84): ad_read.sheet(items[k:k+84],f'ae/sheet{k//84}.png')
    df=np.array([(o['eye']-o['fit'])/o['px'] for o in out]); print(len(out),'diff px mean',df.mean(),'std',df.std(),'max',abs(df).max()); print('mach off',max(abs(o['mach_read']-o['mach']) for o in out),[ (o['fig'],o['mach_read'],o['mach']) for o in out if abs(o['mach_read']-o['mach'])>.025])
