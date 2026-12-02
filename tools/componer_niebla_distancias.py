#!/usr/bin/env python3
"""Comparación reproducible a partir de frames reales de niebla_distancias.
Uso: python tools/componer_niebla_distancias.py FRAMES DIRECTORIO_SALIDA
Pillow solo es necesario para componer estas imágenes, no para el motor.
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont, ImageChops
import sys

source, out = map(Path, sys.argv[1:3])
out.mkdir(parents=True, exist_ok=True)
try:
    title = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf', 20)
    sub = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 14)
except OSError:
    title = sub = ImageFont.load_default()

def frame(label, i):
    image = Image.open(source / f'{label}-{i:02}.png').convert('RGB')
    if image.size != (480,270): raise ValueError('Resolución inesperada')
    return image

def panel(left, right, ltitle, rtitle, footer):
    canvas=Image.new('RGB',(992,332),(20,25,29));d=ImageDraw.Draw(canvas)
    d.text((12,9),ltitle,font=title,fill=(235,240,239))
    d.text((508,9),rtitle,font=title,fill=(235,240,239))
    canvas.paste(left,(8,41));canvas.paste(right,(504,41))
    d.text((12,315),footer,font=sub,fill=(194,204,201))
    return canvas

# Same renderer and scene; only the fog setting changes.
clean=frame('cpu',0); fog=frame('cpu',24)
assert ImageChops.difference(clean,fog).getbbox() is not None
panel(clean,fog,'CPU · sin niebla','CPU · con niebla',
      'Misma cámara y luz · niebla por distancia, no volumétrica · 480 × 270').save(out/'niebla-distancia-antes-despues.png')
images=[]
for i in list(range(25))+list(range(23,0,-1)):
    images.append(panel(frame('cpu',i),frame('gpu',i),'CPU','GPU · llvmpipe (software)',
        f'Cámara y luz fijas · solo cambia la intensidad de niebla · fotograma {i:02}/24'))
images[0].save(out/'niebla-distancia-cpu-gpu.gif',save_all=True,append_images=images[1:],duration=140,loop=0,optimize=True)
print(f'Comparativa PNG y GIF: {len(images)} cuadros, 140 ms por cuadro')
