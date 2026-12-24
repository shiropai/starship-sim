from n1 import *
def rect(im,cal,x0,x1,y0,y1,W,H):
    """rectified crop: x to the right, y up"""
    a=np.array(cal['coef']); a=a if a.shape[0]==2 else a.T; inv=np.linalg.inv(a[:,:2])
    X,Y=np.meshgrid(np.linspace(x0,x1,W),np.linspace(y1,y0,H))
    q=np.einsum('ij,jkl->ikl',inv,np.stack([X-a[0,2],Y-a[1,2]]))
    c=np.clip(np.rint(q[0]).astype(int),0,im.shape[1]-1); r=np.clip(np.rint(q[1]).astype(int),0,im.shape[0]-1)
    return np.where(im[r,c],0,255).astype(np.uint8)
def sheet(p,x0,x1,y0,y1,out,W=1900,H=900,stepx=2,stepy=.1,title=''):
    k,g,im,cal=setup(p)
    z=Image.fromarray(rect(im,cal,x0,x1,y0,y1,W,H)).convert('RGB'); d=ImageDraw.Draw(z)
    y=np.ceil(y0/stepy)*stepy
    while y<=y1+1e-9:
        r=(y1-y)/(y1-y0)*(H-1); d.line([0,r,W,r],fill=(150,190,255)); d.text((2,r-11),f'{y:.2f}',fill=(200,0,0)); d.text((W//2,r-11),f'{y:.2f}',fill=(200,0,0)); y+=stepy
    d.text((W-200,4),title or str(p),fill=(200,0,0)); z.save(out)
if __name__=='__main__':
    for p,(a,b) in {293:(1.7,2.8),295:(1.7,3.2),299:(2.1,3.5),301:(2.1,3.7),302:(2.1,3.7),303:(2.1,3.7),304:(2.1,3.7),305:(2.1,3.9)}.items():
        sheet(p,56,88,a,b,f's{p}.png',H=800)
