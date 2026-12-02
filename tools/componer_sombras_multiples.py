#!/usr/bin/env python3
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import sys
source=Path(sys.argv[1]);out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
try:
 text=ImageFont.truetype('DejaVuSans.ttf',16);title=ImageFont.truetype('DejaVuSans-Bold.ttf',19)
except OSError:text=title=ImageFont.load_default()
def frame(i):
 image=Image.new('RGB',(800,690),'#10171d');d=ImageDraw.Draw(image);d.text((12,8),'Sombras de dos luces · cámara fija',font=title,fill='#eef2ef')
 for j,(key,label) in enumerate([('cpu-off','CPU · sin sombras'),('cpu-on','CPU · dos sombras'),('gpu-off','GPU llvmpipe · sin sombras'),('gpu-on','GPU llvmpipe · dos sombras')]):
  x=12+(j%2)*394;y=56+(j//2)*327;d.text((x,y-22),label,font=text,fill='#d2dad5');image.paste(Image.open(source/f'{key}-{i:02}.png').convert('RGB'),(x,y))
 return image
frames=[frame(i) for i in range(20)];frames[0].save(out/'sombras-multiples-camara-fija.png');frames[0].save(out/'sombras-multiples-luz-movil.gif',save_all=True,append_images=frames[1:],duration=120,disposal=2,optimize=False)
controls=Image.new('RGB',(800,690),'#10171d');d=ImageDraw.Draw(controls)
d.text((12,8),'Controles CPU: cada luz proyecta su sombra',font=title,fill='#eef2ef')
for j,(name,label) in enumerate([('cpu-off-00.png','Sin sombras'),('cpu-light1.png','Solo sombra luz cálida'),('cpu-light2.png','Solo sombra luz azul'),('cpu-on-00.png','Ambas sombras')]):
 x=12+(j%2)*394;y=56+(j//2)*327;d.text((x,y-22),label,font=text,fill='#d2dad5');controls.paste(Image.open(source/name).convert('RGB'),(x,y))
controls.save(out/'sombras-multiples-control-luces.png')
