#!/usr/bin/env python3
"""Compose the real renderer frames; requires Pillow only for this optional tool.
Usage: python tools/crear_visualizacion_cpu_gpu.py FRAMES OUTPUT_DIR
"""
import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

src, out = map(Path, sys.argv[1:3])
out.mkdir(parents=True, exist_ok=True)
paths = sorted(src.glob('cpu-[0-9][0-9][0-9].png'))
if len(paths) < 2:
    raise SystemExit('Faltan fotogramas CPU')
try:
    title = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf', 22)
    note = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 14)
except OSError:
    title = note = ImageFont.load_default()
frames = []
for i, cpu_path in enumerate(paths):
    gpu_path = src / cpu_path.name.replace('cpu-', 'gpu-')
    if not gpu_path.exists():
        raise SystemExit(f'Falta {gpu_path}')
    canvas = Image.new('RGB', (1300, 560), (17, 22, 31))
    draw = ImageDraw.Draw(canvas)
    draw.text((15, 10), 'CPU · mismo fotograma', font=title, fill=(237, 241, 248))
    draw.text((665, 10), 'GPU · llvmpipe (software)', font=title, fill=(237, 241, 248))
    for x, path in [(10, cpu_path), (650, gpu_path)]:
        image = Image.open(path).convert('RGB').resize((640, 480), Image.Resampling.NEAREST)
        canvas.paste(image, (x, 46))
    draw.text((15, 536), f'Cámara y luz fijas · niebla variable · sin snap · 320×240 · cuadro {i+1:02}/{len(paths):02}', font=note, fill=(187, 197, 214))
    frames.append(canvas)
frames[len(frames)//2].save(out/'niebla-cpu-gpu.png')
frames[0].save(out/'niebla-cpu-gpu.gif', save_all=True, append_images=frames[1:], duration=80, loop=0, optimize=True)
print('Wrote screenshot and GIF; frames:', len(frames))
