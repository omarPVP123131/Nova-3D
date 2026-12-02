#!/usr/bin/env python3
"""Compose real frames: python tools/componer_materiales_retro.py FRAMES OUTPUT_DIR"""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont,ImageChops
import sys
src,out=map(Path,sys.argv[1:3]);out.mkdir(parents=True,exist_ok=True)
try:
    title=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',20)
    note=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',14)
except OSError: title=note=ImageFont.load_default()
def load(n):
    im=Image.open(src/n).convert('RGB')
    if im.size!=(384,288): raise ValueError(n)
    return im

def panel(a,b,left,right,footer):
    canvas=Image.new('RGB',(1176,494),(19,24,28));d=ImageDraw.Draw(canvas)
    d.text((12,8),left,font=title,fill=(235,240,238));d.text((600,8),right,font=title,fill=(235,240,238))
    canvas.paste(a.resize((576,432),Image.Resampling.NEAREST),(8,38));canvas.paste(b.resize((576,432),Image.Resampling.NEAREST),(592,38))
    d.text((12,475),footer,font=note,fill=(193,204,201));return canvas

frames=[]
for i in range(24):
    frames.append(panel(load(f'cpu-{i:02}.png'),load(f'gpu-{i:02}.png'),'CPU','GPU · llvmpipe (software)',f'Cámara fija · luz móvil · texturas 64 × 64 · niebla + sombras · cuadro {i+1:02}/24'))
assert ImageChops.difference(load('cpu-00.png'),load('cpu-12.png')).getbbox() is not None
assert ImageChops.difference(load('cpu-00.png'),load('cpu-sin-texturas.png')).getbbox() is not None
frames[0].save(out/'materiales-retro-cpu-gpu.png')
frames[0].save(out/'materiales-retro-cpu-gpu.gif',save_all=True,append_images=frames[1:],duration=120,loop=0,optimize=True)
panel(load('cpu-sin-texturas.png'),load('cpu-00.png'),'CPU · sin texturas','CPU · texturas pixel art','Misma escena, luz, niebla y sombras · sin snap · 384 × 288').save(out/'materiales-antes-despues.png')
print('24 frames, 120 ms; comparison CPU/GPU and without textures')
