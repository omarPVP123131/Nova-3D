"""Compares paired corridor captures; abort if GPU real color/depth hash differs."""
import csv, sys
from pathlib import Path
from PIL import Image
import numpy as np
base, candidate = map(Path, sys.argv[1:3])
def rows(p):
    with (p/'resultados.csv').open(newline='') as f: r=list(csv.DictReader(f))
    keys={(x['effects'],x['shadows'],x['frame']):x for x in r}
    if len(keys)!=len(r): raise ValueError('duplicate cases')
    return keys
A,B=rows(base),rows(candidate)
if A.keys()!=B.keys() or len(A)!=32: raise ValueError('missing or different cases')
output=[]
for k in sorted(A):
    a,b=A[k],B[k]
    if a['gpu_color_depth_hash']!=b['gpu_color_depth_hash']: raise ValueError(f'GPU color/depth changed: {k}')
    label=f"e{int(k[0]=='true')}-s{int(k[1]=='true')}-{int(k[2]):02}"
    def load(p):return np.asarray(Image.open(p).convert('RGB'),dtype=np.int16)
    old=load(base/f'{label}-cpu.png'); new=load(candidate/f'{label}-cpu.png'); ref=load(base/f'{label}-gpu.png'); ref2=load(candidate/f'{label}-gpu.png')
    if not np.array_equal(ref,ref2):raise ValueError(f'GPU PNG changed {k}')
    changed=np.any(old!=new,axis=2); da=np.abs(old-ref).sum(axis=2);db=np.abs(new-ref).sum(axis=2)
    output.append(dict(label=label,changed=int(changed.sum()),closer=int((changed & (db<da)).sum()),farther=int((changed & (db>da)).sum()),equal=int((changed & (db==da)).sum()),coverage_base=int(a['cpu_gpu_coverage']),coverage_new=int(b['cpu_gpu_coverage']),rgb_base=int(a['cpu_gpu_rgb_sum']),rgb_new=int(b['cpu_gpu_rgb_sum']),over16_base=int(a['cpu_gpu_rgb_gt16']),over16_new=int(b['cpu_gpu_rgb_gt16'])))
print('GPU color+real-depth hashes and PNG pixels identical:',len(output))
for name in ('changed','closer','farther','equal','coverage_base','coverage_new','rgb_base','rgb_new','over16_base','over16_new'):print(name,sum(x[name] for x in output))
print('worst CPU changes:')
for r in sorted(output,key=lambda r:r['changed'],reverse=True)[:6]:print(r)
with (candidate/'comparacion.csv').open('w',newline='') as f:
    w=csv.DictWriter(f,fieldnames=output[0].keys());w.writeheader();w.writerows(output)
