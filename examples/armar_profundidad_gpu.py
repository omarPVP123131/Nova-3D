#!/usr/bin/env python3
"""Create a labelled depth diagnostic from real captures; grayscale is remapped."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import sys
src = Path(sys.argv[1]); out = Path(sys.argv[2]); out.parent.mkdir(parents=True, exist_ok=True)
canvas = Image.new('RGB', (970, 564), '#141d26'); d = ImageDraw.Draw(canvas)
try: font = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 13)
except OSError: font = ImageFont.load_default()
d.text((8, 5), 'PROFUNDIDAD REAL OFFSCREEN | camara fija | 320 x 240 | GPU Vulkan llvmpipe software', font=font, fill='white')
for y, kind in enumerate(('color', 'depth')):
    for x, device in enumerate(('cpu', 'gpu')):
        dx = 6 + x * 324; label_y = 27 + y * 262; image_y = label_y + 18
        d.text((dx, label_y), f'{device.upper()} - {"color" if kind == "color" else "profundidad"}', font=font, fill='#d9e5ff')
        canvas.paste(Image.open(src / f'{device}-{kind}.png').convert('RGB'), (dx, image_y))
d.text((660, 320), 'Mapa de profundidad:', font=font, fill='white')
d.text((660, 345), 'ventana fija [0,97, 1]', font=font, fill='white')
d.text((660, 369), 'mas claro = mas cercano', font=font, fill='white')
d.text((660, 393), 'negro = fondo o lejos', font=font, fill='white')
d.text((660, 417), 'Profundidad no lineal.', font=font, fill='white')
d.text((8, 545), 'Grises remapeados para visualizar profundidad; no son la imagen en color original.', font=font, fill='white')
canvas.save(out)
