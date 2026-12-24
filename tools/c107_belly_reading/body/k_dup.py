exec(open('k/read.py').read().split("json.dump(out")[0])
import math
pair={37:18,40:21,43:24,46:27,49:30}; d={'cp':[],'cn':[]}
for r in out:
    if r['page'] in pair and r['kind'] in('circle','square'):
        p=pair[r['page']]; im=np.load(f'k/p{p}.npy')<DARK_BELOW
        for ch,it in ((0,'cp'),(1,'cn')):
            cal=cals[p][ch]['coef']; M=np.array([[cal[0][0],cal[1][0]],[cal[0][1],cal[1][1]]]); x,y=np.linalg.solve(M,np.array(r[it][:2])-cal[2])
            m=read_marker(im,cals[p][ch],r['kind'],x,y,13,5); r[it+'_other']=[round(m['x'],3),round(m['y'],4),round(m['score'],2)]
            d[it].append(m['y']-r[it][1])
            if abs(m['y']-r[it][1])>(.12 if it=='cp' else .3): print(r['page'],r['shape'],r['n'],it,r[it][:2],r[it+'_other'])
for it in d: a=np.array(d[it]); print(it,len(a),'mean',a.mean().round(3),'rms/sqrt2',(math.sqrt((a**2).mean())/2**.5).__round__(3),'max',abs(a).max().round(3))
o=[(abs(r['cn'][1]-r['cn'][3]),abs(r['cp'][1]-r['cp'][3])) for r in out if 'cn_other' not in r]; print('two sizes rms/sqrt2',(np.sqrt((np.array(o)**2).mean(0))/2**.5).round(3))
json.dump(out,open('k/raw.json','w'))
for r in out:
    if r['n']==0: print(r['page'],r['shape'],r['cp'][:2],r['cn'][:2])
