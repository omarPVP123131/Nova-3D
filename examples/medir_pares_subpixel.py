"""Run two already-built CPU benchmark executables in alternating pairs."""
import csv, os, subprocess, sys
from pathlib import Path
base,candidate,out=map(Path,sys.argv[1:4]); env=os.environ.copy();env['RAYON_NUM_THREADS']='2'
with out.open('w',newline='') as f:
    w=csv.writer(f);w.writerow(['pair','objects','variant','frame','ms'])
    for objects in (3,75):
        for pair in range(6):
            order=(('base',base),('candidato',candidate)) if pair%2==0 else (('candidato',candidate),('base',base))
            for label,binary in order:
                p=subprocess.run([str(binary),str(objects)],env=env,check=True,capture_output=True,text=True)
                rows=list(csv.reader(p.stdout.splitlines()))
                if len(rows)!=24: raise ValueError(f'incomplete measurement: {label}, {objects}, pair {pair}')
                for frame,ms in rows:w.writerow([pair,objects,label,frame,ms])
