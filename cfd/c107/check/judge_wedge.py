import csv,math,sys
TH={'p2':9.246,'+':2.216,'-':0.390}
def press(f):
    o=[]
    for r in csv.DictReader(open(f)):
        d,mx,my,e=(float(r[k]) for k in('Density','Momentum_x','Momentum_y','Energy')); o.append((float(r['x']),.4*(e-(mx*mx+my*my)/2/d)))
    return o
def judge(f,sign):
    P=press(f); band=lambda a,b:[p for x,p in P if a<x<b]
    m=lambda v:sum(v)/len(v)
    p2=m(band(.5,.9))/1000; p3=m(band(1.3,1.7))/1000/p2
    e2,e3=p2/TH['p2']-1,p3/TH[sign]-1
    ok=abs(e2)<.02 and abs(e3)<.02
    print(f,sign,'p2 %.3f (%+.2f%%) p3/p2 %.4f (%+.2f%%)'%(p2,100*e2,p3,100*e3),'PASS' if ok else 'FAIL'); return ok
a=judge('s_wp.csv','+'),judge('s_wm.csv','-'); print('counterexample, swapped:'); b=judge('s_wp.csv','-'),judge('s_wm.csv','+')
print('CHECK', 'PASS' if all(a) and not any(b) else 'FAIL')
