#!/usr/bin/env python3
"""Interleaved comparisons of full-batch vs dynamic-suffix GPU and CPU baseline.
Usage: comparar_movimiento_multiple BIN OUT_EMPTY_DIRECTORY
Pillow checks exact GPU final image equality, not cross-backend parity.
"""
from pathlib import Path
from statistics import median
import csv, subprocess,sys
from PIL import Image
binary=Path(sys.argv[1]).resolve();out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=False)
def values(path):
    with (path/'resultados.csv').open() as f:
        meta=f.readline().strip();rows=list(csv.DictReader(f))
    shadow=[float(x['shadow_ms']) for x in rows];render=[float(x['render_ms']) for x in rows]
    total=[a+b for a,b in zip(shadow,render)]
    assert all(int(r['maps_rendered'])==2 for r in rows)
    fps=[1000.0 / value for value in total if value > 0]
    return meta,median(shadow),median(render),median(total),rows[-1],(sum(fps)/len(fps),min(fps),max(fps))
for extra in (64,256):
    measurements={'full':[],'suffix':[],'cpu':[]}; fps_measurements={'full':[],'suffix':[],'cpu':[]}; images=[]
    for j,mode in enumerate(['full','suffix','suffix','full','full','suffix','suffix','full','cpu','cpu']):
        dest=out/f'{extra}-{j:02}-{mode}'
        result=subprocess.run([str(binary),mode,str(extra),'48',str(dest)],capture_output=True,text=True,check=True)
        (dest/'process.log').write_text(result.stdout+result.stderr)
        meta,shadow,render,total,last,fps=values(dest)
        measurements[mode].append((shadow,render,total))
        fps_measurements[mode].append(fps)
        if mode!='cpu':images.append(dest/'frame-047.png')
        print(extra,mode,round(shadow,4),round(render,4),round(total,4),last['static_builds'],flush=True)
    reference=Image.open(images[0]).convert('RGB').tobytes()
    for p in images[1:]:
        if Image.open(p).convert('RGB').tobytes()!=reference:raise AssertionError('GPU image mismatch '+str(p))
    for mode,samples in measurements.items():
        print('RESUMEN',extra,mode,'shadow/render/total medians',*[round(median([row[k] for row in samples]),4) for k in range(3)],flush=True)
        fps=fps_measurements[mode]
        print('FPS_RENDER',extra,mode,'median_process_mean/min_all/max_all',round(median(row[0] for row in fps),2),round(min(row[1] for row in fps),2),round(max(row[2] for row in fps),2),flush=True)
    delta=[measurements['suffix'][i][2]-measurements['full'][i][2] for i in range(4)]
    print('PARES',extra,'suffix-minus-full total ms',delta,'median',median(delta),flush=True)
