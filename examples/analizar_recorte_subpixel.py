"""Summarize paired capture CSVs; hashes bind color/depth to GPU reference."""
import csv, sys
from pathlib import Path
base, candidate = map(Path,sys.argv[1:3])
def read(path):
    with path.open(newline='') as f: return list(csv.DictReader(f))
for kind in ('near','tiny'):
    before,after=read(base/f'{kind}.csv'),read(candidate/f'{kind}.csv')
    keys=('left','right','offset','diagonal','reverse') if kind=='near' else ('size','offset','reverse')
    hashes=('gpu_hash_a','gpu_hash_b','gpu_hash_ab','gpu_hash_ba') if kind=='near' else ('gpu_hash',)
    def key(row):return tuple(row[k] for k in keys)
    a={key(x):x for x in before};b={key(x):x for x in after}
    if len(a)!=len(before) or len(b)!=len(after) or a.keys()!=b.keys():raise ValueError('missing or duplicate cases')
    for k in a:
        if any(a[k][h]!=b[k][h] for h in hashes):raise ValueError(f'GPU reference changed in {k}')
    print(f'{kind}: {len(a)} cases, {len(a)*len(hashes)} matching GPU color/depth hashes')
    cols=('safe_samples','cpu_safe_gaps','gpu_safe_gaps','cpu_overlap','gpu_overlap','cpu_gpu_masks','cpu_order_pixels','gpu_order_pixels') if kind=='near' else ('cpu_pixels','gpu_pixels','mask_diff')
    for col in cols:
        av=[int(v[col]) for v in a.values()];bv=[int(v[col]) for v in b.values()]
        print(f'{col}: sum {sum(av)} -> {sum(bv)}, nonzero cases {sum(x!=0 for x in av)} -> {sum(x!=0 for x in bv)}, max {max(av)} -> {max(bv)}')
