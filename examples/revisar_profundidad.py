#!/usr/bin/env python3
"""Compare the same coplanar scene before and after a change.
python3 examples/revisar_profundidad.py OLD_FRAMES NEW_FRAMES OUTPUT.png
The two inputs must come from the original visual scene (commit e02c83c),
the latter rendered after the rasterizer fix but before moving the added box.
"""
from pathlib import Path
import sys
from PIL import Image, ImageDraw, ImageFont
old, new, output = map(Path, sys.argv[1:])
try:
    font = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 15)
except OSError:
    font = ImageFont.load_default()
canvas = Image.new('RGB', (570, 480), '#141c25')
draw = ImageDraw.Draw(canvas)
draw.text((12, 8), 'MISMA GEOMETRIA COPLANAR: comparacion antes y despues', fill='white', font=font)
for row, (label, root) in enumerate([('Antes', old), ('Despues', new)]):
    for col, backend in enumerate(['cpu', 'gpu']):
        x, y = 8 + col * 280, 35 + row * 218
        draw.text((x, y), f'{label} | {backend.upper()}' + (' llvmpipe (software)' if backend == 'gpu' else ''), fill='white', font=font)
        image = Image.open(root / f'insertar-{backend}-12.png').convert('RGB')
        crop = image.crop((65, 145, 195, 240)).resize((260, 190), Image.Resampling.NEAREST)
        canvas.paste(crop, (x, y+22))
canvas.save(output, optimize=True)
