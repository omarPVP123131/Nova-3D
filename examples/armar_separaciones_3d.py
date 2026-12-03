#!/usr/bin/env python3
"""Create actual CPU/GPU animation: exact coplanarity vs 0.01 separation.
Usage: armar_separaciones_3d.py CAPTURE_DIR OUTPUT_DIR
"""
from PIL import Image,ImageDraw,ImageFont
from pathlib import Path
import sys
source,out=map(Path,sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
try: font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',14)
except OSError: font=ImageFont.load_default()
frames=[]
for i in range(24):
    img=Image.new('RGB',(652,598),'#141c25');d=ImageDraw.Draw(img)
    d.text((8,5),'PLANOS INCLINADOS 3D | camara fija',font=font,fill='white')
    d.text((8,28),'CPU',font=font,fill='#d6e7fa');d.text((336,28),'GPU: llvmpipe software',font=font,fill='#d6e7fa')
    d.text((8,50),'Coplanar: orden no garantizado',font=font,fill='#d6e7fa')
    for col,mode in enumerate(('cpu','gpu')):img.paste(Image.open(source/f'coplanar-{mode}-{i:03}.png').convert('RGB'),(4+col*328,70))
    d.text((8,317),'Separacion 0.01: plano azul delante',font=font,fill='#d6e7fa')
    for col,mode in enumerate(('cpu','gpu')):img.paste(Image.open(source/f'near-{mode}-{i:03}.png').convert('RGB'),(4+col*328,337))
    d.text((8,580),f'Estado {i+1}/24 | sin sombras ni niebla',font=font,fill='#d6e7fa')
    frames.append(img)
seq=[frames[i] for i in list(range(24))+list(range(22,0,-1))]
seq[0].save(out/'planos-separacion.png',save_all=True,append_images=seq[1:],duration=120,loop=0,format='PNG')
p=seq[0].quantize(colors=256,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
gif=[im.quantize(palette=p,dither=Image.Dither.NONE) for im in seq];gif[0].save(out/'planos-separacion.gif',save_all=True,append_images=gif[1:],duration=120,loop=0,optimize=True,disposal=1)
with Image.open(out/'planos-separacion.png') as apng:
    assert apng.n_frames==len(seq)
    for i,f in enumerate(seq):apng.seek(i);assert apng.convert('RGB').tobytes()==f.tobytes()
print('46 cuadros APNG verificados RGB; GIF limitado a 256 colores')
