"""Compare captured runs; requires identical GPU frame hashes and state keys."""
import csv, statistics, sys
from pathlib import Path
base, candidate, bench = map(Path,sys.argv[1:4])
def read(p):
    with p.open(newline='') as f: return list(csv.DictReader(f))
a,b=read(base/'frames.csv'),read(candidate/'frames.csv')
def key(row):return (row['width'],row['height'],row['frame'])
A={key(r):r for r in a};B={key(r):r for r in b}
if len(A)!=len(a) or len(B)!=len(b) or A.keys()!=B.keys(): raise ValueError('frames differ or duplicated')
if any((v['gpu_color_hash'],v['gpu_depth_hash'])!=(B[k]['gpu_color_hash'],B[k]['gpu_depth_hash']) for k,v in A.items()): raise ValueError('GPU captures changed; do not compare as paired')
print('Identical GPU hashes in',len(A),'states')
for width in ('320','257','640'):
 keys=[k for k in A if k[0]==width];print('size',width)
 for col in ('coverage_diff','large_depth_error','rgb_sum','rgb_over16'):
  print(col,sum(int(A[k][col]) for k in keys),'->',sum(int(B[k][col]) for k in keys))
 print('max depth',max(float(A[k]['max_depth_error']) for k in keys),'->',max(float(B[k]['max_depth_error']) for k in keys))
EA=read(base/'events.csv');EB=read(candidate/'events.csv')
def event_key(x):return (x['width'],x['height'],x['frame'],x['x'],x['y'])
if len(EA)!=len(EB) or {event_key(x) for x in EA}!={event_key(x) for x in EB}: raise ValueError('event list differs')
print('Old event errors >1e-5:',sum(float(x['depth_error'])>1e-5 for x in EA),'->',sum(float(x['depth_error'])>1e-5 for x in EB))
r=read(bench)
for n in ('3','75'):
 deltas=[];perc=[]
 for pair in sorted({x['pair'] for x in r if x['objects']==n},key=int):
  samples={v:[float(x['ms']) for x in r if x['objects']==n and x['pair']==pair and x['variant']==v] for v in ('base','candidato')}
  if not all(len(x)==24 for x in samples.values()):raise ValueError('incomplete benchmark pair')
  a,b=(statistics.median(samples[x]) for x in ('base','candidato'));deltas.append(b-a);perc.append(100*(b-a)/a)
 print(n,'objects; paired medians delta ms',deltas,'median',statistics.median(deltas),'median %',statistics.median(perc))
