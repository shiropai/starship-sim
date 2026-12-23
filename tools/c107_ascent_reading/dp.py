"""Sets P (ARL-TR-3169 figs. 18 to 20) and Q (NASA TN D-1956 fig. 9a and b): circles read twice from starts by eye."""
import os, sys, json
W=os.environ['C107_WORK']; sys.path.insert(0,W+'/repo/tools')
import numpy as np
from PIL import Image
from c107_digitize_common import DARK_BELOW
def load(f): return np.array(Image.open(f).convert('L'))<DARK_BELOW
def ticks(im,x0,x1,guess,half=8):
    return [float(np.average(np.arange(int(g)-half,int(g)+half+1),weights=im[int(g)-half:int(g)+half+1,x0:x1].sum(1)**4+1e-9)) for g in guess]
def ring(im,x,y,r,half=6):
    """Centre of the open circle of radius r that has most ink on its rim and least inside, on a half-pixel grid."""
    t=np.linspace(0,2*np.pi,72,endpoint=False); best=[]
    for dy in np.arange(-half,half+.1,.5):
        for dx in np.arange(-half,half+.1,.5):
            for rr in (r-1,r-.5,r,r+.5,r+1):
                on=im[np.round(y+dy+rr*np.sin(t)).astype(int),np.round(x+dx+rr*np.cos(t)).astype(int)].mean()
                off=im[np.round(y+dy+.6*rr*np.sin(t)).astype(int),np.round(x+dx+.6*rr*np.cos(t)).astype(int)].mean()
                best.append((on-.5*off,x+dx,y+dy))
    top=max(b[0] for b in best); near=[b for b in best if b[0]>top-.03]
    return top,float(np.mean([b[1] for b in near])),float(np.mean([b[2] for b in near]))
D={'f-000':(5,300,(21,246,471,697),(-20,-15,-10,-5),[('F',517.5,119),('F',523.5,245),('M',720,325),('M',721.5,359),('M',723,382),('M',723,428.5),('R',922.5,336),('R',919,359),('R',919,370),('R',919,382)]),
 'f-001':(7,412,(32,278,522,767),(-50,-40,-30,-20),[('F',994,405),('F',997,409),('M',1315,435),('M',1317,457),('M',1318,458),('R',1633,459),('R',1633,489),('R',1635,490),('R',1633,534),('R',1633,570)]),
 'f-002':(9,300,(21,201,381),(-100,-80,-60),[('F',790,269),('F',790,273),('M',1030,237),('M',1030,239),('M',1030,374),('R',1225,404),('R',1225,408)])}
out=[]; two=[]
from PIL import ImageDraw
for f,(length,_,ys,vals,pts) in D.items():
    im=load(f'{W}/dig/p/{f}.png'); r=18 if f=='f-001' else 13
    ax=int(np.argmax(im[ys[0]:ys[-1],:900].sum(0))); t=ticks(im,ax-25,ax-6,ys); k=np.polyfit(t,vals,1); print(f,'axis',ax,'residual',np.abs(np.polyval(k,t)-vals).max().round(3))
    pic=Image.open(f'{W}/dig/p/{f}.png').convert('RGB'); d=ImageDraw.Draw(pic)
    for c,x,y in pts:
        a=ring(im,x,y,r,4); b=ring(im,x+1.5,y-1.5,r,5); v,w=np.polyval(k,a[2]),np.polyval(k,b[2]); two.append((v-w)); d.ellipse([a[1]-3,a[2]-3,a[1]+3,a[2]+3],fill='red')
        half=abs(k[0])*r/2; out.append(dict(set='P',source='ARL-TR-3169',figure={5:'18',7:'19',9:'20'}[length],length=length,centre=c,mach=2.5,value=round(float(v),2),reading=round(float(max(half,abs(v-w)/2**.5)),2))); print('  ',length,c,round(float(v),2),round(float(w),2),'score',round(a[0],2),'half symbol',round(half,2))
    pic.save(f'{W}/dig/p/chk_{f}.png')
for who,c,m,v in json.load(open(W+'/dig/p/f8.json')): out.append(dict(set='P',source='ARL-TR-4929',figure='8 '+who,length=7,centre=c,mach=round(m,3),value=round(v/2,2),reading=round((2.1 if c=='M' else 1.2)/2*10/21.473/2,2)))
json.dump(out,open(W+'/dig/p/p_points.json','w'))
f7=[p for p in out if p['length']==7]
for c in 'FMR': print(c,'3169',sorted(p['value'] for p in f7 if p['source']=='ARL-TR-3169' and p['centre']==c),'4929 halved',sorted((p['value'],p['mach']) for p in f7 if p['source']=='ARL-TR-4929' and p['centre']==c and p['mach']>2.3))
im=load(W+'/dig/p/q9-000.png'); ox,oy=550,980
Q={.7:(347,(922,941,968,1003)),.8:(392,(870,881,921)),.9:(435,(826,839,884,915)),1.0:(479,(732,822,835,873)),1.1:(525,(758,789,815,871)),1.2:(567,(752,785,823)),1.5:(696,(879,917)),2.2:(1004,(879,938)),2.5:(1137,(940,1026,1066)),2.87:(1300,(862,1040))}
def grid(x):
    """Rows of the lines 0, .2, .4 beside a column x, free of symbols."""
    rows=[]
    for g in (1102,925,748):
        best=max(range(-12,13),key=lambda d:im[oy+g+d,ox+x-24:ox+x+24].mean()+im[oy+g+d+1,ox+x-24:ox+x+24].mean()); rows.append(g+best+.5)
    return rows
xs=np.array([80,170,260,610,740,830,950,1050,1200,1240]); lines=np.array([grid(x) for x in xs]); fits=[np.polyfit(xs,lines[:,i],1) for i in range(3)]
print('grid residual',[float(np.abs(np.polyval(f,xs)-lines[:,i]).max().round(2)) for i,f in enumerate(fits)])
q=[]; pic=Image.open(W+'/dig/p/q9-000.png').convert('RGB'); d=ImageDraw.Draw(pic)
for m,(x,ys) in Q.items():
    k=np.polyfit([np.polyval(f,x) for f in fits],(0,.2,.4),1)
    for y in ys:
        a=ring(im,ox+x,oy+y,15.5,3); b=ring(im,ox+x+1.5,oy+y-1.5,15.5,4); v,w=np.polyval(k,a[2]-oy),np.polyval(k,b[2]-oy); d.ellipse([a[1]-3,a[2]-3,a[1]+3,a[2]+3],fill='red')
        q.append(dict(set='Q',figure='9a',shape='basic',mach=m,value=round(float(v),4),reading=round(float(max(abs(k[0])*7.75,abs(v-w)/2**.5)),4))); print(m,round(float(v),3),round(float(w),3),round(a[0],2))
pic.crop((550,1600,1950,2150)).save(W+'/dig/p/chk_q.png')
s=[dict(set='S',figure=f,axis=ax,centre='max q',mach=m,alpha=al,value=v,reading=e) for f,ax,m,e,pts in (('5d','pitch',1.2,.08,((1.65,1.46),(1.65,1.22),(1.65,1.05),(2.1,5.12),(2.1,4.73),(2.1,4.65),(2.65,1.06),(2.65,.65),(2.65,.56))),('9a','yaw',.3,.09,((4.2,2.47),)),('9b','yaw',.6,.09,((2.2,2.42),(2.2,2.36),(2.2,2.31)))) for al,v in pts]
json.dump(out+q+s,open(W+'/dig/p/all.json','w')); print(len(out),len(q),len(s))
