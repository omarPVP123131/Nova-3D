#!/usr/bin/env python3
"""Build two comparison GIFs from the PNG triplets produced by retro_animacion.
Requires Pillow (`python -m pip install pillow`). Arguments: PNG directory, output directory.
"""
import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

indir = Path(sys.argv[1] if len(sys.argv) > 1 else 'frames-retro')
outdir = Path(sys.argv[2] if len(sys.argv) > 2 else '.')
outdir.mkdir(parents=True, exist_ok=True)
count, ms = 60, 80

def load(stem, i):
    image = Image.open(indir / f'{stem}-{i:03}.png').convert('RGB')
    if image.size != (320, 240):
        raise ValueError(f'Unexpected size {image.size}')
    return image

def font(size):
    for path in ('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf', 'C:/Windows/Fonts/arialbd.ttf', '/System/Library/Fonts/Supplemental/Arial Bold.ttf'):
        try: return ImageFont.truetype(path, size)
        except OSError: pass
    return ImageFont.load_default()

# One fixed palette for all frames in each GIF: avoids extra palette-flicker.
def save_gif(path, frames):
    samples = Image.new('RGB', (frames[0].width // 2, (frames[0].height // 2) * 6))
    for j, frame in enumerate(frames[::10][:6]):
        samples.paste(frame.resize((samples.width, frames[0].height // 2), Image.Resampling.NEAREST), (0, j * (frames[0].height // 2)))
    palette = samples.quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    palframes = [im.quantize(palette=palette, dither=Image.Dither.NONE) for im in frames]
    palframes[0].save(path, save_all=True, append_images=palframes[1:], duration=ms, loop=0, optimize=True, disposal=2)
    print(f'{path} | {len(palframes)} frames | {len(palframes)*ms/1000:.1f}s')

def frame_compare(i):
    canvas = Image.new('RGB', (1320, 545), (12, 18, 22))
    draw = ImageDraw.Draw(canvas)
    f = font(21)
    draw.text((20, 15), '01  PS1 CLASICA', font=f, fill=(232, 186, 110))
    draw.text((680, 15), '02  RETRO LIMPIA', font=f, fill=(134, 197, 198))
    canvas.paste(load('clasica', i).resize((640,480), Image.Resampling.NEAREST), (20, 50))
    canvas.paste(load('limpia', i).resize((640,480), Image.Resampling.NEAREST), (680, 50))
    return canvas

def frame_isolated(i):
    canvas = Image.new('RGB', (1320, 545), (12, 18, 22))
    draw = ImageDraw.Draw(canvas)
    f=font(18)
    draw.text((20, 15), 'CON AJUSTE DE VERTICES', font=f, fill=(232, 186, 110))
    draw.text((680, 15), 'SIN AJUSTE DE VERTICES', font=f, fill=(134, 197, 198))
    # Both use the classic look. The camera, texture filter and dithering match.
    canvas.paste(load('clasica', i).resize((640,480), Image.Resampling.NEAREST), (20, 50))
    canvas.paste(load('clasica-sin-ajuste', i).resize((640,480), Image.Resampling.NEAREST), (680, 50))
    return canvas

save_gif(outdir / 'comparativa-estilos-ps1.gif', [frame_compare(i) for i in range(count)])
save_gif(outdir / 'temblor-vertices-aislado.gif', [frame_isolated(i) for i in range(count)])
