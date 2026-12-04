"""Paired native GPU coverage/near-clipped shared edges."""
import csv,sys
from pathlib import Path
paths=[Path(a) for a in sys.argv[1:]]
def key(r):return tuple(r[k] for k in ('geometry','shift','diagonal','reverse'))
runs=[]
for p in paths:
    with (p/'resultados.csv').open(newline='') as f:r=list(csv.DictReader(f))
    d={key(v):v for v in r}
    if len(d)!=len(r):raise ValueError('duplicate')
    runs.append(d)
for p,r in zip(paths[1:],runs[1:]):
    if r.keys()!=runs[0].keys():raise ValueError('different keys')
    for k in r:
        for h in ('gpu_hash_a','gpu_hash_b','gpu_hash_ab','gpu_hash_ba'):
            if r[k][h]!=runs[0][k][h]:raise ValueError(f'GPU changed: {p} {k} {h}')
print('cases',len(runs[0]),'GPU color/depth hashes match in 4 passes per case')
for p,run in zip(paths,runs):
    print(p.name)
    for m in ('safe_samples','cpu_safe_gaps','gpu_safe_gaps','cpu_overlap','gpu_overlap','cpu_gpu_masks','cpu_order','gpu_order'):
        vals=[int(r[m]) for r in run.values()];print(m,'sum',sum(vals),'cases',sum(v!=0 for v in vals),'max',max(vals))
