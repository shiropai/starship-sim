"""N (CR-74458) figs 13 and 14: reading 1 = centre by eye, reading 2 = the dot the report prints in the middle of each symbol
(the outline where the dot is lost in lines: more than 6 px from reading 1). usage: n_read.py, in a folder with n/p-33.pgm, n/p-34.pgm"""
import json, numpy as np
from PIL import Image
import ad_candidates as R, ae_read as E
V=E.V
T={33:dict(fig='13',item='CN slope',ax=((14,912),(0,1439),330,1200),x=(316,1068,5),sym={
 'N 0 fins':V('420,1208 435,1203 451,1196 465,1201 481,1201 497,1201 530,1216 556,1214 615,1222 676,1215 766,1222 826,1223'),
 'N 4 fins':V('434,1090 452,1076 463,1055 496,1079'),
 'N 8 fins':V('421,1004 435,996 448,987 464,967 481,979 496,991 529,1017 558,1033 615,1096 677,1137 765,1140 825,1134 914,1168 1030,1172')}),
34:dict(fig='14',item='CP slope',ax=((8,122),(0,1325),330,1200),x=(317,1070,5),sym={'N 0 fins':V('418,593 433,594 448,645 462,597 477,564 494,553 528,514 554,442 613,405 674,439 763,437 822,434')})}
NOM=(.7,.8,.9,1.,1.1,1.2,1.4,1.61,2.01,2.41,2.99,3.39,3.98,4.75)
def outline(kind,s):
    n=int(s)+6; g=np.arange(-n,n+1); X,Y=np.meshgrid(g,g)
    if '0' in kind: r=np.maximum(Y*1.45,abs(X)*1.05-Y*.55)
    elif '4' in kind: r=(abs(X)+abs(Y))*.85
    else: r=np.hypot(X,Y)
    return abs(r-s)<=1.6,(r<s-3),(r>s+3)&(r<s+5),n
E.outline=outline
def dot(d,x,y):
    """Middle of the printed dot, the darkest disc of 4 to 5 px near the middle of the fitted outline."""
    n=9; g=np.arange(-n,n+1); X,Y=np.meshgrid(g,g); r=np.hypot(X,Y); best=(-9,)
    for s in (4,4.5,5):
        for cy in range(y-9,y+6):
            for cx in range(x-5,x+6):
                w=d[cy-n:cy+n+1,cx-n:cx+n+1]; q=w[r<=s].mean()-.8*w[(r>s+1.5)&(r<s+4)].mean()-.01*np.hypot(cx-x,cy-y+1.5)
                best=max(best,(q,cx,cy))
    return best[1:]
if __name__=='__main__':
    out=[]; items=[]
    for p,t in T.items():
        img=Image.open(f'n/p-{p}.pgm'); d=(np.array(img)<128).astype(float); f=d.shape[1]/R.V; k=2/f; (v1,y1),(v2,y2),l,r=t['ax']
        R.PAGES[p]=('N',0,(v1,y1*k),(v2,y2*k),l*k,r*k); val,px,rms,kept,total,good=R.axes(d,p); print(p,good,'lines',px,'rms px',round(rms/px,2),kept,total)
        x0,x1,m=t['x']
        for shape,pts in t['sym'].items():
            for x,y in pts:
                b=E.fit(d,shape,x,y,5,tuple(np.arange(10,19,.5))); u=dot(d,b[1],b[2]); u=u if abs(u[1]-y)<=6 else (b[1],b[2]); mach=(x-2*x0)/(2*(x1-x0))*m; near=min(NOM,key=lambda q:abs(q-mach))
                a,c=val(x,y),val(*u); out.append(dict(page=p,fig=t['fig'],shape=shape,item=t['item'],mach_read=round(mach,3),mach=near,eye=a,fit=c,px=px,rms=rms,size=b[3])); items.append((img,u[0],u[1],f"{shape[2]} {near} {c:.2f}",(x,y)))
    json.dump(out,open('n_read.json','w'))
    import ad_read; ad_read.sheet(items,'n/sheet.png')
    df=np.array([(o['eye']-o['fit'])/o['px'] for o in out]); print(len(out),'diff px',df.mean(),df.std(),abs(df).max()); print([(o['mach_read'],o['mach']) for o in out if abs(o['mach_read']-o['mach'])>.03])
