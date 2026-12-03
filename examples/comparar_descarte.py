#!/usr/bin/env python3
"""Sequential paired culling benchmark. Usage: python3 examples/comparar_descarte.py BINARY OUTPUT_DIR"""
import hashlib, json, os, pathlib, re, statistics, subprocess, sys

binary, directory = sys.argv[1:]
out = pathlib.Path(directory)
out.mkdir(parents=True, exist_ok=True)
env = dict(os.environ)
env.setdefault('RAYON_NUM_THREADS', '2')
records = []
for placement, extra in [('outside',0),('outside',256),('outside',1024),('visible',256)]:
    for pair in range(4):
        for state in (['off','on'] if pair % 2 == 0 else ['on','off']):
            tag = f'{placement}-{extra}-{pair}-{state}'
            png = out / (tag + '.png')
            cmd = [binary,'cpu',state,placement,str(extra),'64',str(png)]
            p = subprocess.run(cmd, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=True)
            (out / (tag + '.log')).write_text(p.stdout)
            m = re.search(r'median_ms=([\d.]+) p90_ms=([\d.]+)', p.stdout)
            if not m: raise ValueError('missing timing: ' + tag)
            records.append(dict(tag=tag,median_ms=float(m[1]),p90_ms=float(m[2]),sha256=hashlib.sha256(png.read_bytes()).hexdigest()))
            print(tag, p.stdout.strip().replace('\n',' | '), flush=True)
    group = [r for r in records if r['tag'].startswith(f'{placement}-{extra}-')]
    diffs = [next(r['median_ms'] for r in group if r['tag']==f'{placement}-{extra}-{i}-on') - next(r['median_ms'] for r in group if r['tag']==f'{placement}-{extra}-{i}-off') for i in range(4)]
    print(f'SUMMARY {placement} {extra} on_minus_off_ms={diffs} median={statistics.median(diffs):.6f} unique_images={len(set(r["sha256"] for r in group))}',flush=True)
(out / 'resultados.json').write_text(json.dumps(records,indent=2))
