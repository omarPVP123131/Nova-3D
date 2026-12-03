#!/usr/bin/env python3
"""Compare zero vs enabled depth bias on 8 moving objects; images can differ.
Usage: medir_sesgo_activo.py BINARY NEW_OUTPUT_DIRECTORY
"""
from pathlib import Path
from statistics import median
from PIL import Image
import csv,os,subprocess,sys
binary,out=Path(sys.argv[1]).resolve(),Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=False)
for extra in (64,256):
    for mode in ('cpu','suffix'):
        pairs=[]
        for pair in range(4):
            order=['zero','biased'];results={}
            if pair%2:order.reverse()
            for label in order:
                dest=out/f'{mode}-{extra}-{pair}-{label}';env=os.environ.copy();env.pop('NOVA_CPU_ABLACION',None);env['NOVA_TEST_DEPTH_BIAS']='-0.00003' if label=='biased' else '0'
                proc=subprocess.run([str(binary),mode,str(extra),'48',str(dest)],env=env,capture_output=True,text=True,check=True)
                (dest/'process.log').write_text(proc.stdout+proc.stderr)
                with (dest/'resultados.csv').open() as f:meta=f.readline().strip();rows=list(csv.DictReader(f))
                assert len(rows)==48 and all(int(r['maps_rendered'])==2 for r in rows)
                s=[float(r['shadow_ms']) for r in rows];r=[float(r['render_ms']) for r in rows];t=[a+b for a,b in zip(s,r)];fps=[1000/x for x in t]
                results[label]=([median(s),median(r),median(t),sum(fps)/len(fps),min(fps),max(fps)],Image.open(dest/'frame-047.png').convert('RGBA').tobytes())
                print('RUN',mode,extra,pair,label,meta,'ms',*[round(x,4) for x in results[label][0][:3]],flush=True)
            a,b=results['zero'][1],results['biased'][1];assert len(a)==len(b)
            diff=[max(abs(a[i+j]-b[i+j]) for j in range(3)) for i in range(0,len(a),4)]
            print('IMAGE',mode,extra,pair,'different_pixels',sum(d>0 for d in diff),'max',max(diff),'over24',sum(d>24 for d in diff),flush=True)
            pairs.append((results['zero'][0],results['biased'][0]))
        for j,stage in enumerate(('shadow','render','total')):
            delta=[p[1][j]-p[0][j] for p in pairs]
            print('SUMMARY',mode,extra,stage,'zero',round(median(p[0][j] for p in pairs),4),'biased',round(median(p[1][j] for p in pairs),4),'deltas',[round(v,4) for v in delta],'paired_median',round(median(delta),4),flush=True)
        for idx,label in enumerate(('zero','biased')):
            r=[p[idx] for p in pairs];print('FPS_RENDER',mode,extra,label,round(median(a[3] for a in r),2),round(min(a[4] for a in r),2),round(max(a[5] for a in r),2),flush=True)
