import sys; sys.path.insert(0,'k')
from xfit import *
import xrun
def grid(im,x0,x1,y0,y1,nx,vx,ny,vy):
    """value = p0+p1*row+p2*col for the horizontal lines, same for the vertical ones; robust"""
    def fit(horizontal):
        n,(va,vb)=(ny,vy) if horizontal else (nx,vx); obs=[]
        lo,hi=(x0,x1) if horizontal else (y0,y1)
        for k in range(n+1):
            v=va+(vb-va)*k/n; g=(y0+(y1-y0)*k/n) if horizontal else (x0+(x1-x0)*k/n)
            for t in np.linspace(lo+6,hi-6,60):
                t=int(t); s=int(round(g)); pr=im[s-9:s+10,t] if horizontal else im[t,s-9:s+10]
                q=np.nonzero(pr)[0]
                if not len(q) or q[-1]-q[0]>5: continue
                c=s-9+(q[0]+q[-1])/2; obs.append((c,t,v))
        o=np.array(obs); keep=np.ones(len(o),bool)
        for _ in range(6):
            A=np.c_[np.ones(keep.sum()),o[keep,0],o[keep,1]]; p=np.linalg.lstsq(A,o[keep,2],rcond=None)[0]
            r=o[:,2]-(p[0]+p[1]*o[:,0]+p[2]*o[:,1]); keep=abs(r)*abs(1/p[1])<2.5
        lines=len(set(o[keep,2])); return p,float(np.sqrt((r[keep]**2).mean())),lines
    return fit(True),fit(False)
Fr={18:(1.516,[(224,618),(697,1091),(1169,1563)],[(432,738)]*3,[(815,1208),(814,1204),(814,1201)],10,(0,100)),
19:(1.5147,[(203,596),(675,1069),(1147,1543)],[(322,632),(317,627),(314,623)],[(708,1087),(703,1083),(699,1079)],10,(0,100)),
31:(1.5137,[(206,564),(695.5,1054.5),(1187,1547)],[(323,670),(318,665),(314,661)],[(757,1188),(751,1184),(747,1179)],8,(0,4)),
32:(1.5147,[(294,621),(744,1071),(1193,1521)],[(383.5,700)]*3,[(780,1187),(780,1185),(780,1183)],8,(0,8)),
33:(1.5137,[(289,615),(737,1064),(1186,1513)],[(344,662),(341,659),(337,655)],[(742,1140),(738,1136),(735,1134)],8,(0,8))}
MA=(2.37,2.98,3.90); IM={p:np.array(Image.open(f'k/XR{p}.png').convert('L'))<128 for p in Fr}; CAL={}
for p,(f,xs,cm,cn,nx,vx) in Fr.items():
    for k in range(3):
        for it,yy,n,vy in (('cm',cm[k],8,(8,-8)),('cn',cn[k],10,(16,-4))):
            CAL[p,k,it]=grid(IM[p],xs[k][0]*f,xs[k][1]*f,yy[0]*f,yy[1]*f,nx,vx,n,vy)
            h,v=CAL[p,k,it]; print(p,MA[k],it,'px/unit %.2f'%(-1/h[0][1]),'rms %.3f'%h[1],h[2],'lines; x px/unit %.2f'%(1/v[0][1]),'rms %.3f'%v[1],v[2])
def local(im,cx,seeds,reach,dxs):
    ks=list(seeds); cy=int(np.mean(list(seeds.values()))); win=int(max(abs(s-cy) for s in seeds.values()))+reach+18; best=None
    D=im[cy-win:cy+win+1,cx-30:cx+31].astype(float)
    for dx in dxs:
        x0=cx+dx; own={};mk={};Y={}
        for k in ks:
            ys=np.arange(round(seeds[k])-reach,round(seeds[k])+reach+1); s=[];m=[]
            for y in ys:
                c=np.rint(PT[k][:,0]+x0).astype(int); r=np.rint(PT[k][:,1]+y).astype(int); s.append(im[r,c].mean())
                M=np.zeros_like(D,bool)
                for a in(-1,0,1):
                    for b in(-1,0,1): M[np.clip(r+a-cy+win,0,2*win),np.clip(c+b-cx+30,0,60)]=True
                m.append(M)
            own[k]=np.array(s);mk[k]=np.array(m);Y[k]=ys
        pos={k:int(own[k].argmax()) for k in ks}; last=-1
        for _ in range(8):
            for k in ks:
                oth=np.zeros_like(D,bool)
                for j in ks:
                    if j!=k: oth|=mk[j][pos[j]]
                sc=(mk[k]*(D*~oth)).sum((1,2))/60+5*own[k]; pos[k]=int(sc.argmax())
            un=np.zeros_like(D,bool)
            for j in ks: un|=mk[j][pos[j]]
            t=(D*un).sum()/60+5*sum(own[j][pos[j]] for j in ks)
            if t<=last+1e-9: break
            last=t
        if best is None or last>best[0]: best=(last,x0,{k:float(Y[k][pos[k]]) for k in ks},{k:round(float(own[k][pos[k]]),2) for k in ks})
    return best
N={'c':'circle','s':'square','d':'diamond','t':'triangle','r':'right'}
def ps(t): return {N[q[0]]:float(q[1:]) for q in t.split()}
# corrections by eye to the joint fit of figure 3: (page, Mach index, column 0-9): changes; '-x' = not readable, dropped
FIX={(19,0,0):'-s',(19,0,3):'c1241 s1230 d1222',(19,1,0):'-c -t',(19,2,0):'-s -r',(19,2,1):'r1320 s1357 t1347',(19,2,2):'r1237 c1298 s1293',(19,2,3):'r1199 t1229',(19,2,4):'r1183 t1224 s1241',
(19,1,5):'-c -s -d -t -r',(19,2,6):'-r',
(18,0,0):'s1627',(18,0,2):'c1540 s1539',(18,0,3):'-c',(18,0,4):'r1402',(18,1,0):'s1633 -c -t',(18,1,2):'s1557 -c',(18,1,4):'-c',(18,2,0):'-s -t',(18,2,1):'s1588 -c -t -r',(18,2,2):'r1503 t1543 -s',(18,2,3):'r1481 t1517 -s',(18,2,4):'r1460 -t -d -s',
(18,0,8):'d868 c918',(18,0,9):'d858 c944',(18,1,5):'-t',(18,1,6):'c899',(18,1,8):'-s',(18,2,7):'r906 -t -s',(18,2,8):'r902',(18,2,9):'-t -s -r'}
SH={'circle':'X 1','square':'X 2','diamond':'X 4','triangle':'X 6','right':'X 7'}; AL=dict(circle=30,square=45,diamond=60,triangle=75,right=90)
rows=[]; 
def val(p,k,it,x,y): (h,*_),(v,*_)=CAL[p,k,it]; return h[0]+h[1]*y+h[2]*x, v[0]+v[1]*x+v[2]*y, -1/h[1]
for p in (18,19):
    X,Nn,M=xrun.C[p]; F=json.load(open(f'k/fit{p}.json')); cells=[];ov=[]
    for k in range(3):
        cr=[];fr=[]
        for c in range(10):
            sd={q:v for q,v in F[k][c][1].items()}
            for w in FIX.get((p,k,c),'').split():
                if w[0]=='-': sd.pop(N[w[1]])
                else: sd[N[w[0]]]=float(w[1:])
            it='cn' if c<5 else 'cm'; x=X[k][c%5]; y=(Nn if c<5 else M)[k][c%5]; cr.append((x,y))
            if not sd: fr.append((x,{})); continue
            b=local(IM[p],x,sd,4,range(-3,6)); fr.append((b[1],b[2]))
            for q,yy in b[2].items():
                v,a,s=val(p,k,it,b[1],yy); rows.append(dict(page=p,mach=MA[k],shape=SH[q]+('+0' if p==18 else '+2'),alpha=(30,45,60,75,90)[c%5],it=it,v=v,xread=a,seed=sd[q],y=yy,score=b[3][q],scale=s))
        cells.append(cr);ov.append(fr)
    overlay(p,cells,ov,f'k/ov{p}.png')
S10={31:dict(shape=lambda n:f'X 4+{n}',x=[{1:295,2:385,3:474},{1:788,2:877,3:966},{1:1278,2:1368,3:1457}],
 cn=[{1:'c1029 s972 d937 t905 r897',2:'c1016 s956 d900 t866 r866',3:'c1006 s925 d868'},{1:'c1032 s986 d954 t905 r905',2:'c1020 s967 d913 t874 r874',3:'c1008 s939 d880'},{1:'c1037 s999 d945 t920 r912',2:'c1026 s969 d917 t884 r882',3:'c1014 s956 d887'}],
 cm=[{1:'c496 s521 d521 t552 r562',2:'c491 s514 d534 t545 r558',3:'c481 s533 d547'},{1:'c486 s491 d511 t544 r556',2:'c485 s495 d530 t548 r565',3:'c476 s516 d548'},{1:'c505 s491 d527 t530 r547',2:'c508 s515 d541 t550 r551',3:'c506 s506 d559'}]),
33:dict(shape=lambda n:{3:'X 3+2',5:'X 4+2',7:'X 5+2'}[n],x=[{3:411,5:492,7:574},{3:860,5:942,7:1023},{3:1309,5:1390,7:1472}],
 cn=[{3:'c998 s951 d922 t896 r894',5:'c981 s926 d876 t846 r846',7:'c965 s899'},{3:'c1001 s971 d941 t900 r895',5:'c985 s938 d889 t851 r851',7:'c969 s901'},{3:'s977 d932 t905 r900',5:'c992 s941 d893 t857 r857',7:'c978 s911'}],
 cm=[{3:'c545 s545 d553 t572 r585',5:'c498 s518 d539 t548 r560',7:'c516 s562'},{3:'c508 s511 d532 t568 r582',5:'c494 s500 d535 t553 r563',7:'c513 s561'},{3:'s518 d548 t566 r577',5:'c513 s520 d546 t553 r554',7:'c534 s568'}]),
32:dict(shape=lambda n:{3:'X 3+0',5:'X 4+0',7:'X 5+0'}[n],x=[{3:417,5:498,7:580},{3:867,5:949,7:1031},{3:1317,5:1398,7:1480}],
 cn=[{3:'c1061 s1038 d1025 t1018 r1018',5:'c1042 s1003 d975 t957 r953',7:'c1023 s975'},{3:'c1067 s1048 d1038 t1030 r1030',5:'c1053 s1020 d987 t977 r971',7:'c1036 s997'},{3:'c1073 s1045 d1033 t1037 r1030',5:'c1058 s1016 d995 t977 r982',7:'c1044 s994'}],
 cm=[{3:'c552 s562 d556 t550 r550',5:'c520 s528 d533 t524 r524',7:'c553 s558'},{3:'c555 s560 d558 t553 r553',5:'c540 s542 d566 t533 r544',7:''},{3:'c548 s570 d577 t562 r548',5:'c555 s570 d596 t570 r543',7:'c573 s583'}])}
for p,q in S10.items():
    f=Fr[p][0]
    for it in('cn','cm'):
        cells=[];ov=[]
        for k in range(3):
            cr=[];fr=[]
            for n,x in q['x'][k].items():
                sd={a:b*f for a,b in ps(q[it][k][n]).items()}; X=round(x*f); y=round(np.mean(list(sd.values()))) if sd else 800; cr.append((X,y))
                if not sd: fr.append((X,{}));continue
                b=local(IM[p],X,sd,7,range(-5,6)); fr.append((b[1],b[2]))
                for a,yy in b[2].items():
                    v,xr,s=val(p,k,it,b[1],yy); rows.append(dict(page=p,mach=MA[k],shape=q['shape'](n),alpha=AL[a],it=it,v=v,xread=xr,seed=sd[a],y=yy,score=b[3][a],scale=s))
            cells.append(cr);ov.append(fr)
        overlay(p,cells,ov,f'k/ov{p}{it}.png',W=50,H=250 if it=='cn' else 180,F=3)
json.dump(rows,open('k/xrows.json','w'))
# X 4 read in two or three figures
G={}
for r in rows: G.setdefault((r['mach'],r['shape'],r['alpha'],r['it']),[]).append((r['page'],round(r['v'],2)))
d={'cn':[],'cm':[]}
for g,l in sorted(G.items()):
    if len(l)>1:
        a=[v for _,v in l]; d[g[3]].append(max(a)-min(a))
        if max(a)-min(a)>.2: print(g,l)
for i in d: print(i,len(d[i]),'spread rms',np.sqrt(np.mean(np.square(d[i]))).round(3),'max',max(d[i]).round(2))
print('low score',[(r['page'],r['mach'],r['shape'],r['alpha'],r['it'],r['score']) for r in rows if r['score']<.75])
