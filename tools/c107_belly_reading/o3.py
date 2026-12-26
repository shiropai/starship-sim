from o2 import *
R=json.load(open('o.json')); FIX={(75,28.3):24.3,(75,38.7):33.5,(75,42.8):36.1,(75,46.8):38.0,(75,54.8):40.2,(71,51.75):41.2,(63,35.):31.0}
C={}
for p in {d['page'] for d in R}:
    g,im,c=cal_(p); C[p]=(g,im,c,grid(c,im.shape,3),grid(c,im.shape,5))
def again(d,v,wy=8,wx=8):
    p=d['page']; g,im,c,m1,m2=C[p]; k=d['kind']; x,y,s=read(im,m1,c,k,d['alpha'],v,wx,wy,SZ[k]); al,cn=data(c,x,y); x2,y2,_=read(im,m2,c,k,al,cn,6,7,SZ[k]-1); a2,c2=data(c,x2,y2)
    return dict(d,alpha=round(float(al),2),CN=round(float(cn),3),px=[round(float(x),1),round(float(y),1)],score=round(s,2),second=[round(float(a2),2),round(float(c2),3)])
out=[];drop=[]
for d in R:
    if d['kind']=='circle':
        for (p,a),v in FIX.items():
            if d['page']==p and abs(d['alpha']-a)<.5: n=again(d,v); print('refit',p,a,d['CN'],'->',n['CN'],n['score']); d=n
    if (d['page'],d['case'])==(63,'W2') and d['alpha']<28.4: n=again(dict(d,alpha=27.6),27.5); print('refit W2',n); d=n
    (drop if d['kind']!='tri' and d['score']<1.12 else out).append(d)
print('dropped',[(d['page'],d['case'],d['alpha'],d['score']) for d in drop]); json.dump(out,open('o2.json','w'))
t=[]
for p,a,v in ((35,46.8,38.),(75,42.8,37.),(19,54.9,31.5),(31,57.5,34.5),(63,35,31.8),(35,28.3,24.8)):
    g,im,c,_,_=C[p]; x,y=map(int,px(c,a,v)); z=Image.fromarray(g[y-70:y+70,x-70:x+70]).convert('RGB').resize((420,420)); D=ImageDraw.Draw(z)
    for d in out:
        if d['page']==p:
            X=(d['px'][0]-x+70)*3;Y=(d['px'][1]-y+70)*3; col=dict(circle=(255,0,0),square=(0,170,0),diamond=(0,80,255),tri=(200,0,200))[d['kind']]
            if 0<X<420 and 0<Y<420: D.line([X-12,Y,X+12,Y],fill=col,width=3);D.line([X,Y-12,X,Y+12],fill=col,width=3)
    t.append(z)
z=Image.new('RGB',(1280,850),'white'); [z.paste(i,(k%3*427,k//3*427)) for k,i in enumerate(t)]; z.save('o/t1.png')
