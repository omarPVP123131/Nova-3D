#!/usr/bin/env python3
"""Compose camera-fixed real render captures; APNG RGB is verified lossless.
Usage: armar_sesgo_profundidad.py CAPTURE_DIR OUTPUT_DIR
"""
from PIL import Image,ImageDraw,ImageFont
from pathlib import Path
import sys
source,out=map(Path,sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
try: font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',14)
except OSError: font=ImageFont.load_default()
frames=[]
for i in range(24):
    canvas=Image.new('RGB',(652,602),'#141c25');d=ImageDraw.Draw(canvas)
    d.text((8,5),'TEXTURA SOBRE PLANO INCLINADO | camara fija',font=font,fill='white')
    d.text((8,28),'CPU',font=font,fill='#d6e7fa');d.text((336,28),'GPU: llvmpipe software',font=font,fill='#d6e7fa')
    d.text((8,50),'Sin ajuste: superficies coplanares',font=font,fill='#d6e7fa')
    for col,mode in enumerate(('cpu','gpu')):canvas.paste(Image.open(source/f'sin-{mode}-{i:03}.png').convert('RGB'),(4+col*328,70))
    d.text((8,317),'Con ajuste en la textura | verde realmente mas cerca',font=font,fill='#d6e7fa')
    for col,mode in enumerate(('cpu','gpu')):canvas.paste(Image.open(source/f'con-{mode}-{i:03}.png').convert('RGB'),(4+col*328,337))
    d.text((8,582),f'Estado {i+1}/24 | ajuste opcional: -0,00003 profundidad normalizada',font=font,fill='#d6e7fa')
    frames.append(canvas)
seq=[frames[i] for i in list(range(24))+list(range(22,0,-1))]
seq[0].save(out/'sesgo-profundidad.png',save_all=True,append_images=seq[1:],duration=120,loop=0,format='PNG')
pal=seq[0].quantize(colors=256,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
gif=[f.quantize(palette=pal,dither=Image.Dither.NONE) for f in seq]
gif[0].save(out/'sesgo-profundidad.gif',save_all=True,append_images=gif[1:],duration=120,loop=0,optimize=True,disposal=1)
with Image.open(out/'sesgo-profundidad.png') as apng:
    assert apng.n_frames==len(seq)
    for i,expected in enumerate(seq):apng.seek(i);assert apng.convert('RGB').tobytes()==expected.tobytes(),i
print('46 cuadros APNG exactos RGB; GIF usa paleta limitada')
