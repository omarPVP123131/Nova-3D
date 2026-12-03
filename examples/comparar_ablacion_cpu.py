#!/usr/bin/env python3
"""Controlled whole-render ablations, CPU only; image content changes.
Usage: comparar_ablacion_cpu BIN NEW_OUTPUT_DIRECTORY
Requires Pillow. Differences interact and are not additive per-feature timings.
"""
from pathlib import Path
from statistics import median
import csv, os, subprocess, sys
from PIL import Image
binary, output = Path(sys.argv[1]).resolve(), Path(sys.argv[2])
output.mkdir(parents=True, exist_ok=False)
modes = ['none', 'no_texture', 'no_mips', 'no_shadow']
for extra in (64, 256):
    measurements = {mode: [] for mode in modes}
    fingerprints = {mode: [] for mode in modes}
    for cycle in range(4):
        for mode in modes[cycle:] + modes[:cycle]:
            dest = output / f'{extra}-{cycle}-{mode}'
            env = os.environ.copy(); env['NOVA_CPU_ABLACION'] = mode
            proc = subprocess.run([str(binary), 'cpu', str(extra), '48', str(dest)], env=env, capture_output=True, text=True, check=True)
            (dest/'process.log').write_text(proc.stdout + proc.stderr)
            with (dest/'resultados.csv').open() as f:
                metadata = f.readline().strip(); rows = list(csv.DictReader(f))
            assert len(rows)==48 and all(int(r['maps_rendered']) == 2 for r in rows)
            shadow = [float(r['shadow_ms']) for r in rows]; render = [float(r['render_ms']) for r in rows]
            total = [s+r for s,r in zip(shadow,render)]; fps=[1000/t for t in total]
            m = (median(shadow), median(render), median(total), sum(fps)/len(fps), min(fps), max(fps))
            measurements[mode].append(m)
            fingerprints[mode].append(Image.open(dest/'frame-047.png').convert('RGBA').tobytes())
            print(extra,cycle,mode,metadata,'median_ms',*[round(x,4) for x in m[:3]],flush=True)
    for mode, samples in measurements.items():
        assert all(x == fingerprints[mode][0] for x in fingerprints[mode]), f'nondeterministic {mode}'
        diff = [samples[i][1] - measurements['none'][i][1] for i in range(4)]
        print('SUMMARY',extra,mode,'median_shadow/render/total',*[round(median(row[j] for row in samples),4) for j in range(3)],'render_paired_delta', [round(x,4) for x in diff], 'median_delta',round(median(diff),4),flush=True)
        print('FPS_RENDER',extra,mode,'median_process_mean/min_all/max_all',round(median(row[3] for row in samples),2),round(min(row[4] for row in samples),2),round(max(row[5] for row in samples),2),flush=True)
