"""N3 = DMS-DR-1160 (NTRS 19720026221): calibration on the 1 degree / 0.1 grid of the C_N pages."""
from t3 import *
F3='../c107b/19720026221.pdf'
N={55:105,85:105,95:95}
CORN={55:((445,619),(2313,638),(423,2182),(2286,2204)),85:((411,650),(2280,647),(405,2210),(2271,2216)),95:((437,650),(2303,623),(458,2216),(2318,2183))}
B=lambda u,v:np.array([1,u,v,u*v,u*u,v*v,u*u*v,u*v*v][:NB])
NB=8
def pos(cal,u,cn): b=B(u/50-1,(4-cn)/2.75-1); return float(cal['x']@b),float(cal['y']@b)
def inv(cal,x,y):
    u,c=50.,1.
    for _ in range(15):
        p=np.array(pos(cal,u,c)); J=np.array([np.subtract(pos(cal,u+.5,c),pos(cal,u-.5,c)),np.subtract(pos(cal,u,c+.05),pos(cal,u,c-.05))/.1]).T
        d=np.linalg.solve(J,np.array([x,y])-p); u+=d[0];c+=d[1]
    return u,c
def calib(im,p):
    n=N[p]; G=[(0,4),(n,4),(0,-1.5),(n,-1.5)]; global NB; NB=4
    M=np.array([B(u/50-1,(4-c)/2.75-1) for u,c in G]); cal={'x':np.linalg.solve(M,[a for a,_ in CORN[p]]),'y':np.linalg.solve(M,[b for _,b in CORN[p]])}
    for stage,(w,nb) in enumerate(((7,4),(5,4),(5,8),(4,8),(4,8))):
        X=[];Y=[]
        for u in range(0,n+1,1):
            for c in np.arange(3.75,-1.5,-.5):   # half way between two grid rows
                x,y=pos(cal,u,c-.0); r=int(y); q=im[r-9:r+10,int(x)-14:int(x)+15].mean(0); on=np.nonzero(q>.75)[0]
                if len(on) and on[-1]-on[0]<=7 and abs((on[0]+on[-1])/2-14)<=w: X.append((u,c,int(x)-14+(on[0]+on[-1])/2+.0))
        for i in range(0,56):
            for u in np.arange(2.5,n,5):
                c=4-.1*i; x,y=pos(cal,u,c); k=int(x); q=im[int(y)-14:int(y)+15,k-6:k+7].mean(1); on=np.nonzero(q>.75)[0]
                if len(on) and on[-1]-on[0]<=7 and abs((on[0]+on[-1])/2-14)<=w: Y.append((u,c,int(y)-14+(on[0]+on[-1])/2))
        NB=nb; new={}
        for key,l in (('x',X),('y',Y)):
            A=np.array([B(u/50-1,(4-c)/2.75-1) for u,c,_ in l]); t=np.array([a for *_,a in l]); 
            for _ in range(3): k=np.linalg.lstsq(A,t,rcond=None)[0]; e=A@k-t; ok=abs(e)<3*max(e.std(),.4); A,t=A[ok],t[ok]
            new[key]=k; new['r'+key]=float(np.sqrt(np.mean((A@k-t)**2))); new['n'+key]=len(t)
        cal=new
    return cal
if __name__=='__main__':
    for p in N:
        g=cm.read_pgm(f'n3/q{p}.pgm'); im=g<140; cal=calib(im,p); print(p,{k:v for k,v in cal.items() if k[0] in 'rn'})
        z=Image.fromarray(g).convert('RGB'); D=ImageDraw.Draw(z); n=N[p]
        for u in range(0,n+1,5): D.line([pos(cal,u,4-.25*j) for j in range(23)],fill=(255,0,0))
        for i in range(12): D.line([pos(cal,u,4-.5*i) for u in range(0,n+1,5)],fill=(0,120,255))
        z.save(f'n3/c{p}.png')
    z=Image.new('RGB',(1650,1500),'white')
    for k,p in enumerate(N):
        a=Image.open(f'n3/c{p}.png'); z.paste(a.crop((390,590,940,1090)),(550*k,0)); z.paste(a.crop((1800,1740,2350,2240)),(550*k,500)); z.paste(a.crop((1800,590,2350,840)),(550*k,1000)); z.paste(a.crop((390,2000,940,2250)),(550*k,1250))
    z.save('n3/t1.png')
