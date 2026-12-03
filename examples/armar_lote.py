#!/usr/bin/env python3
"""Create evidence from visualizar_lote_validado raw PNGs (Pillow required).
python3 examples/armar_lote.py FRAMES OUTPUT_DIR
"""
import csv,sys
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
source,out=map(Path,sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
try:
    font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',14)
except OSError:font=ImageFont.load_default()
with (source/'resultados.csv').open() as f:
    f.readline(); rows=list(csv.DictReader(f))
frames=[]
for i in range(24):
    canvas=Image.new('RGB',(1176,360),'#141c25');d=ImageDraw.Draw(canvas)
    d.text((10,6),'CAJA MOVIDA DENTRO DEL LOTE | camara fija | GPU: llvmpipe por software',font=font,fill='white')
    for name,label,x in [('cpu','CPU',4),('validado','GPU: lote validado',396),('sin-lote','GPU: reconstruccion',788)]:
        d.text((x+5,32),label,font=font,fill='#c6d9e8')
        img=Image.open(source/f'{name}-{i:02}.png').convert('RGB');canvas.paste(img,(x,53))
    row=rows[i]
    state='caja adicional insertada' if row['extra']=='true' else 'sin caja adicional'
    d.text((10,344),f"Cuadro {i+1}/24 | {state} | GPU validado vs reconstruccion: {row['gpu_checked_vs_fresh_diff_pixels']} pixeles distintos",font=font,fill='#d4dee4')
    frames.append(canvas)
pal=frames[0].quantize(colors=256,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
gifs=[frame.quantize(palette=pal,dither=Image.Dither.NONE) for frame in frames]
gifs[0].save(out/'lote-dinamico.gif',save_all=True,append_images=gifs[1:],duration=140,loop=0,optimize=True,disposal=1)
comparison=Image.new('RGB',(1176,1080));
for row,i in enumerate((0,10,20)):comparison.paste(frames[i],(0,row*360))
comparison.save(out/'lote-dinamico-estados.png',optimize=True)
print('24 frames; PNG preserves original RGB, GIF is palettized')
