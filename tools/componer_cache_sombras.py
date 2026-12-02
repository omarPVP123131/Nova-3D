#!/usr/bin/env python3
"""Compose actual renders from optimizar_sombras (Pillow required)."""
import sys
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
src=Path(sys.argv[1]);dst=Path(sys.argv[2]);dst.mkdir(parents=True,exist_ok=True)
try:
 text=ImageFont.truetype('DejaVuSans.ttf',16);title=ImageFont.truetype('DejaVuSans-Bold.ttf',19)
except OSError:text=title=ImageFont.load_default()
def frame(i):
 img=Image.new('RGB',(800,690),'#10171d');d=ImageDraw.Draw(img);d.text((12,8),'Sombras: regenerar / reutilizar · cámara fija',font=title,fill='#edf3ef')
 for j,(key,label) in enumerate([('cpu-forced','CPU · regenerar'),('cpu-cache','CPU · reutilizar'),('gpu-forced','GPU llvmpipe · regenerar'),('gpu-cache','GPU llvmpipe · reutilizar')]):
  x=12+(j%2)*394;y=56+(j//2)*327;d.text((x,y-22),label,font=text,fill='#d2dad5');img.paste(Image.open(src/f'{key}-{i:02}.png').convert('RGB'),(x,y))
 return img
frames=[frame(i) for i in range(20)]
frames[0].save(dst/'cache-sombras-camara-fija.png')
frames[0].save(dst/'cache-sombras-luz-movil.gif',save_all=True,append_images=frames[1:],duration=120,disposal=2,optimize=False)
