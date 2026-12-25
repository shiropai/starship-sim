"""Third pass: symbols that lie on each other, searched within 9 px of the place seen by eye."""
import json,sys; import numpy as np; from PIL import Image,ImageDraw
sys.path.insert(0,'b'); import fin
TH,f=int(sys.argv[1]),sys.argv[2]; R0=json.load(open('b/r128.json')); R=json.load(open(f)); T=np.load('b/tmpl.npz')
H={120:[('triangle',181,578),('triangle',284,652),('triangle',373,726),('triangle',488,834),('diamond',305,647),('diamond',426,751)],
   102:[('triangle',495,363),('triangle',666,280),('triangle',737,238)],100:[('triangle',482,178),('triangle',1417,174),('diamond',420,123)],62:[('circle',139,312)]}
N={60:0}
for p,hs in H.items():
    q=[r for r in R0 if r['page']==p and 56<=r['alpha']<=87]; x0=int(min(r['x'] for r in q)-40);y0=int(min(r['y'] for r in q)-50);x1=int(max(r['x'] for r in q)+40); s=1500/(x1-x0)
    im=(np.array(Image.open(f'b/h{p}.png').convert('L'))<TH).astype(float); co,ma,fi=fin.PAGES[p]; ys,xs,*_=fin.frame(im,p,co); c=fin.fitted(im>0,ys,xs,co)
    for k,hx,hy in hs:
        x,y=x0+hx/s,y0+hy/s; X,Y=int(x)-60,int(y)-60; sc=fin.ncc(np.pad(im[Y:Y+120,X:X+120],60),T[k])[60:-60,60:-60]; w=sc[51:70,51:70]; i=np.unravel_index(w.argmax(),w.shape); yy,xx=Y+51+i[0],X+51+i[1]; d=3.3 if k=='triangle' else 0
        a,v=fin.value(c,xx,yy+d); cfg=fin.NAMES[fi][k]
        R=[r for r in R if not(r['page']==p and r['config']==cfg and abs(r['alpha']-a)<.35)]
        R.append(dict(page=p,coef=co,mach=ma,shape=k,config=cfg,score=round(float(w.max()),2),margin=0,x=float(xx),y=float(yy+d),alpha=float(a),value=float(v),hinted=True)); print(p,cfg,'%.2f %.4f score %.2f'%(a,v,w.max()),'moved',i[0]-9,i[1]-9)
# what was found by the angle of the twin but does not lie on the curve
out=[r for r in R if not(r.get('guided') and (r['score']<.36 or (r['page'],r['config'])==(120,'B1V2') and r['alpha']<63) and r['score']<.5 or r['page']==102 and r['config']=='B1V2' and abs(r['value']-7.53)<.02)]
json.dump(out,open(f,'w')); print(len(R),len(out))
