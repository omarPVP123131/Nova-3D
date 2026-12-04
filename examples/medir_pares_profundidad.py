"""Paired alternating benchmark: 6 pairs, 24 post-warmup renders each."""
import csv, os, statistics, subprocess, sys
from pathlib import Path
base,candidate,out=map(Path,sys.argv[1:4]); env=os.environ.copy();env['RAYON_NUM_THREADS']='2'
with out.open('w',newline='') as f:
    w=csv.writer(f);w.writerow(['pair','size','variant','frame','ms'])
    for size in (256,512):
        for pair in range(6):
            order=(('base',base),('directo',candidate)) if pair%2==0 else (('directo',candidate),('base',base))
            for label,binary in order:
                p=subprocess.run([str(binary),str(size)],env=env,check=True,capture_output=True,text=True)
                rows=list(csv.reader(p.stdout.splitlines()))
                if len(rows)!=24: raise ValueError(f'incomplete measurement {label} {size} {pair}')
                for frame,ms in rows:w.writerow([pair,size,label,frame,ms])
for size in ('256','512'):
    with out.open(newline='') as f: data=list(csv.DictReader(f))
    d=[]; b=[]; c=[]
    for pair in range(6):
        x=[r for r in data if r['size']==size and r['pair']==str(pair)]
        old=statistics.median(float(r['ms']) for r in x if r['variant']=='base');new=statistics.median(float(r['ms']) for r in x if r['variant']=='directo')
        b.append(old);c.append(new);d.append(new-old)
    print(size, 'base medians',b,'direct medians',c,'paired deltas',d,'median delta',statistics.median(d))
