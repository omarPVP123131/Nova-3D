#!/usr/bin/env python3
"""Create comparisons from actual camera-clip captures (APNG verified RGB).
Usage: armar_sesgo_recorte.py CAPTURE_DIR OUTPUT_DIR
"""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import sys
src,out=map(Path,sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
try:font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13)
except OSError:font=ImageFont.load_default()
for projection in ('perspectiva','ortho'):
 for plane in ('cercano','lejano'):
  frames=[]
  for i in range(24):
   canvas=Image.new('RGB',(784,474),'#141d26');d=ImageDraw.Draw(canvas)
   d.text((6,5),f'{projection.upper()} | PLANO {plane.upper()} | camara fija | niebla activada',font=font,fill='white')
   for j,name in enumerate(('sesgo -0,001','sesgo 0','sesgo +0,001')):d.text((4+260*j,26),name,font=font,fill='#d6e7fa')
   for row,device in enumerate(('cpu','gpu')):
    for j in range(3):canvas.paste(Image.open(src/f'{projection}-{plane}-b{j}-{device}-{i:03}.png').convert('RGB'),(4+260*j,46+row*202))
   d.text((8,452),f'CPU arriba | GPU llvmpipe software abajo | objeto se desplaza en profundidad | estado {i+1}/24',font=font,fill='white')
   frames.append(canvas)
  seq=[frames[i] for i in list(range(24))+list(range(22,0,-1))];name=f'{projection}-{plane}'
  png=out/f'{name}.png';seq[0].save(png,format='PNG',save_all=True,append_images=seq[1:],duration=140,loop=0)
  with Image.open(png) as z:
   assert z.n_frames==len(seq)
   for i,f in enumerate(seq):z.seek(i);assert z.convert('RGB').tobytes()==f.tobytes()
  pal=seq[0].quantize(colors=256,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
  gif=[f.quantize(palette=pal,dither=Image.Dither.NONE) for f in seq];gif[0].save(out/f'{name}.gif',save_all=True,append_images=gif[1:],duration=140,loop=0,optimize=True,disposal=1)
  print(name,'APNG: 46 RGB verificados; GIF: paleta limitada')
