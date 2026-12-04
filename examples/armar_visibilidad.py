#!/usr/bin/env python3
"""Annotated crops and isolated triangle masks from diagnostic renders.
Usage: armar_visibilidad.py DIR OUT.png [ADAPTER_LABEL]
At least one depth outlier caused by an isolated nearer triangle missing in the
other route is required; output can contain one or two examples.
"""
import csv, sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
src = Path(sys.argv[1]); output = Path(sys.argv[2]); output.parent.mkdir(parents=True, exist_ok=True)
adapter = sys.argv[3] if len(sys.argv) > 3 else 'adaptador indicado en registro'
rows = list(csv.DictReader(open(src / 'events.csv')))
chosen = []
for r in rows:
    if (int(r['width']), int(r['height'])) != (320, 240): continue
    front = 'cpu' if float(r['cpu_depth']) < float(r['gpu_depth']) else 'gpu'
    other = 'gpu' if front == 'cpu' else 'cpu'
    if r[f'{front}_tri_on_{other}'] != 'false': continue
    if int(r['x']) < 5 or int(r['x']) > 314 or int(r['y']) < 5 or int(r['y']) > 234: continue
    if chosen and int(r['frame']) == int(chosen[0]['frame']): continue
    chosen.append(r)
    if len(chosen) == 2: break
if not chosen: raise SystemExit('No hay eventos adecuados a 320x240 en esta ejecucion; no se genero imagen.')
height = 64 + len(chosen) * 326
canvas = Image.new('RGB', (1320, height), '#141d26'); d = ImageDraw.Draw(canvas)
try:
    font = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 15)
    small = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 13)
except OSError: font = small = ImageFont.load_default()
d.text((10, 8), f'DIFERENCIA DE VISIBILIDAD | {adapter} | CAMARA FIJA | 320 x 240', font=font, fill='white')
for row, r in enumerate(chosen):
    frame = int(r['frame']); x = int(r['x']); y = int(r['y']); base = 40 + row * 326
    front = 'cpu' if float(r['cpu_depth']) < float(r['gpu_depth']) else 'gpu'; tri = r[f'{front}_tri']
    d.text((10, base), f'Estado {frame+1}/24  |  pixel ({x},{y})  |  triangulo mas cercano: {tri} | cubierto solo en {front.upper()}', font=font, fill='white')
    img = Image.open(src / f'cpu-{frame:03}.png').convert('RGB')
    ImageDraw.Draw(img).rectangle((x-6,y-6,x+6,y+6), outline='#ff3030', width=2); canvas.paste(img,(10,base+30))
    d.text((10,base+273), 'Vista completa CPU; recuadro indica el area ampliada.', font=small, fill='#dbe7ff')
    names = (('Color CPU',f'cpu-{frame:03}.png'),('Color GPU',f'gpu-{frame:03}.png'),
             ('Mascara CPU',f'mask-{frame:03}-{x}-{y}-{front}-winner-cpu.png'),('Mascara GPU',f'mask-{frame:03}-{x}-{y}-{front}-winner-gpu.png'))
    for col,(label,filename) in enumerate(names):
        xx = 350+col*238; d.text((xx,base+31),label,font=font,fill='#dbe7ff')
        raw = Image.open(src/filename).convert('RGB'); crop = raw.crop((x-5,y-5,x+6,y+6)).resize((220,220),Image.Resampling.NEAREST)
        ImageDraw.Draw(crop).rectangle((100,100,119,119),outline='#ff3030',width=2); canvas.paste(crop,(xx,base+55))
        if col>=2: d.text((xx,base+280),'blanco = cubierto',font=small,fill='#dbe7ff')
d.text((10,height-16),'Mascaras: triangulo aislado, no escena completa. El pixel rojo se cubre en una ruta y no en la otra.',font=small,fill='white')
canvas.save(output)
