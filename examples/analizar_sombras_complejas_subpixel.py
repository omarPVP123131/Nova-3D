"""Compare outputs, checking all GPU PNG and separately read GPU depth maps."""
from pathlib import Path
from PIL import Image
import csv, hashlib, statistics, sys
import numpy as np
base,cand,out=map(Path,sys.argv[1:4])
def read(p):
    with p.open(newline='') as f: return list(csv.DictReader(f))
def key(r):return tuple(r[k] for k in ('lights','pcf','fog','retro','frame'))
a=read(base/'resultados.csv');b=read(cand/'resultados.csv');aa={key(x):x for x in a};bb={key(x):x for x in b}
if len(a)!=len(aa) or len(b)!=len(bb) or aa.keys()!=bb.keys():raise ValueError('missing or duplicate cases')
def same(p,q):
 if hashlib.sha256(p.read_bytes()).digest()!=hashlib.sha256(q.read_bytes()).digest():raise ValueError(f'GPU reference changed {p}')
def image(p):return np.asarray(Image.open(p).convert('RGB'),dtype=np.int16)
rows=[]
for k,x in aa.items():
 y=bb[k];n,pcf,fog,retro,frame=k;label=f"l{n}-p{pcf}-f{int(fog=='true')}-r{int(retro=='true')}-{int(frame):02}"
 for ext in ('gpu-on.png','gpu-off.png'):same(base/f'{label}-{ext}',cand/f'{label}-{ext}')
 cmask=clarge=0
 for j in range(int(n)):
  same(base/f'{label}-map{j}-gpu.f32le',cand/f'{label}-map{j}-gpu.f32le')
  p=np.frombuffer((base/f'{label}-map{j}-cpu.f32le').read_bytes(),dtype='<f4');q=np.frombuffer((cand/f'{label}-map{j}-cpu.f32le').read_bytes(),dtype='<f4');assert len(p)==len(q) and np.isfinite(p).all() and np.isfinite(q).all()
  cmask+=int(((p<1)!=(q<1)).sum());clarge+=int(((p<1)&(q<1)&(abs(p-q)>1e-5)).sum())
 p=image(base/f'{label}-cpu-on.png');q=image(cand/f'{label}-cpu-on.png');po=image(base/f'{label}-cpu-off.png');qo=image(cand/f'{label}-cpu-off.png');g=image(base/f'{label}-gpu-on.png');
 diff=np.any(p!=q,axis=2);delt=np.abs((po-p)-(qo-q));ep=np.any(delt>0,axis=2);errp=np.abs(p-g).sum(axis=2);errq=np.abs(q-g).sum(axis=2)
 rows.append(dict(lights=n,pcf=pcf,fog=fog,retro=retro,frame=frame,map_coverage_base=x['map_coverage_diff'],map_coverage_cand=y['map_coverage_diff'],map_depth_gt_base=x['map_common_gt1e5'],map_depth_gt_cand=y['map_common_gt1e5'],effect_gt16_base=x['effect_delta_gt16'],effect_gt16_cand=y['effect_delta_gt16'],effect_mean_base=x['effect_delta_mean'],effect_mean_cand=y['effect_delta_mean'],on_mean_base=x['color_on_mean'],on_mean_cand=y['color_on_mean'],map_cpu_coverage_changed=cmask,map_cpu_depth_gt_changed=clarge,cpu_on_changed=int(diff.sum()),cpu_off_changed=int(np.any(po!=qo,axis=2).sum()),cpu_effect_changed=int(ep.sum()),cpu_effect_over16=int(np.any(delt>16,axis=2).sum()),closer=int((diff&(errq<errp)).sum()),farther=int((diff&(errq>errp)).sum()),equal=int((diff&(errq==errp)).sum())))
print(len(rows),'cases, matching GPU on/off PNG and separately captured GPU maps')
for col in ('map_coverage_base','map_coverage_cand','map_depth_gt_base','map_depth_gt_cand','effect_gt16_base','effect_gt16_cand','map_cpu_coverage_changed','map_cpu_depth_gt_changed','cpu_on_changed','cpu_off_changed','cpu_effect_changed','cpu_effect_over16','closer','farther','equal'):
 v=[int(x[col]) for x in rows];print(col,'sum=',sum(v),'nonzero=',sum(n>0 for n in v),'max=',max(v))
for col in ('effect_mean_base','effect_mean_cand','on_mean_base','on_mean_cand'):
 v=[float(x[col]) for x in rows];print(col,'median=',statistics.median(v),'max=',max(v))
for lights in ('1','2'):
 for pcf in ('1','3','5'):
  for fog in ('false','true'):
   for retro in ('false','true'):
    group=[x for x in rows if x['lights']==lights and x['pcf']==pcf and x['fog']==fog and x['retro']==retro]
    print('config',lights,pcf,fog,retro,'mapcov',sum(int(x['map_coverage_base']) for x in group),'->',sum(int(x['map_coverage_cand']) for x in group),'depth>',sum(int(x['map_depth_gt_base']) for x in group),'->',sum(int(x['map_depth_gt_cand']) for x in group),'effect>16',sum(int(x['effect_gt16_base']) for x in group),'->',sum(int(x['effect_gt16_cand']) for x in group),'cpu-on changed',sum(int(x['cpu_on_changed']) for x in group),'closer/farther',sum(int(x['closer']) for x in group),sum(int(x['farther']) for x in group))
with out.open('w',newline='') as f:w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
