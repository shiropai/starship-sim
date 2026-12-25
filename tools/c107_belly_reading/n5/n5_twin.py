"""Second pass: rejects shapes on grid crossings, moves the triangle to its data point, looks for a missing symbol at the angle of its twin."""
import json,sys; import numpy as np; from PIL import Image
sys.path.insert(0,'b'); import fin
TH,src,dst=int(sys.argv[1]),sys.argv[2],sys.argv[3]; G=json.load(open(src)); T=np.load('b/tmpl.npz'); D=3.3
SHAPE={'B1':'circle','B1S1':'triangle','B1V2':'triangle','B1S1V1':'diamond','B1S1V2':'diamond'}
R=[r for r in G if r['config'] in SHAPE]; keep=[]; CAL={}; IM={}
for p in sorted({r['page'] for r in R}):
    im=(np.array(Image.open(f'b/h{p}.png').convert('L'))<TH).astype(float); IM[p]=im; coef=fin.PAGES[p][0]; ys,xs,*_=fin.frame(im,p,coef); CAL[p]=fin.fitted(im>0,ys,xs,coef),ys,xs
for r in R:
    c,ys,xs=CAL[r['page']]
    if r['shape']=='triangle': r['y']+=D
    a,v=fin.value(c,r['x'],r['y']); r['alpha'],r['value']=float(a),float(v); step=.5 if r['coef']=='CN' else .1
    if r['shape']=='triangle' and r['score']<.62 and abs((r['value']-(.0145 if r['coef']=='CN' else .0033)*-1)/step-round(r['value']/step))*step<(.03 if r['coef']=='CN' else .015): continue
    keep.append(r)
R=keep; added=[]
for r in list(R):
    p=r['page']; q=p+20 if r['coef']=='CN' else p-20
    if r['score']<.6 or any(s['page']==q and s['config']==r['config'] and abs(s['alpha']-r['alpha'])<.25 for s in R): continue
    near=sorted([s for s in R if s['page']==q and s['config']==r['config'] and s['score']>.6],key=lambda s:abs(s['alpha']-r['alpha']))[:2]
    if len(near)<2: continue
    near.sort(key=lambda s:s['alpha']); (a,b)=near; c,ys,xs=CAL[q]; guess=a['y']+(b['y']-a['y'])*(r['alpha']-a['alpha'])/(b['alpha']-a['alpha'])
    x=np.interp(r['alpha'],[a['alpha'],b['alpha']],[a['x'],b['x']]) if a['alpha']<=r['alpha']<=b['alpha'] else a['x']+(b['x']-a['x'])*(r['alpha']-a['alpha'])/(b['alpha']-a['alpha'])
    d=D if r['shape']=='triangle' else 0; X0,Y0=int(x)-60,int(guess-d)-110; sub=IM[q][Y0:Y0+220,X0:X0+120]; s=fin.ncc(np.pad(sub,60),T[r['shape']])[60:-60,60:-60]
    w=s[:,54:67]; i=np.unravel_index(w.argmax(),w.shape); yy,xx=Y0+i[0],X0+54+i[1]; al,v=fin.value(c,xx,yy+d)
    new=dict(page=q,coef=fin.PAGES[q][0],mach=r['mach'],shape=r['shape'],config=r['config'],score=round(float(w.max()),2),margin=0,x=float(xx),y=float(yy+d),alpha=float(al),value=float(v),guided=True); added.append(new)
    print(q,r['config'],'at %.2f'%r['alpha'],'found %.2f %.4f score %.2f'%(al,v,w.max()),'neighbours',[(round(n['alpha'],1),round(n['value'],3)) for n in near])
R+=added; json.dump(R,open(dst,'w'))
