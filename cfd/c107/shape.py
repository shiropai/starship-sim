"""F, TM X-2611 fig. 9 configuration without the dorsal fin: writes a gmsh (OpenCASCADE) model of the half body y >= 0.
Lengths in body lengths, x aft from the nose, y right, z up from the flat belly. usage: shape.py ELEVON_DEG OUT.geo [EDGE_INSET]
EDGE_INSET moves the leading edge inward (body lengths) for the planform-area sensitivity; the elevon stays"""
import math,os,sys
import numpy as np
delta,out=float(sys.argv[1]),sys.argv[2]
inset=float(sys.argv[3]) if len(sys.argv)>3 else 0.0
inward=lambda x: inset*min(1.0,x/.118)
T=lambda a: math.tan(math.radians(a))
G=['SetFactory("OpenCASCADE");']
np_=0;nl=0;nw=0;nv=0
def P(p):
    global np_; np_+=1; G.append('p%d=newp;Point(p%d)={%.8f,%.8f,%.8f};'%(np_,np_,*p)); return 'p%d'%np_
def line(a,b):
    global nl; nl+=1; G.append('l%d=newl;Line(l%d)={%s,%s};'%(nl,nl,a,b)); return 'l%d'%nl
def spline(ps):
    global nl; nl+=1; G.append('l%d=newl;Spline(l%d)={%s};'%(nl,nl,','.join(ps))); return 'l%d'%nl
def wire(ls):
    global nw; nw+=1; G.append('w%d=newll;Wire(w%d)={%s};'%(nw,nw,','.join(ls))); return 'w%d'%nw
def loft(ws):
    global nv; nv+=1; G.append('v%d=newv;Ruled ThruSections(v%d)={%s};'%(nv,nv,','.join(ws))); return 'v%d'%nv
arc=lambda cy,cz,r,a0,a1,n: [(cy+r*math.cos(math.radians(a)),cz+r*math.sin(math.radians(a))) for a in np.linspace(a0,a1,n)]
# --- body: x, belly z, widest half width, corner radius, shoulder (y,z), crest z. Read on fig. 2 (PDF p. 15), 11030 px per length
B=[(.010,.0418,.0100,.0100,None,.0618),
   (.030,.0383,.0222,.0095,(.0170,.0625),.0740),
   (.059,.0337,.0334,.0095,(.0252,.0694),.0851),(.118,.0270,.0485,.0095,(.0334,.0820),.1031),(.176,.0203,.0628,.0095,(.0447,.0852),.1147),
   (.235,.0134,.0733,.0095,(.0515,.0888),.1229),(.294,.0075,.0829,.0095,(.0560,.0925),.1289),(.353,.0021,.0909,.0095,(.0615,.0956),.1346),
   (.412,.0000,.0985,.0095,(.0655,.0956),.1383),(.471,.0000,.1077,.0095,(.0670,.0970),.1398),(.540,.0000,.1172,.0095,(.0680,.0970),.1398),(.620,.0000,.1050,.0095,(.0690,.0960),.1398),(.823,.0000,.0950,.0095,(.0690,.0960),.1398),
   (.882,.0000,.0920,.0095,(.0685,.0900),.1378),(.934,.0000,.0900,None,(.0670,.0810),.1270),(1.0,.0089,.0785,None,(.0720,.0600),.1100)]
def body_section(x,zb,w,rc,sh,zt):
    if sh is None:                      # sphere-like first section
        cz=(zb+zt)/2; low=arc(0,cz,w,-75,0,6); side=arc(0,cz,w,0,30,2); top=arc(0,cz,w,30,90,8); a=(low[0][0],)
        first=low[0]
    else:
        if rc: low=arc(w-rc,zb+rc,rc,-90,0,6)
        else: low=[(w,zb),(w,zb+.012)]
        side=[low[-1],sh]; r=(sh[0]**2+(zt-sh[1])**2)/(2*(zt-sh[1])); cz=zt-r
        a0=math.degrees(math.atan2(sh[1]-cz,sh[0])); top=arc(0,cz,r,a0,90,8); first=low[0]
    c0=P((x,0,zb)); c1=P((x,0,zt))
    pl=[P((x,*q)) for q in low]; ps=P((x,*side[-1])); pt=[ps]+[P((x,*q)) for q in top[1:-1]]+[c1]
    return wire([line(c0,pl[0]),spline(pl) if len(pl)>2 else line(*pl),line(pl[-1],ps),spline(pt),line(c1,c0)])
B=[(b[0],b[1],b[2]-(inward(b[0]) if b[0]<=.54 else 0),*b[3:]) for b in B]
# one loft over all sections: between x .882 (corner radius .0095) and x .934 (square corner) the corner fades linearly.
# Fig. 2 has no section in between, so the linear fade is an assumption (ruling 55, addition 7)
bodies=[loft([body_section(*b) for b in B])]
nv+=1; G.append('v%d=newv;Sphere(v%d)={.010,0,.0518,.010};'%(nv,nv)); ball='v%d'%nv
# --- wing: planform traced on fig. 1, tip edge at 5 deg from the corner x .919 to half span .2665 at the trailing edge
X,Y=np.loadtxt(os.path.join(os.path.dirname(os.path.abspath(__file__)),'planform_edge.csv'),delimiter=',',skiprows=2).T
Y=Y-np.array([inward(x) for x in X]); TIP=.2665-inset
XC=.919; YC=float(np.interp(XC,X,Y)); XT=1+(TIP-.0785)*T(31)
def edge(x): return float(np.interp(x,X,Y)) if x<=XC else YC+(x-XC)*(TIP-YC)/(XT-XC)
thick=lambda y: max(.0106,.0177-.0474*(max(y,.09)-.144)) if y>.09 else .0177+.0474*.054
# the wing starts at x .540, where the body is widest: there its edge is the body's own outline, half width and corner radius
# (the wing's own rule gives the same radius there, thick(.1172)/2 = .0095), and it comes out behind it as the body turns inward
START=.54; BODY_W,BODY_R=[b[2:4] for b in B if b[0]==START][0]
def wing_section(x):
    w,t=(BODY_W,2*BODY_R) if x==START else (edge(x),thick(edge(x))); r=t/2
    a=arc(w-r,r,r,-90,90,9); c0=P((x,0,0)); c1=P((x,0,thick(0))); m=P((x,.09,thick(0)))
    pa=[P((x,*q)) for q in a]
    return wire([line(c0,pa[0]),spline(pa),line(pa[-1],m),line(m,c1),line(c1,c0)])
xs=[START,.555,.58,.61,.64,.67,.70,.74,.80,.86,XC,.98,1.05,XT]
wing=loft([wing_section(x) for x in xs])
# hinge line: x .934 at y .090, swept 31 deg; everything of the wing behind it is replaced by the elevon and the fixed tip
xh=lambda y: .934+(y-.090)*T(31)
def prism(poly,z0,h):
    global nv,nl
    ps=[P((*q,z0)) for q in poly]; ls=[line(ps[i],ps[(i+1)%len(ps)]) for i in range(len(ps))]; w=wire(ls)
    ws2=[P((*q,z0+h)) for q in poly]; l2=[line(ws2[i],ws2[(i+1)%len(ws2)]) for i in range(len(ws2))]
    return loft([w,wire(l2)])
cut=prism([(xh(-.01),-.01),(xh(.4),.4),(1.6,.4),(1.6,-.01)],-.1,.3)
nv+=1; G.append('v%d=newv;BooleanDifference(v%d)={Volume{%s};Delete;}{Volume{%s};Delete;};'%(nv,nv,wing,cut)); wing='v%d'%nv
TE=.003
def end_quad(y0,xte,yte,d):
    """wedge at one end: hinge bottom, trailing edge bottom and top, hinge top. The turn keeps the end in its own vertical plane."""
    c,s=math.cos(math.radians(d)),math.sin(math.radians(d)); h=(xh(y0),y0)
    perp=lambda dx,dy: dx*math.cos(math.radians(31))-dy*math.sin(math.radians(31))
    dx,dy=xte-h[0],yte-h[1]; q=perp(dx,dy)
    lo=(h[0]+c*dx,h[1]+c*dy,-s*q); up=(lo[0],lo[1],lo[2]+TE)
    p=[P((*h,0)),P(lo),P(up),P((*h,thick(y0)))]
    return wire([line(p[0],p[1]),line(p[1],p[2]),line(p[2],p[3]),line(p[3],p[0])])
te=lambda y: 1+(y-.0785)*T(31)
elevon=loft([end_quad(.090,1.0,.0785,delta),end_quad(.233,te(.233),.233,delta)])
yh=[y for y in np.linspace(.24,.27,3001) if edge(xh(y))>=y][-1]
tip=loft([end_quad(.233,te(.233),.233,0),end_quad(yh,XT,TIP,0)])
# --- tip fin, fig. 1: leading edge 42 deg, trailing edge 15 deg, height .173, tip chord .060 ending at x 1.153, cant 15 deg
def fin_quad(z):
    dz=.173-z; x0,x1=1.153-.060-dz/T(42),1.153-dz*T(15); o=z*T(15); t=.008
    ye=lambda x: edge(min(x,XT))-.0022+o
    p=[P((x0,ye(x0)-t,z)),P((x1,ye(x1)-t*.5,z)),P((x1,ye(x1),z)),P((x0,ye(x0),z))]
    return wire([line(p[i],p[(i+1)%4]) for i in range(4)])
fin=loft([fin_quad(.0015),fin_quad(.173)])
parts=bodies+[ball,wing,elevon,tip,fin]
G.append('BooleanUnion(1000)={Volume{%s};Delete;}{Volume{%s};Delete;};'%(parts[0],','.join(parts[1:])))
open(out,'w').write('\n'.join(G)+'\n'); te_=lambda y: 1.0 if y<.0785 else 1+(y-.0785)*T(31)
q=np.linspace(0,TIP,20001); le=np.where(q<YC,np.interp(q,np.r_[0,Y],np.r_[0,X]),XC+(q-YC)*(XT-XC)/(TIP-YC))
print('planform area %.4f'%(2*np.trapezoid(np.array([te_(y) for y in q])-le,q)),'planform corner',XC,YC,'hinge meets tip edge at y',yh,'bodies',parts)
