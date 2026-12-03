#!/usr/bin/env python3
"""Run interleaved process comparisons: comparar_lote.py BINARY EMPTY_DIR.
Requires Pillow for exact PNG comparison. Reports process-level medians; no FPS guarantee.
"""
from pathlib import Path
import re, statistics, subprocess, sys
from PIL import Image
binary=Path(sys.argv[1]).resolve(); out=Path(sys.argv[2]); out.mkdir(parents=True,exist_ok=False)
for extra in (64,256):
    results={'direct': [], 'checked': [], 'frozen': []}; images=[]
    # Four alternating pairs; two frozen reference processes, all sequential.
    order=['direct','checked','checked','direct','direct','checked','checked','direct','frozen','frozen']
    for j,mode in enumerate(order):
        image=out/f'{extra}-{j:02}-{mode}.png'
        command=[str(binary),mode,str(extra),'48',str(image)]
        res=subprocess.run(command,capture_output=True,text=True,check=True)
        (out/f'{extra}-{j:02}-{mode}.log').write_text(res.stdout+res.stderr)
        m=re.search(r'median_ms=([\d.]+).*static_builds=(\d+).*rss_kib=(\S+)',res.stdout)
        if not m:raise ValueError(res.stdout)
        results[mode].append(float(m.group(1)));images.append(image)
        expected = 0 if mode == 'direct' else 1
        if int(m.group(2)) != expected: raise AssertionError(f'{mode}: {m.group(2)} builds')
    reference=Image.open(images[0]).convert('RGB').tobytes()
    for image in images[1:]:
        if Image.open(image).convert('RGB').tobytes()!=reference:raise AssertionError('image mismatch: '+str(image))
    paired=[results['checked'][i]-results['direct'][i] for i in range(4)]
    print('extra=',extra,'process median ms:', {k:round(statistics.median(v),4) for k,v in results.items()},'paired checked-direct=',round(statistics.median(paired),4),'samples=',results,flush=True)
