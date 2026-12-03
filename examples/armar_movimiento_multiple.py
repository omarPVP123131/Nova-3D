#!/usr/bin/env python3
"""Create fixed-camera CPU/GPU GIF and RGB stills from the benchmark capture.
Usage: armar_movimiento_multiple CPU_DIR GPU_FULL_DIR GPU_SUFFIX_DIR OUTPUT_DIR
"""
from pathlib import Path
import sys
from PIL import Image, ImageDraw, ImageFont, ImageChops
cpu,full,suffix,out=map(Path,sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
try: font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',14)
except OSError: font=ImageFont.load_default()
frames=[]
for i in range(24):
    name=f'frame-{i:03}.png'
    a=Image.open(cpu/name).convert('RGB'); b=Image.open(suffix/name).convert('RGB'); ref=Image.open(full/name).convert('RGB')
    if ImageChops.difference(b,ref).getbbox():raise AssertionError('GPU full vs suffix differs at '+str(i))
    canvas=Image.new('RGB',(784,366),'#141c25');draw=ImageDraw.Draw(canvas)
    draw.text((10,7),'8 OBJETOS Y 2 LUCES MOVILES | camara fija',font=font,fill='#f3f6f7')
    draw.text((10,32),'CPU',font=font,fill='#c6d9e8');draw.text((402,32),'GPU: llvmpipe por software',font=font,fill='#c6d9e8')
    canvas.paste(a,(4,55));canvas.paste(b,(396,55))
    draw.text((10,346),f'Estado {i+1}/24 | sombras PCF3 y niebla | comparacion GPU: igual RGB',font=font,fill='#d4dee4')
    frames.append(canvas)
indexes=list(range(24))+list(range(22,0,-1));show=[frames[i] for i in indexes]
pal=show[0].quantize(colors=256,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
gifs=[f.quantize(palette=pal,dither=Image.Dither.NONE) for f in show]
gifs[0].save(out/'movimiento-multiple.gif',save_all=True,append_images=gifs[1:],duration=120,loop=0,optimize=True,disposal=1)
canvas=Image.new('RGB',(784,1098))
for row,i in enumerate((0,11,23)):canvas.paste(frames[i],(0,row*366))
canvas.save(out/'movimiento-multiple-estados.png',optimize=True)
print('24 estados GPU iguales; GIF 46 frames; PNG conserva RGB')
