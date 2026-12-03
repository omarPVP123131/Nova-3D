#!/usr/bin/env python3
"""Summarize interior and temporal differences for base, LOD and gradients.
Usage: resumir_variantes_lod.py BASE_CAPTURE LOD_CAPTURE GRAD_CAPTURE
"""
import csv,sys
from statistics import median
from pathlib import Path
names=['base','lod','grad'];data={n:list(csv.DictReader((Path(p)/'resultados.csv').open())) for n,p in zip(names,sys.argv[1:])}
for case in ('traslacion','giro','distancia','uv_repetida'):
 for filt in ('Nearest','Bilinear'):
  for mip in ('false','true'):
   print(case,filt,mip,end=' ')
   for name in names:
    a=[r for r in data[name] if r['case']==case and r['filter']==filt and r['mips']==mip];assert len(a)==24
    def mm(k,temporal=False):
     v=[float(r[k]) for r in a if not temporal or int(r['frame'])>0];return (round(median(v),4),round(max(v),4))
    print(name,'interior',mm('interior_mean_rgb'),'int>24',mm('interior_over24'),'bordes>24',mm('edge_over24'),'temporal',mm('temporal_mean_delta_error',True),end=' | ')
   print()
