import json, numpy as np
from PIL import Image, ImageDraw
import ad_candidates as R
C=json.load(open('ad_cands.json'))
PICK={(69,33,5):2.588,(70,33,2.5):2.947,(74,33,5):2.243,(75,33,5):2.406,(71,40,2.5):(0,2.11),(81,33,2.5):(-33,-.15)}
NONE={(p,t,0) for p in (78,79) for t in (10,20,33,40)}
def sheet(items,name):
    n=12; W=150; im=Image.new('RGB',(n*W,(len(items)+n-1)//n*(W+14)),'white'); dr=ImageDraw.Draw(im)
    for k,(page,x,y,txt,bx) in enumerate(items):
        g=page.crop((int(x)-25,int(y)-25,int(x)+25,int(y)+25)).resize((W,W)).convert('RGB'); ox,oy=(k%n)*W,(k//n)*(W+14); im.paste(g,(ox,oy+14))
        cx,cy=ox+75+(x-int(x))*3,oy+14+75+(y-int(y))*3; dr.line((cx-20,cy,cx+20,cy),fill='red',width=2); dr.line((cx,cy-20,cx,cy+20),fill='red',width=2)
        if bx: bx,by=ox+75+(bx[0]-int(x))*3,oy+89+(bx[1]-int(y))*3; dr.line((bx-20,by,bx+20,by),fill='blue',width=2)
        dr.text((ox+2,oy+1),txt,fill='black')
    im.save(name)
if __name__=='__main__':
    out=[]; items=[]; ax={}
    for c in C:
        p,t,xd=c['page'],c['theta'],c['xd']
        if p not in ax: d=R.dark(p); ax[p]=(d,Image.open(f'ad/p-{p}.pgm'),)+R.axes(d,p)
        d,img,val,px,rms,*_=ax[p]
        if (p,t,xd) in NONE: continue
        want=PICK.get((p,t,xd)); half=t==10 and xd==0
        if want is None: _,x,y,_=c['cands'][0]; rx=ry=5
        elif isinstance(want,tuple):
            x=c['x']+want[0]; ys=np.arange(200,d.shape[0]-200); y=ys[np.argmin([abs(val(x,q)-want[1]) for q in ys])]; rx,ry=14,28
        else: q=min(c['cands'],key=lambda q:abs(q[3]-want)); x,y=q[1],q[2]; rx=ry=6
        b=R.fit(d,t,x,y,rx,ry,(11,12,13,14,15,16,17),half); s=b[3]; x,y=b[1],b[2]
        e=R.erode(d,x,y,11,9); tri=t==33
        if tri: x,y=x-s*.8/3,y+s*.8/3; e=e and (e[0]+11/6,e[1]-11/6)
        A=val(x,y); B=val(e[0],e[1]) if e else None
        out.append(dict(page=p,item=c['item'],mach=c['mach'],theta=t,xd=xd,x=round(float(x-c['x']),1),a=A,b=B,size=s,score=round(b[0],2),px=px,rms=rms,tri=s*1.6/6*px if tri else 0))
        items.append((img,x,y,f"{c['item']}{c['mach']} {t} {xd} {A:.3f}",e))
    json.dump(out,open('ad_read.json','w'))
    for k in range(0,len(items),72): sheet(items[k:k+72],f'ad/sheet{k//72}.png')
    df=np.array([(o['a']-o['b'])/o['px'] for o in out if o['b'] is not None]); print(len(out),'no blob',sum(o['b'] is None for o in out),'diff px rms',df.std(),'mean',df.mean(),'max',abs(df).max())
    d=R.dark(83); 
