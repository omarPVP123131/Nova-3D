#!/usr/bin/env python3
"""Compare two release binaries using identical fixed-camera moving scenes.
Usage: comparar_perfil_cpu BASE CANDIDATE NEW_OUTPUT_DIRECTORY
Requires Pillow. GPU and presentation are not measured here.
"""
from pathlib import Path
from statistics import median
from PIL import Image
import csv, os, subprocess, sys

base, candidate, output = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(sys.argv[3])
output.mkdir(parents=True, exist_ok=False)
for extra in (64, 256):
    paired = []
    fps = {'base': [], 'candidate': []}
    refs = []
    for pair in range(6):
        result = {}
        order = [('base', base), ('candidate', candidate)]
        if pair % 2:
            order.reverse()
        for name, binary in order:
            dest = output / f'{extra}-{pair}-{name}'
            env = os.environ.copy()
            env.pop('NOVA_CPU_ABLACION', None)
            proc = subprocess.run([str(binary), 'cpu', str(extra), '48', str(dest)], env=env, capture_output=True, text=True, check=True)
            (dest / 'process.log').write_text(proc.stdout + proc.stderr)
            with (dest / 'resultados.csv').open() as f:
                metadata = f.readline().strip()
                rows = list(csv.DictReader(f))
            assert len(rows) == 48 and all(int(row['maps_rendered']) == 2 for row in rows)
            shadow = [float(row['shadow_ms']) for row in rows]
            render = [float(row['render_ms']) for row in rows]
            total = [s + r for s, r in zip(shadow, render)]
            frame_fps = [1000 / t for t in total]
            fps[name].append((sum(frame_fps)/len(frame_fps), min(frame_fps), max(frame_fps)))
            result[name] = (median(shadow), median(render), median(total))
            refs.append((dest / 'frame-047.png', Image.open(dest / 'frame-047.png').convert('RGBA').tobytes()))
            print(extra, pair, name, metadata, 'median_ms', *[round(v, 4) for v in result[name]], flush=True)
        paired.append((result['base'], result['candidate']))
    for path, image in refs:
        if image != refs[0][1]:
            raise AssertionError(f'Final CPU image differs: {path}')
    for j, label in enumerate(('shadow', 'render', 'total')):
        before = median(p[0][j] for p in paired)
        after = median(p[1][j] for p in paired)
        delta = [p[1][j] - p[0][j] for p in paired]
        print('SUMMARY', extra, label, 'base', round(before, 4), 'candidate', round(after, 4), 'paired_differences', [round(d, 4) for d in delta], 'median_delta', round(median(delta), 4), flush=True)
    for name, values in fps.items():
        print('FPS_RENDER', extra, name, 'median_process_mean/min_all/max_all', round(median(v[0] for v in values), 2), round(min(v[1] for v in values), 2), round(max(v[2] for v in values), 2), flush=True)
