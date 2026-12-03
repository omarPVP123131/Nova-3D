#!/usr/bin/env python3
"""Compare prior and new engines with depth offset disabled.
Usage: comparar_sesgo_base.py OLD_BIN NEW_BIN NEW_OUTPUT_DIR
Requires Pillow. GPU numbers include synchronous readback, not presentation.
"""
from PIL import Image
from pathlib import Path
from statistics import median
import csv,os,subprocess,sys
old,new,out=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve(),Path(sys.argv[3]);out.mkdir(parents=True,exist_ok=False)
for extra in (64,256):
    for mode in ('cpu','suffix'):
        pairs=[]
        for pair in range(4):
            order=[('old',old),('new',new)]; results={}
            if pair%2:order.reverse()
            for label,bin in order:
                dest=out/f'{mode}-{extra}-{pair}-{label}';env=os.environ.copy();env.pop('NOVA_CPU_ABLACION',None);env.pop('NOVA_TEST_DEPTH_BIAS',None)
                proc=subprocess.run([str(bin),mode,str(extra),'48',str(dest)],env=env,capture_output=True,text=True,check=True)
                (dest/'process.log').write_text(proc.stdout+proc.stderr)
                with (dest/'resultados.csv').open() as f:meta=f.readline().strip();rows=list(csv.DictReader(f))
                assert len(rows)==48 and all(int(r['maps_rendered'])==2 for r in rows)
                shadow=[float(r['shadow_ms']) for r in rows];render=[float(r['render_ms']) for r in rows];total=[a+b for a,b in zip(shadow,render)];fps=[1000/t for t in total]
                results[label]=([median(shadow),median(render),median(total),sum(fps)/len(fps),min(fps),max(fps)],Image.open(dest/'frame-047.png').convert('RGBA').tobytes())
                print('RUN',mode,extra,pair,label,meta,'ms',*[round(x,4) for x in results[label][0][:3]],flush=True)
            assert results['old'][1]==results['new'][1], f'default color differs: {mode} {extra} pair {pair}'
            pairs.append((results['old'][0],results['new'][0]))
        for j,stage in enumerate(('shadow','render','total')):
            d=[p[1][j]-p[0][j] for p in pairs]
            print('SUMMARY',mode,extra,stage,'old',round(median(p[0][j] for p in pairs),4),'new',round(median(p[1][j] for p in pairs),4),'deltas',[round(x,4) for x in d],'paired_median',round(median(d),4),flush=True)
        for index,label in enumerate(('old','new')):
            r=[p[index] for p in pairs]; print('FPS_RENDER',mode,extra,label,round(median(a[3] for a in r),2),round(min(a[4] for a in r),2),round(max(a[5] for a in r),2),flush=True)
