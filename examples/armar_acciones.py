#!/usr/bin/env python3
"""Make labeled GIFs and before/after PNGs from visualizar_acciones raw output.
Usage: python3 examples/armar_acciones.py FRAMES_DIR OUTPUT_DIR
Requires Pillow. Labels are added outside the unmodified engine frames; GIF
palette conversion is lossy, while the PNG preserves RGB rendering.
"""
from pathlib import Path
import csv
import sys
from PIL import Image, ImageDraw, ImageFont

source, out = map(Path, sys.argv[1:])
out.mkdir(parents=True, exist_ok=True)
try:
    font = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 15)
    small = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 13)
except OSError:
    font = small = ImageFont.load_default()
rows = {}
with (source / 'resultados.csv').open() as f:
    f.readline()
    for row in csv.DictReader(f):
        rows[(row['case'], int(row['frame']))] = row
labels = {'luz': 'LUZ MOVIL', 'objeto': 'OBJETO MOVIL', 'insertar': 'INSERTAR Y RETIRAR OBJETO'}

def panel(case, index):
    a = Image.open(source / f'{case}-cpu-{index:02}.png').convert('RGB')
    b = Image.open(source / f'{case}-gpu-{index:02}.png').convert('RGB')
    canvas = Image.new('RGB', (784, 366), '#141c25')
    d = ImageDraw.Draw(canvas)
    d.text((12, 8), labels[case] + '  |  camara fija  |  niebla y dos sombras', font=font, fill='#f0f4f5')
    d.text((12, 35), 'CPU', font=small, fill='#c6d9e8')
    d.text((404, 35), 'GPU: llvmpipe (software)', font=small, fill='#c6d9e8')
    canvas.paste(a, (4, 55)); canvas.paste(b, (396, 55))
    row = rows[(case, index)]
    state = ('Objeto insertado' if int(row['objects']) == 16 else 'Objeto retirado') if case == 'insertar' else ('Fase de luz ' + row['phase'] if case == 'luz' else 'Posicion horizontal x = ' + row['object_x'])
    d.text((12, 346), f'{state}  |  cuadro {index+1}/24  |  cache verificada frente a regeneracion', font=small, fill='#d4dee4')
    return canvas

for case in labels:
    # Full-color comparison: the actual first and last rendered frames.
    before, after = panel(case, 0), panel(case, 23)
    still = Image.new('RGB', (784, 732), '#141c25')
    still.paste(before, (0, 0)); still.paste(after, (0, 366))
    still.save(out / f'{case}-antes-despues.png', optimize=True)
    indexes = list(range(24)) if case == 'insertar' else list(range(24)) + list(range(22, 0, -1))
    frames = [panel(case, i) for i in indexes]
    # Fixed global palette mitigates color flicker; GIF is only a visual preview.
    pal = frames[0].quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    converted = [f.quantize(palette=pal, dither=Image.Dither.NONE) for f in frames]
    converted[0].save(out / f'{case}.gif', save_all=True, append_images=converted[1:], duration=120, loop=0, optimize=True, disposal=1)
    print(case, 'png=', out / f'{case}-antes-despues.png', 'gif=', out / f'{case}.gif', 'frames=', len(indexes))

# Magnify a fixed crop around the moving crate. Nearest-neighbour enlargement
# exposes actual render pixels; it does not create interpolated texture detail.
closeups = []
for i in list(range(24)) + list(range(22, 0, -1)):
    canvas = Image.new('RGB', (790, 252), '#141c25')
    d = ImageDraw.Draw(canvas)
    d.text((12, 7), 'TEXTURA EN MOVIMIENTO | recorte fijo ampliado 3x', font=font, fill='#f0f4f5')
    for label, name, x in [('CPU', 'cpu', 4), ('GPU: llvmpipe (software)', 'gpu', 396)]:
        d.text((x+8, 31), label, font=small, fill='#c6d9e8')
        img = Image.open(source / f'objeto-{name}-{i:02}.png').convert('RGB')
        crop = img.crop((220, 150, 350, 215)).resize((390, 195), Image.Resampling.NEAREST)
        canvas.paste(crop, (x, 50))
    closeups.append(canvas)
pal = closeups[0].quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
converted = [f.quantize(palette=pal, dither=Image.Dither.NONE) for f in closeups]
converted[0].save(out / 'objeto-detalle.gif', save_all=True, append_images=converted[1:], duration=120, loop=0, optimize=True, disposal=1)
# APNG has full RGB frames; GIF's 256-colour palette is not a faithful pixel reference.
closeups[0].save(out / 'objeto-detalle-apng.png', save_all=True, append_images=closeups[1:], duration=120, loop=0)
print('detalle =', out / 'objeto-detalle.gif', 'APNG=', out / 'objeto-detalle-apng.png', 'frames=', len(closeups))
