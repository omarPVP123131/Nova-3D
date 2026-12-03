#!/usr/bin/env python3
"""Paired benchmark: base and candidate binaries with identical GPU scene.
Usage: python3 medir_textura_lod.py BASE CANDIDATE NEW_OUTPUT_DIR
Comparison reports image differences rather than assuming equality. Includes
shadow-map work and synchronous GPU readback, not presentation or GPU time.
"""
from pathlib import Path
from statistics import median
from PIL import Image
import csv, os, subprocess, sys
base,candidate,out=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve(),Path(sys.argv[3]);out.mkdir(parents=True,exist_ok=False)
for extra in (64,256):
    pairs=[]
    for pair in range(5):
        order=[('base',base),('candidato',candidate)]
        if pair%2:order.reverse()
        results={}
        for label,binary in order:
            dest=out/f'{extra}-{pair}-{label}'; env=os.environ.copy()
            env.pop('NOVA_CPU_ABLACION',None); env.pop('NOVA_TEST_DEPTH_BIAS',None)
            proc=subprocess.run([str(binary),'suffix',str(extra),'48',str(dest)],env=env,capture_output=True,text=True,check=True)
            (dest/'process.log').write_text(proc.stdout+proc.stderr)
            with (dest/'resultados.csv').open() as f:meta=f.readline().strip();rows=list(csv.DictReader(f))
            assert len(rows)==48 and all(int(r['maps_rendered'])==2 for r in rows)
            shadow=[float(r['shadow_ms']) for r in rows];render=[float(r['render_ms']) for r in rows];total=[a+b for a,b in zip(shadow,render)]
            results[label]=([median(shadow),median(render),median(total)],Image.open(dest/'frame-047.png').convert('RGB').tobytes())
            print('RUN',extra,pair,label,meta,'median_ms',*[round(x,4) for x in results[label][0]],flush=True)
        a,b=results['base'][1],results['candidato'][1];assert len(a)==len(b)
        diffs=[max(abs(a[i+j]-b[i+j]) for j in range(3)) for i in range(0,len(a),3)]
        print('IMAGE',extra,pair,'different_pixels',sum(x>0 for x in diffs),'max_channel',max(diffs),'over24',sum(x>24 for x in diffs),flush=True)
        pairs.append((results['base'][0],results['candidato'][0]))
    for j,stage in enumerate(('shadow','render','total')):
        delta=[new[j]-old[j] for old,new in pairs]
        print('SUMMARY',extra,stage,'base',round(median(old[j] for old,new in pairs),4),'candidate',round(median(new[j] for old,new in pairs),4),'paired_deltas',[round(x,4) for x in delta],'paired_median',round(median(delta),4),flush=True)
