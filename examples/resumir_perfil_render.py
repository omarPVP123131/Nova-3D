#!/usr/bin/env python3
"""Summarize checkpoint logs produced by perfil_render_instrumentacion.patch.
Usage: resumir_perfil_render.py LOG_DIRECTORY
The benchmark produces exactly two CPU shadow render calls followed by one main
CPU render per frame. The first eight frames are warmup. GPU numbers are host
wall times; the synchronous wait includes queued work, not GPU timestamps.
"""
from pathlib import Path
from statistics import median
import sys
root=Path(sys.argv[1])
for extra in (64,256):
    for mode in ('cpu','suffix'):
        arrays={}
        for i in (1,2,3):
            lines=(root/f'perfil-{mode}-{extra}-{i}.log').read_text().splitlines()
            for prefix in ('PROFILE_CPU','PROFILE_GPU_ENCODE','PROFILE_GPU_READBACK'):
                rows=[list(map(float,l.split(',')[1:])) for l in lines if l.startswith(prefix+',')]
                if not rows:
                    continue
                if prefix=='PROFILE_CPU' and mode=='cpu':
                    assert len(rows)==168, 'expected 3 calls per frame: two shadows + main'
                    rows=rows[26::3]
                else:
                    rows=rows[8:]
                assert len(rows)==48
                arrays.setdefault(prefix,[]).append([median(row[j] for row in rows) for j in range(len(rows[0]))])
        expected={'PROFILE_CPU'} if mode=='cpu' else {'PROFILE_GPU_ENCODE','PROFILE_GPU_READBACK'}
        assert set(arrays)==expected
        for prefix,arr in arrays.items():
            print(f'extra={extra} mode={mode} stage={prefix} medians_ms=' + ','.join(f'{median(r[j] for r in arr):.6f}' for j in range(len(arr[0]))))
