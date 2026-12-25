from auto import *
import json
SIZES={'circle':14,'square':14,'tri':(16,28)}
def inverse(cal,x,y):
    a=np.array(cal['coef']); a=a if a.shape[0]==2 else a.T
    return np.linalg.solve(a[:,:2],np.array([x,y])-a[:,2])
def detect(im,box,kind,thr):
    if kind=='tri':
        S=tri_map(im,box,SIZES['tri']); 
    else: S=cm.score_map(im,box,kind,SIZES[kind])
    ys,xs=np.nonzero(S>thr); o=np.argsort(-S[ys,xs]); kept=[]
    for i in o:
        r,c=int(ys[i])+box[0],int(xs[i])+box[2]
        if all((c-a)**2+(r-b)**2>400 for a,b,_ in kept): kept.append((c,r,float(S[ys[i],xs[i]])))
    return kept
def overlay(g,cal,found,out,box,xs,ys,zoom=1.0):
    r0,r1,c0,c1=box; z=Image.fromarray(g[r0:r1,c0:c1]).convert('RGB'); d=ImageDraw.Draw(z)
    for x in xs:
        a=inverse(cal,x,ys[0]);b=inverse(cal,x,ys[-1]); d.line([a[0]-c0,a[1]-r0,b[0]-c0,b[1]-r0],fill=(255,170,170))
    for y in ys:
        a=inverse(cal,xs[0],y);b=inverse(cal,xs[-1],y); d.line([a[0]-c0,a[1]-r0,b[0]-c0,b[1]-r0],fill=(160,160,255)); d.text((3,a[1]-r0-12 if 0<a[1]-r0 else 0),f'{y:g}',fill=(0,0,255))
    col={'circle':(255,0,0),'square':(0,150,0),'tri':(0,0,255)}
    for k,l in found.items():
        for c,r,s in l:
            d.line([c-c0-8,r-r0,c-c0+8,r-r0],fill=col[k],width=3); d.line([c-c0,r-r0-8,c-c0,r-r0+8],fill=col[k],width=3)
    z.resize((int(z.width*zoom),int(z.height*zoom)),Image.LANCZOS).save(out)
