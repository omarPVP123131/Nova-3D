#!/usr/bin/env python3
"""Compose real captures; Pillow required only for this optional tool."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import sys
source = Path(sys.argv[1]); out = Path(sys.argv[2]); out.mkdir(parents=True, exist_ok=True)
try:
    text = ImageFont.truetype('DejaVuSans.ttf', 16)
    title = ImageFont.truetype('DejaVuSans-Bold.ttf', 19)
except OSError:
    text = title = ImageFont.load_default()

def frame(i):
    image = Image.new('RGB', (800,690), '#10171d'); draw = ImageDraw.Draw(image)
    draw.text((12,8),'Suelo: mipmaps bilineales / filtro oblicuo 4x',font=title,fill='#eef2ef')
    entries = [('cpu-normal','CPU · mipmaps'), ('cpu-aniso','CPU · mipmaps + filtro 4x'), ('gpu-normal','GPU llvmpipe · mipmaps'), ('gpu-aniso','GPU llvmpipe · mipmaps + filtro 4x')]
    for j,(key,label) in enumerate(entries):
        x=12+(j%2)*394; y=56+(j//2)*327
        draw.text((x,y-22),label,font=text,fill='#d2dad5')
        image.paste(Image.open(source / f'{key}-{i:02}.png').convert('RGB'), (x,y))
    return image
frames=[frame(i) for i in range(20)]
frames[0].save(out / 'suelo-pulido-camara-fija.png')
frames[0].save(out / 'suelo-pulido-movimiento-recto.gif',save_all=True,append_images=frames[1:],duration=120,disposal=2,optimize=False)
