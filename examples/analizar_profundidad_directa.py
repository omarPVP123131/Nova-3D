"""Paired original/direct f32 depth audit; requires NumPy and Pillow."""
import csv, hashlib, sys
from pathlib import Path
import numpy as np
from PIL import Image
base, direct, output = map(Path, sys.argv[1:4])
def rows(p):
    with p.open(newline='') as f: return list(csv.DictReader(f))
def key(r): return (r['motion'],r['map'],r['pcf'],r['frame'])
def arr(p): return np.asarray(Image.open(p).convert('RGB'),dtype=np.int16)
def sha(p): return hashlib.sha256(p.read_bytes()).digest()
a,b=rows(base/'resultados.csv'),rows(direct/'resultados.csv')
aa={key(r):r for r in a}; bb={key(r):r for r in b}
if len(a)!=len(aa) or len(b)!=len(bb) or aa.keys()!=bb.keys():raise ValueError('missing or duplicate case')
out=[]
for k,r in aa.items():
    rr=bb[k]; motion,size,pcf,frame=k
    label=f'{motion}-{size}-pcf{pcf}-{int(frame):02}'
    for e in ('gpu-map.f32le','gpu-on.png','gpu-off.png'):
        if sha(base/f'{label}-{e}')!=sha(direct/f'{label}-{e}'):raise ValueError(f'GPU changed: {label} {e}')
    old=np.fromfile(base/f'{label}-cpu-map.f32le',dtype='<f4'); new=np.fromfile(direct/f'{label}-cpu-map.f32le',dtype='<f4');gpu=np.fromfile(base/f'{label}-gpu-map.f32le',dtype='<f4')
    assert len(old)==len(new)==len(gpu)==int(size)**2 and np.isfinite(old).all() and np.isfinite(new).all() and np.isfinite(gpu).all()
    common=(old<1)&(new<1)&(gpu<1)
    old_err=np.abs(old[common]-gpu[common]);new_err=np.abs(new[common]-gpu[common]);
    oldp,newp,gp=map(arr,(base/f'{label}-cpu-on.png',direct/f'{label}-cpu-on.png',base/f'{label}-gpu-on.png'))
    oldoff,newoff=map(arr,(base/f'{label}-cpu-off.png',direct/f'{label}-cpu-off.png'))
    changed=np.any(oldp!=newp,axis=2); oe=np.abs(oldp-gp).sum(axis=2); ne=np.abs(newp-gp).sum(axis=2)
    effect=np.abs((oldoff-oldp)-(newoff-newp))
    out.append(dict(motion=motion,size=size,pcf=pcf,frame=frame,coverage_before=r['map_coverage_diff'],coverage_after=rr['map_coverage_diff'],depth_gt_before=r['map_common_gt1e5'],depth_gt_after=rr['map_common_gt1e5'],max_before=r['map_common_max_depth'],max_after=rr['map_common_max_depth'],effect_gt16_before=r['effect_delta_over16'],effect_gt16_after=rr['effect_delta_over16'],cpu_coverage_change=int(((old<1)!=(new<1)).sum()),cpu_depth_gt_change=int(((old<1)&(new<1)&(np.abs(old-new)>1e-5)).sum()),common_improved=int((new_err<old_err).sum()),common_worse=int((new_err>old_err).sum()),common_equal=int((new_err==old_err).sum()),cpu_on_change=int(changed.sum()),closer=int((changed&(ne<oe)).sum()),farther=int((changed&(ne>oe)).sum()),equal=int((changed&(ne==oe)).sum()),cpu_effect_gt16_change=int(np.any(effect>16,axis=2).sum())))
with output.open('w',newline='') as f:
    w=csv.DictWriter(f,fieldnames=list(out[0]));w.writeheader();w.writerows(out)
print(len(out),'cases; GPU on/off images and shadow maps match bitwise')
for col in out[0]:
    if col in ('motion','size','pcf','frame'):continue
    vals=[float(x[col]) for x in out];print(col,'sum',sum(vals),'cases',sum(v!=0 for v in vals),'max',max(vals))
