"""Paired geometry runs; validates keys and native GPU color/depth hashes."""
import csv,sys,collections
from pathlib import Path
folders=[Path(p) for p in sys.argv[1:]]
if len(folders)<2:raise SystemExit('baseline candidate [candidate...]')
def read(p):
    with (p/'resultados.csv').open(newline='') as f:return list(csv.DictReader(f))
def key(r):return tuple(r[k] for k in ('projection','slope','separation','frame'))
allrows=[]
for p in folders:
    r=read(p);d={key(v):v for v in r}
    if len(r)!=len(d):raise ValueError('duplicate')
    allrows.append(d)
base=allrows[0]
for path,run in zip(folders[1:],allrows[1:]):
    if base.keys()!=run.keys():raise ValueError('different inputs: '+str(path))
    for k in base:
        for name in ('gpu_hash_a','gpu_hash_b','gpu_hash_ab','gpu_hash_ba'):
            if base[k][name]!=run[k][name]:raise ValueError(f'GPU differs {k} {name} {path}')
print('Paired cases',len(base),'GPU joint color/depth hashes verified for four passes per case')
metrics=('shared','cpu_wrong_ab','cpu_wrong_ba','gpu_wrong_ab','gpu_wrong_ba','cpu_order','gpu_order','mask_diff_single','mask_diff_combined','color_diff_ab_gt24')
for p,run in zip(folders,allrows):
    print('\nVARIANT',p.name)
    for sep in ('m0p01','m0p001','m0p0001','m0p00001','m0p000001','tie','p0p000001','p0p00001','p0p0001','p0p001','p0p01'):
        rows=[r for k,r in run.items() if k[2]==sep];print(sep,'cases',len(rows),*(f'{m}={sum(int(r[m]) for r in rows)}' for m in metrics))
    print('TOTAL',*(f'{m}={sum(int(r[m]) for r in run.values())}' for m in metrics))
    for proj in ('persp','ortho'):
        rows=[r for r in run.values() if r['projection']==proj];print(proj,'cpu_order',sum(int(r['cpu_order']) for r in rows),'wrong_ab',sum(int(r['cpu_wrong_ab']) for r in rows),'wrong_ba',sum(int(r['cpu_wrong_ba']) for r in rows))

# Count changed RGB pixels and whether candidate is closer to the SAME GPU RGB.
# Each captured image is lossless; L1 is a local diagnostic, not a visual verdict.
import hashlib
import numpy as np
from PIL import Image
with (folders[0].parent/'pareadas-geometria.csv').open('w',newline='') as f:
    w=csv.writer(f);w.writerow(['variant','projection','slope','separation','frame','changed','closer','farther','equal'])
    for p in folders[1:]:
        total=[0,0,0,0]
        for proj,slope,sep,frame in base:
            label=f'{proj}-s{slope}-{sep}-{int(frame):02}'
            gpu=folders[0]/f'{label}-gpu-ab.png'; gpu2=p/f'{label}-gpu-ab.png'
            if hashlib.sha256(gpu.read_bytes()).digest()!=hashlib.sha256(gpu2.read_bytes()).digest():raise ValueError('GPU image changed '+label)
            a=np.asarray(Image.open(folders[0]/f'{label}-cpu-ab.png').convert('RGB'),dtype=np.int16)
            b=np.asarray(Image.open(p/f'{label}-cpu-ab.png').convert('RGB'),dtype=np.int16)
            g=np.asarray(Image.open(gpu).convert('RGB'),dtype=np.int16)
            change=np.any(a!=b,axis=2); ea=np.abs(a-g).sum(axis=2);eb=np.abs(b-g).sum(axis=2)
            n=[int(change.sum()),int((change&(eb<ea)).sum()),int((change&(eb>ea)).sum()),int((change&(eb==ea)).sum())]
            total=[x+y for x,y in zip(total,n)];w.writerow([p.name,proj,slope,sep,frame,*n])
        print('pixels',p.name,'changed/closer/farther/equal',total)
