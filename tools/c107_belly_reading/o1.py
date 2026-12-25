"""O = NASA TM X-3309 (19760007992): C_N of body N1C1 (triangle) and with wings, alpha 27 to 58"""
from det import *
import json
FR={19:(127,360,198,279.5),23:(128,361,197,279.5),27:(132,366,198.5,280.5),31:(122,356,192,274.5),35:(140,373,189,271.5),59:(131,365,199,282),63:(140,373,199,282),67:(139,373,191,273),71:(128,363,179.5,262),75:(137,371,191,274)}
M={19:.6,23:.9,27:1.2,31:1.5,35:2.0,59:.6,63:.9,67:1.2,71:1.5,75:2.0}
def cal_(p):
    g=cm.read_pgm(f'o/p{p}.pgm'); im=g<140; x0,x1,y0,y1=[v*9.598 for v in FR[p]]
    # candidate lines: columns between two rows inside the panel, rows likewise
    row=int(y0+(y1-y0)*.12); col=int(x0+(x1-x0)*.06)
    def lines(vertical,at,half=40,th=.5):
        q=(im[at-half:at+half,:].mean(0) if vertical else im[:,at-half:at+half].mean(1)); on=np.nonzero(q>th)[0]; o=[]
        for k in on:
            if o and k-o[-1][-1]<=3:o[-1].append(k)
            else:o.append([k])
        return [(a[0]+a[-1])/2 for a in o if a[-1]-a[0]<16]
    V=[];H=[]
    for at in (.08,.16,.28,.4):
        r=int(y0+(y1-y0)*at); l=lines(True,r)
        for i in range(0,25):
            w=x0+(x1-x0)*i/24; n=[a for a in l if abs(a-w)<22]
            if n: V.append((i*2.5,r,min(n,key=lambda a:abs(a-w))))
    for at in (.02,.105,.19,.27,.4,.52,.6,.73,.85,.94):
        c=int(x0+(x1-x0)*at); l=lines(False,c)
        for i in range(0,11):
            w=y1+(y0-y1)*i/10; n=[a for a in l if abs(a-w)<22]
            if n: H.append((i*5.,c,min(n,key=lambda a:abs(a-w))))
    # x_px = a+b*alpha+c*row ; y_px = d+e*CN+f*col
    def fit(L):
        A=np.array([(1,v,o) for v,o,_ in L],float); t=np.array([a for *_,a in L])
        for _ in range(8):
            k=np.linalg.lstsq(A,t,rcond=None)[0]; e=np.abs(A@k-t); ok=e<=max(3,2.2*np.median(e)); 
            if ok.all(): break
            A,t=A[ok],t[ok]
        return k,float(np.sqrt(np.mean((A@k-t)**2))),len(t),sorted(set(A[:,1]))
    kx,rx,nx,vx=fit(V); ky,ry,ny,vy=fit(H)
    return g,im,dict(x=kx,y=ky,rx=rx,ry=ry,nx=nx,ny=ny,vx=len(vx),vy=len(vy))
def px(c,a,cn):
    y=c['y'][0]+c['y'][1]*cn; 
    for _ in range(4): x=c['x'][0]+c['x'][1]*a+c['x'][2]*y; y=c['y'][0]+c['y'][1]*cn+c['y'][2]*x
    return x,y
def data(c,x,y): return (x-c['x'][0]-c['x'][2]*y)/c['x'][1],(y-c['y'][0]-c['y'][2]*x)/c['y'][1]
if __name__=='__main__':
    tiles=[]
    for p in FR:
        g,im,c=cal_(p); print(p,{k:(np.round(v,4) if k in 'xy' else round(v,2)) for k,v in c.items()})
        z=Image.fromarray(g).convert('RGB'); D=ImageDraw.Draw(z)
        for i in range(0,25,2): D.line([px(c,2.5*i,0),px(c,2.5*i,50)],fill=(255,0,0),width=2)
        for i in range(11): D.line([px(c,0,5*i),px(c,60,5*i)],fill=(0,110,255),width=2)
        a=px(c,0,50);b=px(c,60,0); z=z.crop((int(a[0])-60,int(a[1])-60,int(b[0])+90,int(b[1])+90)); tiles.append(z.resize((z.width*2//5,z.height*2//5)))
    W=max(t.width for t in tiles);H=max(t.height for t in tiles); z=Image.new('RGB',(2*W,5*H),'white')
    for k,t in enumerate(tiles): z.paste(t,(k//5*W,k%5*H))
    z.save('o/t1.png')
