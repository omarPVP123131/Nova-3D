#!/usr/bin/env python3
"""Visual evidence of coplanar depth; all images originate in the renderer.
Usage: armar_coplanar_3d.py BEFORE AFTER OUT
Requires Pillow. GIF palette is limited; APNG preserves RGB.
"""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import sys
before,after,out=map(Path,sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
try: font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',14)
except OSError: font=ImageFont.load_default()
frames=[]
for i in range(24):
    canvas=Image.new('RGB',(984,312),'#141c25');d=ImageDraw.Draw(canvas)
    d.text((8,5),'PLANOS INCLINADOS | movimiento lateral | camara fija',font=font,fill='white')
    for j,(title,path) in enumerate([('CPU antes',before/f'coplanar-cpu-{i:03}.png'),('CPU candidato descartado',after/f'coplanar-cpu-{i:03}.png'),('GPU llvmpipe software',after/f'coplanar-gpu-{i:03}.png')]):
        d.text((8+j*328,27),title,font=font,fill='#c6d9e8');canvas.paste(Image.open(path).convert('RGB'),(4+j*328,50))
    d.text((8,295),f'Estado {i+1}/24 | profundidad igual: empate sin orden garantizado',font=font,fill='#d4dee4')
    frames.append(canvas)
seq=[frames[i] for i in list(range(24))+list(range(22,0,-1))]
seq[0].save(out/'coplanar-3d.png',save_all=True,append_images=seq[1:],duration=120,loop=0,format='PNG')
pal=seq[0].quantize(colors=256,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
gif=[im.quantize(palette=pal,dither=Image.Dither.NONE) for im in seq]
gif[0].save(out/'coplanar-3d.gif',save_all=True,append_images=gif[1:],duration=120,loop=0,optimize=True,disposal=1)
with Image.open(out/'coplanar-3d.png') as apng:
    assert apng.n_frames==len(seq)
    for i,frame in enumerate(seq):
        apng.seek(i);assert apng.convert('RGB').tobytes()==frame.tobytes(),i
print('APNG RGB exacto, 46 cuadros; GIF de 256 colores')
