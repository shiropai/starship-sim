from o1 import *
from n3read import outline
L=lambda t:[float(v) for v in t.split()]
W={.6:(L('27.5 28.6 30.7 34.8 38.9 42.7 46.8 50.9 54.9 57'),L('22 22.4 23.5 25.1 26.6 28 29.3 30.6 32 32.6')),
.9:(L('27.7 28.8 31 35 39 43.2'),L('28 28.4 29.6 31.7 34 36')),1.5:(L('28.1 29.3 31.4 35.5 39.6 43.8 47.8 51.8 55.5 57.5'),L('30 30.6 32.8 35.3 37.5 39.6 41 42 35 34.7')),
2.0:(L('26.9 28.3 30.4 34.5 38.7 42.8 46.8 50.9 54.9 57'),L('24.7 25.3 27.7 31.5 34.8 37.3 39 40.5 41.6 42.2'))}
B={.6:(L('26.8 30.1 34.2 38.3 42.3 46.3 50.4 54.4 57.4'),L('2.6 3.1 4 5.1 5.7 6.3 8.2 9.6 10.2')),.9:(L('26.6 29.9 34 38.1 42.2 46.3 50.3 54.4 57.4'),L('2.8 3.7 5.2 6 7.4 8.9 10.3 11.9 13')),
1.5:(L('26.5 30 34.1 38.2 42.2 46.2 50.2 54.3 57.4'),L('4.7 5.8 7 8.6 9.7 11 12.3 13.4 14.2')),2.0:(L('26.5 30 34 38.1 42.2 46.2 50.2 54.2 57.3'),L('4.8 5.7 6.9 8 9.2 10.2 11.3 12.3 13'))}
SZ={'circle':16,'square':16,'diamond':17,'tri':14}
def grid(c,shape,w):
    m=np.zeros(shape,bool)
    for i in range(25):
        (x0,y0),(x1,y1)=px(c,2.5*i,0),px(c,2.5*i,50)
        for y in range(int(y1),int(y0)): x=x0+(x1-x0)*(y-y0)/(y1-y0); m[y,int(round(x))-w:int(round(x))+w+1]=True
    for i in range(11):
        (x0,y0),(x1,y1)=px(c,0,5*i),px(c,60,5*i)
        for x in range(int(x0),int(x1)): y=y0+(y1-y0)*(x-x0)/(x1-x0); m[int(round(y))-w:int(round(y))+w+1,x]=True
    return m
def smap(im,mask,box,kind,s):
    r0,r1,c0,c1=box; e,_=outline(kind,s); e=np.array(sorted({(x+i,y+j) for x,y in e for i in range(-2,3) for j in range(-2,3)})); a=(im&~mask).astype(np.float32); w=(~mask).astype(np.float32); t=np.zeros((r1-r0,c1-c0),np.float32); v=t.copy()
    for dx,dy in e:
        t+=a[r0+dy:r1+dy,c0+dx:c1+dx]; v+=w[r0+dy:r1+dy,c0+dx:c1+dx]
    d=np.zeros_like(t)   # the dot printed in the middle of every symbol
    for dx in (-1,0,1):
        for dy in (-1,0,1): d+=im[r0+dy:r1+dy,c0+dx:c1+dx]
    return t/np.maximum(v,.6*len(e))+.25*d/9
def read(im,mask,c,kind,a,v,wx,wy,s):
    x,y=px(c,a,v); x,y=int(round(x)),int(round(y)); M=smap(im,mask,(y-wy,y+wy+1,x-wx,x+wx+1),kind,s); m=M.max(); q=np.argwhere(M>=m-.004); r,k=q.mean(0); return x-wx+k,y-wy+r,float(m)
if __name__=='__main__':
    res=[];tiles=[]
    for p in FR:
        m=M[p]
        if m not in W: continue
        g,im,c=cal_(p); mask=grid(c,im.shape,3); mask2=grid(c,im.shape,5); names=('W1','W2','W3') if p<50 else ('W5','W2','W4')
        jobs=[(n,k,a,v) for n,k in zip(names,('circle','square','diamond')) for a,v in zip(*W[m])]+[('body','tri',a,v) for a,v in zip(*B[m])]
        for n,k,a,v in jobs:
            wy=45 if k!='tri' else 30
            x,y,s=read(im,mask,c,k,a,v,22,wy,SZ[k]); al,cn=data(c,x,y); x2,y2,s2=read(im,mask2,c,k,al,cn,6,9,SZ[k]-1); a2,c2=data(c,x2,y2)
            res.append(dict(page=p,mach=m,case=n,kind=k,alpha=round(float(al),2),CN=round(float(cn),3),px=[round(float(x),1),round(float(y),1)],score=round(s,2),second=[round(float(a2),2),round(float(c2),3)]))
        z=Image.fromarray(g).convert('RGB'); z=Image.blend(z,Image.new('RGB',z.size,'white'),.4); b0=px(c,26,50 if m!=.6 else 36); b1=px(c,59,0); z=z.crop((int(b0[0]),int(b0[1]),int(b1[0]),int(b1[1]))); D=ImageDraw.Draw(z)
        for d in res:
            if d['page']==p: X=d['px'][0]-int(b0[0]);Y=d['px'][1]-int(b0[1]); col=dict(circle=(255,0,0),square=(0,140,0),diamond=(0,0,255),tri=(200,0,200))[d['kind']]; D.line([X-9,Y,X+9,Y],fill=col,width=2);D.line([X,Y-9,X,Y+9],fill=col,width=2)
        tiles.append((p,z)); z.save(f'o/v{p}.png')
        for n in names+('body',): print(p,m,n,' '.join(f"{d['alpha']}:{d['CN']:.2f}/{d['second'][1]:.2f}({d['score']})" for d in res if d['page']==p and d['case']==n))
    json.dump(res,open('o.json','w'))
    for m in W:
        for n in ('W2','body'):
            a=[[d for d in res if d['mach']==m and d['case']==n and (d['page']<50)==f] for f in (True,False)]; e=[y['CN']-x['CN'] for x,y in zip(*a)]; print('drawn twice',m,n,np.round(e,2),'rms',round(float(np.sqrt(np.mean(np.square(e)))),3))
