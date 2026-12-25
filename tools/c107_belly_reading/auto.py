from grid import *
from c107_digitize_common import calibrate,_triangle
from PIL import Image,ImageDraw
def page(name,cols,rows,x0,dx,y0,dy,at_row=None,at_col=None,colspace=127.5,rowspace=143):
    g=cm.read_pgm(name); im=g<140
    H,W=im.shape; at_row=at_row or int(H*.62); at_col=at_col or int(W*.4)
    c=regular(peaks(im,True,at_row),colspace,cols); r=regular(peaks(im,False,at_col),rowspace,rows)
    C=[(p,x0+i*dx) for i,p in enumerate(c[2]) if p is not None]; R=[(p,y0+i*dy) for i,p in enumerate(r[2]) if p is not None]
    cal=calibrate(im,C[1:-1],R[1:-1],at_row,at_col)
    return g,im,cal,len(C),len(R)
def tri_map(im,box,size):
    r0,r1,c0,c1=box; edge,inside=_triangle(*size); a=im[r0-40:r1+40,c0-40:c1+40].astype(np.float32)
    def corr(o):
        s=np.zeros((r1-r0,c1-c0),np.float32)
        for dx,dy in zip(*o): s+=a[40+dy:40+dy+r1-r0,40+dx:40+dx+c1-c0]
        return s/len(o[0])
    return corr(edge)-.5*corr(inside)
def calibrate(im,cols,rows,at_row,at_col):
    rs=(int(min(r for r,_ in rows)),int(max(r for r,_ in rows))); cs=(int(min(c for c,_ in cols)),int(max(c for c,_ in cols)))
    def fits(vertical,items,at,span):
        out=[]
        for p,v in items:
            try: out.append((follow(im,vertical,p,at,span),v))
            except Exception: pass
        # drop lines whose slope or place disagrees with the rest
        while len(out)>4:
            vals=np.array([v for _,v in out]); mid=np.array([f[0]+f[1]*at for f,_ in out]); sl=np.array([f[1] for f,_ in out])
            e=np.abs(mid-np.polyval(np.polyfit(vals,mid,1),vals)); q=np.abs(sl-np.polyval(np.polyfit(vals,sl,1),vals))*600
            bad=int(np.argmax(e+q))
            if (e+q)[bad]<4: break
            out.pop(bad)
        return out
    V=fits(True,cols,at_row,rs); L=fits(False,rows,at_col,cs)
    px=[cm.axes_crossing(v,h) for v,_ in V for h,_ in L]
    coef,res=cm.affine(px,[(x,y) for _,x in V for _,y in L])
    return dict(coef=coef,residual=np.abs(res).max(axis=0),scale=np.array(cm.scales(coef)),n=(len(V),len(L)))
