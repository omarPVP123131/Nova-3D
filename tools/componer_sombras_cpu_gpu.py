#!/usr/bin/env python3
"""Compose CPU/GPU real frames. python tools/componer_sombras_cpu_gpu.py INPUT OUTPUT"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont, ImageChops
import sys
src, out = map(Path,sys.argv[1:3]);out.mkdir(parents=True,exist_ok=True)
try:
    title=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',20)
    note=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',14)
except OSError: title=note=ImageFont.load_default()
def load(name):
    im=Image.open(src/name).convert('RGB')
    if im.size!=(320,240): raise ValueError(name)
    return im

def panel(a,b,ta,tb,foot):
    canvas=Image.new('RGB',(984,428),(19,25,30));draw=ImageDraw.Draw(canvas)
    draw.text((12,8),ta,font=title,fill=(238,241,242));draw.text((500,8),tb,font=title,fill=(238,241,242))
    canvas.paste(a.resize((480,360),Image.Resampling.NEAREST),(8,36));canvas.paste(b.resize((480,360),Image.Resampling.NEAREST),(496,36));
    draw.text((12,405),foot,font=note,fill=(190,200,205));return canvas
frames=[]
for i in range(24):
    frames.append(panel(load(f'cpu-{i:02}.png'),load(f'gpu-{i:02}.png'),'CPU · mapa CPU','GPU · mapa GPU / llvmpipe',f'Cámara fija · luz puntual móvil · mapa 256 × 256 · cuadro {i+1:02}/24'))
assert ImageChops.difference(load('cpu-00.png'),load('cpu-off.png')).getbbox()
assert ImageChops.difference(load('cpu-06.png'),load('cpu-18.png')).getbbox()
frames[18].save(out/'sombras-dinamicas-cpu-gpu.png')
frames[0].save(out/'sombras-dinamicas-cpu-gpu.gif',save_all=True,append_images=frames[1:],duration=120,loop=0,optimize=True)
panel(load('cpu-off.png'),load('cpu-00.png'),'CPU · sombras apagadas','CPU · sombras activadas','Misma escena, cámara y luz · mapa único en perspectiva').save(out/'sombras-antes-despues.png')
print('24 frames, 120 ms, 320×240, comparación y control de sombras')
