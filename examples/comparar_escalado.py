#!/usr/bin/env python3
"""Run sequential release A/B comparisons and scaling/stability probes.
Usage: python3 examples/comparar_escalado.py BASE OPT OUTPUT_DIR
Requires both binaries built from examples/medir_escalado.rs with --features gpu.
No files in OUTPUT_DIR are removed. Use an empty output directory.
"""
import hashlib, json, os, pathlib, re, statistics, subprocess, sys

base, opt, directory = sys.argv[1:]
out = pathlib.Path(directory)
out.mkdir(parents=True, exist_ok=True)
env = dict(os.environ)
env.setdefault('RAYON_NUM_THREADS', '2')
records = []

def run(version, binary, backend, cull, placement, extra, frames, tag):
    png = out / (tag + '.png')
    cmd = [binary, backend, cull, placement, str(extra), str(frames), str(png)]
    proc = subprocess.run(cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, check=True)
    (out / (tag + '.log')).write_text(proc.stdout)
    print(tag, proc.stdout.strip().replace('\n', ' | '), flush=True)
    match = re.search(r'median_ms=([\d.]+) p90_ms=([\d.]+)', proc.stdout)
    if not match: raise ValueError('Missing timing: ' + tag)
    record = dict(tag=tag, version=version, backend=backend, cull=cull, placement=placement,
                  extra=extra, frames=frames, median_ms=float(match[1]), p90_ms=float(match[2]),
                  sha256=hashlib.sha256(png.read_bytes()).hexdigest())
    records.append(record)

# Four AB/BA process pairs minimize simple order effects, but do not eliminate noise.
for placement, extra in [('outside',0),('outside',64),('outside',256),('outside',1024),('visible',64),('visible',256)]:
    for pair in range(4):
        versions = [('base',base),('opt',opt)] if pair % 2 == 0 else [('opt',opt),('base',base)]
        for version, binary in versions:
            run(version,binary,'cpu','on',placement,extra,32,f'cmp-{placement}-{extra}-{pair}-{version}')
# One culling-disabled reference per placement for output and cost comparison (not paired).
for placement, extra in [('outside',256),('visible',256)]:
    run('opt',opt,'cpu','off',placement,extra,48,f'no-cull-{placement}-{extra}')
# GPU is a separate path: synchronous readback and no CPU camera-frustum culling.
for placement, extra in [('outside',0),('outside',64),('outside',256),('visible',64),('visible',256)]:
    for i in range(2):
        run('opt',opt,'gpu','on',placement,extra,32,f'gpu-{placement}-{extra}-{i}')
# Longer, finite runs; VmRSS sampled by the example, not a leak proof.
run('opt',opt,'cpu','on','visible',64,600,'long-cpu')
run('opt',opt,'gpu','on','visible',64,600,'long-gpu')
(out / 'resultados.json').write_text(json.dumps(records, indent=2))
for placement, extra in [('outside',0),('outside',64),('outside',256),('outside',1024),('visible',64),('visible',256)]:
    group = [r for r in records if r['tag'].startswith(f'cmp-{placement}-{extra}-')]
    diffs = [next(r['median_ms'] for r in group if r['tag'] == f'cmp-{placement}-{extra}-{i}-opt') - next(r['median_ms'] for r in group if r['tag'] == f'cmp-{placement}-{extra}-{i}-base') for i in range(4)]
    print(f'SUMMARY {placement} {extra} paired_deltas_ms={diffs} median_delta={statistics.median(diffs):.6f} unique_images={len(set(r["sha256"] for r in group))}', flush=True)
