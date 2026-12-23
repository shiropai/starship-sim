exec(open('dk.py').read().split('def pk')[0])
CPR={18:436,21:449,24:696,27:547,30:526,37:572,40:470,43:526,46:550,49:529}   # row of CP=9
CPN={p:4 for p in P}; CPN[24]=5
C0={18:(940,942),21:(958,956),24:(994,None),27:(916,919),30:(982,None),37:(951,964),40:(1003,1003),43:(1009,1014),46:(946,950),49:(934,931)}
CN25={18:1666,21:1672,24:1898,27:1768,30:1750,37:1797,40:1688,43:1754,46:1769,49:1750}
from PIL import Image,ImageDraw
rows=[];res={}
from c107_digitize_common import cm
def inv(cal,a,y):
    lo,hi=0.,3000.
    for _ in range(50):
        mid=(lo+hi)/2
        if cm.to_data(cal['coef'],mid,y)[0]<a: lo=mid
        else: hi=mid
    return lo
for p,(mach,fig,(lx,ly),(rx,ry),names,cp,cn) in P.items():
    im=load(S+'c107d',SRC,p)<DARK_BELOW
    c1,c2=C0[p]
    if c2 is None: c2={24:978,30:970}[p]
    w=65.5 if p==24 else 66.9
    A=[(c1+w*i,2.5*i) for i in range(1,8)]; B=[(c2+(w-.2)*i,2.5*i) for i in range(1,8)]
    ra=[(CPR[p]+78.5*i,9-i) for i in range(CPN[p])]
    rb=[(CN25[p]-78.6*i,2.5*(i+1)) for i in range(3)]
    ca=calibrate(im,A,ra,int(ra[1][0]+40),int(c1+100)); cb=calibrate(im,B,rb,int(rb[1][0]+40),int(c2+100))
    res[p]=(ca,cb); print(p,'CP resid',ca['residual'].round(3),'scale',ca['scale'].round(1),'CN',cb['residual'].round(3),cb['scale'].round(1))
    from_cp={}
    canvas=Image.fromarray(np.where(im,0,255).astype('uint8')).convert('RGB'); D=ImageDraw.Draw(canvas)
    for item,cal,(x0,y0),ms in (('CP',ca,(lx,ly),cp),('CN',cb,(rx-(510 if p in(18,21) else 520),ry),cn)):
        for kind,txt in ms.items():
            for n,t in enumerate(txt.split()):
                x,y=map(float,t.split(',')); x,y=x0+x/2,y0+y/2
                if item=='CN':
                    a=from_cp[kind,n]; k=cal['coef']; x=np.linalg.solve([[k[0][0],k[0][1]],[k[1][0],k[1][1]]],[a-k[0][2],0])[0] if False else inv(cal,a,y)
                size={'circle':13,'square':13,'diamond':13.5,'triangle':(13,20)}[kind]
                big={'circle':12,'square':12,'diamond':12.5,'triangle':(12,19)}[kind]
                w=5 if item=='CP' else 3; m=read_marker(im,cal,kind,x,y,size,w); m2=read_marker(im,cal,kind,x+1,y-1,big,w+1)
                rows.append(dict(p=p,mach=mach,fig=fig,shape=names[kind],item=item,kind=kind,x=m['x'],y=m['y'],dx=m['dx'],dy=m['dy'],x2=m2['x'],y2=m2['y'],score=m['score'],px=m['px']))
                from_cp.setdefault((kind,n),m['x']); X,Y=m['px']; D.line((X-5,Y,X+5,Y),fill=(255,0,0)); D.line((X,Y-5,X,Y+5),fill=(255,0,0))
    top=canvas.crop((lx,ly,lx+510,ly+480)); bot=canvas.crop((rx,ry,rx+510,ry+480)); o=Image.new('RGB',(1020,480)); o.paste(top,(0,0)); o.paste(bot,(510,0)); o.resize((2040,960)).save(f'Ko{p}.png')
json.dump(rows,open('k_raw.json','w'))

bad=[r for r in rows if r['item']=='CN']
for r in bad: print(r['fig'],r['shape'],*(round(r[k],3) for k in('x','x2','y','y2','dy','score')))
