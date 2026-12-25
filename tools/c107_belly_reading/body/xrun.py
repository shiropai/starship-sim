import sys; sys.path.insert(0,'k')
from xfit import *
C={18:([[520,611,699,791,882],[1239,1330,1419,1510,1601],[1956,2047,2138,2227,2316]],[[1615,1546,1486,1463,1463],[1630,1577,1524,1500,1493],[1637,1580,1531,1505,1500]],[[867,864,864,879,902],[879,879,902,884,897],[894,910,943,920,905]]),
19:([[490,580,668,760,850],[1201,1293,1383,1475,1565],[1920,2010,2100,2192,2283]],[[1415,1325,1250,1200,1190],[1420,1340,1260,1210,1200],[1425,1345,1270,1225,1215]],[[715,745,765,780,800],[710,715,745,770,785],[720,745,770,790,800]])}
if __name__=='__main__':
    for p,(X,N,M) in C.items():
        im=np.array(Image.open(f'k/XR{p}.png').convert('L'))<128
        cells=[list(zip(X[k],N[k]))+list(zip(X[k],M[k])) for k in range(3)]; F=[]
        for row in cells:
            fr=[]
            for x,y in row:
                b=column(im,x,y,KINDS,62); fr.append((b[1],b[2])); print(p,x,y,b[1],{k:(v,round(b[3][k],2)) for k,v in b[2].items()},flush=True)
            F.append(fr)
        json.dump(F,open(f'k/fit{p}.json','w')); overlay(p,cells,F,f'k/ov{p}.png')
