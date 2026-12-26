"""Surface pressure of a 15 deg cone at Mach 6 against the Taylor-Maccoll solution (integrated here)."""
import csv,math
g=1.4;M=6.0;thc=math.radians(15)
def solve(b):
    n=M*math.sin(b); d=math.atan(2/math.tan(b)*(n*n-1)/(M*M*(g+math.cos(2*b))+2))
    n2=math.sqrt((1+.2*n*n)/(g*n*n-.2)); M2=n2/math.sin(b-d)
    V=(2/(.4*M2*M2)+1)**-.5; vr=V*math.cos(b-d); vt=-V*math.sin(b-d)
    f=lambda t,r,v:(v,(v*v*r-.2*(1-r*r-v*v)*(2*r+v/math.tan(t)))/(.2*(1-r*r-v*v)-v*v))
    t=b;h=-1e-5
    while vt<0:
        k1=f(t,vr,vt);k2=f(t+h/2,vr+h/2*k1[0],vt+h/2*k1[1]); vr+=h*k2[0]; vt+=h*k2[1]; t+=h
    pt=((1.2*n*n)/(1+.2*n*n))**3.5*(6/(7*n*n-1))**2.5
    p0=(1+.2*M*M)**3.5*pt; Mc=math.sqrt(5*(1/(1-vr*vr)-1)); return t,p0/(1+.2*Mc*Mc)**3.5
lo,hi=thc+.001,math.radians(40)
for _ in range(50):
    m=(lo+hi)/2
    if solve(m)[0]<thc: lo=m
    else: hi=m
p=solve(m)[1]; cp=(p-1)/(.7*M*M); print('shock %.3f deg p/pinf %.4f Cp %.5f'%(math.degrees(m),p,cp))
import sys
if len(sys.argv)>1:
    v=[]
    for r in csv.DictReader(open(sys.argv[1])):
        x=float(r['x']); d,a,b,c,e=(float(r[k]) for k in('Density','Momentum_x','Momentum_y','Momentum_z','Energy'))
        if .5<x<.95: v.append((.4*(e-(a*a+b*b+c*c)/2/d)/1000-1)/(.7*M*M))
    m=sum(v)/len(v); print('SU2 Cp mean %.5f (%+.2f %%) spread %.2f..%.2f %%'%(m,100*(m/cp-1),100*(min(v)/cp-1),100*(max(v)/cp-1)),'PASS' if abs(m/cp-1)<.02 else 'FAIL')
