"""Where the density residual sits, by region. Needs a state run with VOLUME_OUTPUT= (COORDINATES, SOLUTION, PRIMITIVE, RESIDUAL),
OUTPUT_FILES= (RESTART, CSV) and WRT_RESTART_COMPACT= NO. usage: residual_map.py FOLDER..."""
import csv,sys,numpy as np
for n in sys.argv[1:]:
    f=open(n+'/restart.csv'); H=[c.strip().strip('"') for c in next(csv.reader(f))]; a=np.loadtxt(f,delimiter=','); g=lambda k:a[:,H.index(k)]
    x,y,z=g('x'),g('y'),g('z'); r=g('Residual_Density')**2; M=g('Mach'); p=g('Pressure'); tot=r.sum(); o=np.argsort(-r); cum=np.cumsum(r[o])/tot
    reg={'behind the base (x>1)':x>1,'x .88-1, belly side z<.02':(x>.88)&(x<=1)&(z<.02),'x .88-1, above':(x>.88)&(x<=1)&(z>=.02),'x .3-.88 belly side':(x>.3)&(x<=.88)&(z<.02),'x .3-.88 above':(x>.3)&(x<=.88)&(z>=.02),'nose x<.3':x<=.3}
    print(n,'rms log10 %.2f; nodes holding 50/90 %% of the squared residual: %d / %d of %d'%(np.log10(np.sqrt(r.mean())),np.searchsorted(cum,.5)+1,np.searchsorted(cum,.9)+1,len(r)))
    for k,m in reg.items():
        rest=np.log10(np.sqrt(r[~m].mean())); print('   %-28s %5.1f %% of squared residual, rms there %.2f'%(k,100*r[m].sum()/tot,np.log10(np.sqrt(r[m].mean()))))
    for i in o[:6]: print('     x %.3f y %.3f z %.3f  Mach %.1f  p/p0 %.3f  log res %.2f'%(x[i],y[i],z[i],M[i],p[i]/1000,np.log10(np.sqrt(r[i]))))
    keep=~reg['behind the base (x>1)']; print('   rms without the region behind the base %.2f'%np.log10(np.sqrt(r[keep].mean())),' min pressure ratio %.4f max Mach %.0f'%(p.min()/1000,M.max()))
