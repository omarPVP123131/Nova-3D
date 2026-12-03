#!/usr/bin/env python3
"""Compare CPU wall times and images for two binaries, allowing image differences.
Usage: comparar_profundidad_tiempo BASE CANDIDATE NEW_OUTPUT_DIR
"""
from pathlib import Path
from statistics import median
from PIL import Image
import csv,os,subprocess,sys
base,candidate,out=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve(),Path(sys.argv[3]);out.mkdir(parents=True,exist_ok=False)
for extra in (64,256):
    pairs=[]
    for pair in range(6):
        result={}; order=[('base',base),('candidate',candidate)]
        if pair%2: order.reverse()
        for name,bin in order:
            dest=out/f'{extra}-{pair}-{name}';env=os.environ.copy();env.pop('NOVA_CPU_ABLACION',None)
            p=subprocess.run([str(bin),'cpu',str(extra),'48',str(dest)],env=env,capture_output=True,text=True,check=True)
            (dest/'process.log').write_text(p.stdout+p.stderr)
            with (dest/'resultados.csv').open() as f:
                meta=f.readline().strip();rows=list(csv.DictReader(f))
            assert len(rows)==48 and all(int(r['maps_rendered'])==2 for r in rows)
            s=[float(r['shadow_ms']) for r in rows];r=[float(r['render_ms']) for r in rows];t=[a+b for a,b in zip(s,r)];fps=[1000/a for a in t]
            result[name]=([median(s),median(r),median(t),sum(fps)/len(fps),min(fps),max(fps)],dest/'frame-047.png')
            print(extra,pair,name,meta,'median_ms',*[round(x,4) for x in result[name][0][:3]],flush=True)
        a=Image.open(result['base'][1]).convert('RGBA').tobytes();b=Image.open(result['candidate'][1]).convert('RGBA').tobytes();assert len(a)==len(b)
        diff=[max(abs(a[i+j]-b[i+j]) for j in range(3)) for i in range(0,len(a),4)];print('IMAGE',extra,pair,'pixels_different',sum(d>0 for d in diff),'max_rgb',max(diff),'over_24',sum(d>24 for d in diff),flush=True)
        pairs.append((result['base'][0],result['candidate'][0]))
    for j,name in enumerate(('shadow','render','total')):
        dif=[a[1][j]-a[0][j] for a in pairs];print('SUMMARY',extra,name,'base',round(median(a[0][j] for a in pairs),4),'candidate',round(median(a[1][j] for a in pairs),4),'deltas',*[round(x,4) for x in dif],'median_delta',round(median(dif),4),flush=True)
    for j,name in enumerate(('base','candidate')):
        rows=[pair[j] for pair in pairs];print('FPS_RENDER',extra,name,round(median(row[3] for row in rows),2),round(min(row[4] for row in rows),2),round(max(row[5] for row in rows),2),flush=True)
