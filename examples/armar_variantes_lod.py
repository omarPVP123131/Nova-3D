#!/usr/bin/env python3
"""Show actual CPU/base/LOD/grad frames and amplified differences vs CPU.
Usage: armar_variantes_lod.py BASE LOD GRAD OUT
APNG RGB is verified lossless; GIF uses a limited palette.
"""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont,ImageChops
import sys
base,lod,grad,out=map(Path,sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
try:font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13)
except OSError:font=ImageFont.load_default()
for name,title in [('uv_repetida-bilinear-mips','UV repetida en movimiento | bilineal + mipmaps'),('distancia-nearest-mips','Distancia variable | nearest + mipmaps')]:
 frames=[]
 for i in range(24):
  def img(d,mode):return Image.open(d/f'{name}-{mode}-{i:03}.png').convert('RGB')
  cpu=img(base,'cpu');original=img(base,'gpu');explicit=img(lod,'gpu');gradient=img(grad,'gpu')
  canvas=Image.new('RGB',(1044,476),'#111b24');draw=ImageDraw.Draw(canvas)
  draw.text((8,5),title+' | camara fija | render 256 x 192',font=font,fill='white')
  for x,label in [(4,'CPU'),(264,'GPU: implicito actual'),(524,'GPU: LOD explicito'),(784,'GPU: gradientes')]:draw.text((x,26),label,font=font,fill='#d9e8f3')
  for x,im in [(4,cpu),(264,original),(524,explicit),(784,gradient)]:canvas.paste(im,(x,46))
  for x,label in [(264,'Error GPU implicito - CPU x16'),(524,'Error LOD explicito - CPU x16'),(784,'Error gradientes - CPU x16')]:draw.text((x,247),label,font=font,fill='#d9e8f3')
  for x,im in [(264,original),(524,explicit),(784,gradient)]:canvas.paste(ImageChops.difference(cpu,im).point(lambda v:min(255,v*16)),(x,267))
  for y,text in [(278,'Abajo: error amplificado 16x.'),(303,'Negro = diferencia cero.'),(333,'GPU es llvmpipe software.'),(358,'Las dos candidatas no estan'),(378,'aplicadas en el motor.'),(414,f'Estado {i+1}/24')]:draw.text((8,y),text,font=font,fill='white')
  frames.append(canvas)
 seq=[frames[i] for i in list(range(24))+list(range(22,0,-1))]
 png=out/f'{name}.png';seq[0].save(png,format='PNG',save_all=True,append_images=seq[1:],duration=130,loop=0)
 with Image.open(png) as z:
  assert z.n_frames==len(seq)
  for i,f in enumerate(seq):z.seek(i);assert z.convert('RGB').tobytes()==f.tobytes()
 pal=seq[0].quantize(colors=256,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
 gif=[f.quantize(palette=pal,dither=Image.Dither.NONE) for f in seq]
 gif[0].save(out/f'{name}.gif',save_all=True,append_images=gif[1:],duration=130,loop=0,optimize=True,disposal=1)
 print(name,'APNG: 46 cuadros RGB verificados; GIF: paleta limitada')
