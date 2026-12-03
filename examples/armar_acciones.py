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
