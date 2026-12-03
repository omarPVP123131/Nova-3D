#!/usr/bin/env python3
"""Controlled, balanced-order process-level renderer ablations, no compilation.
Usage: python3 medir_variantes_lod.py VARIANT_BIN_DIR NEW_OUTPUT_DIR [LEFT:RIGHT ...]
Omit pairs to run all; restrict to named pairs for repeat measurements.
Requires Pillow and binaries from construir_variantes_lod.py. GPU readback and
shadow work are included, not pure shader instruction timings. Ablation pictures
are intentionally different and their costs are not additive.
"""
from pathlib import Path
from statistics import median
from PIL import Image
import csv,json,os,subprocess,sys
binary_dir,out=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve();out.mkdir(parents=True,exist_ok=False)
pairs=[('base','lod'),('base','grad'),('lod','grad'),('iso_white','iso_lod_color'),('iso_white','iso_level0'),('iso_implicit','iso_level0'),('iso_implicit','iso_white')]
if len(sys.argv)>3:
    requested=[tuple(arg.split(':')) for arg in sys.argv[3:]]
    assert all(pair in pairs for pair in requested)
    pairs=requested
meta=json.loads((binary_dir/'variantes.json').read_text())
for a,b in pairs:assert a in meta and b in meta
for extra in (64,256):
 for left,right in pairs:
  results=[]
  for n in range(6):
   order=[left,right] if n%2==0 else [right,left];runs={}
   for label in order:
    dest=out/f'{extra}-{left}-vs-{right}-{n}-{label}';env=os.environ.copy();env.pop('NOVA_CPU_ABLACION',None);env.pop('NOVA_TEST_DEPTH_BIAS',None)
    exe=binary_dir/f'{label}-medir_movimiento_multiple'
    proc=subprocess.run([str(exe),'suffix',str(extra),'48',str(dest)],env=env,capture_output=True,text=True,check=True)
    (dest/'process.log').write_text(proc.stdout+proc.stderr)
    with (dest/'resultados.csv').open() as f: description=f.readline().strip();rows=list(csv.DictReader(f))
    assert len(rows)==48 and all(int(row['maps_rendered'])==2 for row in rows)
    shadow=[float(r['shadow_ms']) for r in rows];render=[float(r['render_ms']) for r in rows];total=[a+b for a,b in zip(shadow,render)]
    image=Image.open(dest/'frame-047.png').convert('RGB').tobytes();runs[label]=([median(shadow),median(render),median(total)],image)
    print('RUN',extra,left,right,n,label,description,'ms',*[round(t,4) for t in runs[label][0]],flush=True)
   x,y=runs[left][1],runs[right][1];assert len(x)==len(y)
   diff=[max(abs(x[i+j]-y[i+j]) for j in range(3)) for i in range(0,len(x),3)]
   print('IMAGE',extra,left,right,n,'different_pixels',sum(v>0 for v in diff),'max_channel',max(diff),'over24',sum(v>24 for v in diff),flush=True)
   results.append((runs[left][0],runs[right][0]))
  for i,stage in enumerate(('shadow','render','total')):
   deltas=[v[i]-u[i] for u,v in results]
   print('SUMMARY',extra,left,right,stage,'left',round(median(u[i] for u,v in results),4),'right',round(median(v[i] for u,v in results),4),'deltas',[round(z,4) for z in deltas],'paired_median',round(median(deltas),4),flush=True)
