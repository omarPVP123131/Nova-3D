"""Compare stored texture and shadow runs. Requires Pillow and numpy.

Prints observations, checks matching GPU captures and writes paired shadow CSV.
No hash-based general parity is implied; color PNG and depth maps are checked
byte-for-byte between runs before reporting a paired GPU reference.
"""
from pathlib import Path
from PIL import Image
import csv, hashlib, statistics, sys
import numpy as np
T0,T1,S0,S1,output=map(Path,sys.argv[1:6])
def read(p):
    with p.open(newline='') as f:return list(csv.DictReader(f))
def pairs(a,b,keys):
    def key(x):return tuple(x[k] for k in keys)
    aa={key(x):x for x in a};bb={key(x):x for x in b}
    if len(a)!=len(aa) or len(b)!=len(bb) or aa.keys()!=bb.keys():raise ValueError('missing/duplicate case')
    return [(aa[k],bb[k]) for k in aa]
def same(p,q):
    if hashlib.sha256(p.read_bytes()).digest()!=hashlib.sha256(q.read_bytes()).digest():raise ValueError(f'GPU capture changed: {p} {q}')
def im(p):return np.asarray(Image.open(p).convert('RGB'),dtype=np.int16)
t=pairs(read(T0/'resultados.csv'),read(T1/'resultados.csv'),('case','filter','mips','frame'))
print('TEXTURAS',len(t))
for a,b in t:
    label=f"{a['case']}-{a['filter'].lower()}-{'mips' if a['mips']=='true' else 'sinmips'}"; frame=int(a['frame'])
    same(T0/f'{label}-gpu-{frame:03}.png',T1/f'{label}-gpu-{frame:03}.png')
print('GPU PNG SHA256 idénticos',len(t))
for case in ('traslacion','giro','distancia','uv_repetida'):
 for fil in ('Nearest','Bilinear'):
  for mips in ('false','true'):
   rows=[(a,b) for a,b in t if a['case']==case and a['filter']==fil and a['mips']==mips];changed=0;total=0;maxframe=0;improved=worsened=unchanged=0
   for a,b in rows:
    label=f"{case}-{fil.lower()}-{'mips' if mips=='true' else 'sinmips'}"; frame=int(a['frame'])
    old=im(T0/f'{label}-cpu-{frame:03}.png');new=im(T1/f'{label}-cpu-{frame:03}.png');gpu=im(T1/f'{label}-gpu-{frame:03}.png');d=np.any(old!=new,axis=2);n=int(d.sum());changed+=n>0;total+=n;maxframe=max(maxframe,n);ae=np.abs(old-gpu).sum(axis=2);be=np.abs(new-gpu).sum(axis=2);improved+=int((d&(be<ae)).sum());worsened+=int((d&(be>ae)).sum());unchanged+=int((d&(be==ae)).sum())
   val=lambda side,k:[float(x[side][k]) for x in rows]
   print(case,fil,'mips',mips,'coverage sum',int(sum(val(0,'coverage_mismatch'))),'->',int(sum(val(1,'coverage_mismatch'))),'CPU changed frames/pixel-sum/max',changed,total,maxframe,'changed pixels closer/farther/equal',improved,worsened,unchanged,'interior mean median',round(statistics.median(val(0,'interior_mean_rgb')),6),'->',round(statistics.median(val(1,'interior_mean_rgb')),6),'interior >24 max',int(max(val(0,'interior_over24'))),'->',int(max(val(1,'interior_over24'))))
s=pairs(read(S0/'resultados.csv'),read(S1/'resultados.csv'),('motion','map','pcf','frame'))
print('\nSOMBRAS',len(s));rows=[]
for a,b in s:
 label=f"{a['motion']}-{a['map']}-pcf{a['pcf']}-{int(a['frame']):02}"
 for ext in ('gpu-on.png','gpu-off.png','gpu-map.f32le'):same(S0/f'{label}-{ext}',S1/f'{label}-{ext}')
 m0=np.frombuffer((S0/f'{label}-cpu-map.f32le').read_bytes(),dtype='<f4');m1=np.frombuffer((S1/f'{label}-cpu-map.f32le').read_bytes(),dtype='<f4');assert np.isfinite(m0).all() and np.isfinite(m1).all() and len(m0)==len(m1)
 mask0=m0<1;mask1=m1<1;common=mask0&mask1;d=np.abs(m0-m1);coverage=int(np.count_nonzero(mask0!=mask1));greater=int(np.count_nonzero(common&(d>1e-5)));maximum=float(d[common].max(initial=0))
 bo=im(S0/f'{label}-cpu-on.png');bf=im(S0/f'{label}-cpu-off.png');co=im(S1/f'{label}-cpu-on.png');cf=im(S1/f'{label}-cpu-off.png');on=int(np.any(bo!=co,axis=2).sum());off=int(np.any(bf!=cf,axis=2).sum());effect=np.abs((bf-bo)-(cf-co));eff=int(np.any(effect>0,axis=2).sum());eff16=int(np.any(effect>16,axis=2).sum());effmax=int(effect.max())
 rows.append(dict(motion=a['motion'],map=a['map'],pcf=a['pcf'],frame=a['frame'],map_cpu_gpu_before=a['map_coverage_diff'],map_cpu_gpu_after=b['map_coverage_diff'],map_common_gt_before=a['map_common_gt1e5'],map_common_gt_after=b['map_common_gt1e5'],effect_cpu_gpu_mean_before=a['effect_delta_mean'],effect_cpu_gpu_mean_after=b['effect_delta_mean'],effect_cpu_gpu_gt16_before=a['effect_delta_over16'],effect_cpu_gpu_gt16_after=b['effect_delta_over16'],cpu_map_coverage_changed=coverage,cpu_map_common_gt1e5=greater,cpu_map_common_max=maximum,cpu_on_pixels_changed=on,cpu_off_pixels_changed=off,cpu_effect_pixels_changed=eff,cpu_effect_over16_changed=eff16,cpu_effect_max=effmax))
print('GPU shadow map raw bytes + PNG on/off SHA256 idénticos',len(s),'cases')
for k in ('map_cpu_gpu_before','map_cpu_gpu_after','map_common_gt_before','map_common_gt_after','effect_cpu_gpu_gt16_before','effect_cpu_gpu_gt16_after','cpu_map_coverage_changed','cpu_map_common_gt1e5','cpu_on_pixels_changed','cpu_off_pixels_changed','cpu_effect_pixels_changed','cpu_effect_over16_changed'):
 v=[int(r[k]) for r in rows];print(k,'sum',sum(v),'nonzero frames',sum(x>0 for x in v),'max/frame',max(v))
for k in ('effect_cpu_gpu_mean_before','effect_cpu_gpu_mean_after','cpu_map_common_max','cpu_effect_max'):
 v=[float(r[k]) for r in rows];print(k,'median',statistics.median(v),'maximum',max(v))
for motion in ('light','caster'):
 for size in ('128','256'):
  for pcf in ('1','3'):
   z=[r for r in rows if r['motion']==motion and r['map']==size and r['pcf']==pcf]
   print(motion,size,'pcf',pcf,'CPU-GPU map mask',sum(int(r['map_cpu_gpu_before']) for r in z),'->',sum(int(r['map_cpu_gpu_after']) for r in z),'CPU effect change max',max(int(r['cpu_effect_pixels_changed']) for r in z),'CPU effect >16 max',max(int(r['cpu_effect_over16_changed']) for r in z),'CPU-GPU effect >16 max',max(int(r['effect_cpu_gpu_gt16_before']) for r in z),'->',max(int(r['effect_cpu_gpu_gt16_after']) for r in z))
with output.open('w',newline='') as f:w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
