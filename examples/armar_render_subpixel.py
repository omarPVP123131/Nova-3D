"""Compose actual captures of the same frame; Pillow and DejaVu required."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import sys
base,cand,out=map(Path,sys.argv[1:4]);adapter=sys.argv[4] if len(sys.argv)>4 else 'adaptador no especificado'
f=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',15);s=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',12)
can=Image.new('RGB',(1130,470),'#101b28');d=ImageDraw.Draw(can)
d.text((12,10),'Render completo: escena móvil, cámara fija | 320 × 240 | '+adapter,font=f,fill='white')
d.text((12,34),'Niebla y retro de color activados; snapping desactivado. Estado 11/24, píxel (175,79).',font=s,fill='#c4d4e8')
a=Image.open(base/'cpu-010.png').convert('RGB');b=Image.open(cand/'cpu-010.png').convert('RGB');g=Image.open(cand/'gpu-010.png').convert('RGB');
can.paste(a,(12,80));d.rectangle((184,156,190,162),outline='#ff3030',width=2)
d.text((12,60),'Vista CPU base',font=s,fill='white')
for i,(label,img,depth) in enumerate([('CPU base',a,'0,9965441'),('CPU experimental',b,'0,99336064'),('GPU llvmpipe',g,'0,9933606')]):
 x=350+i*250;d.text((x,60),label,font=f,fill='white');crop=img.crop((170,74,181,85)).resize((220,220),Image.Resampling.NEAREST);can.paste(crop,(x,80));d.rectangle((x+100,180,x+119,199),outline='#ff3030',width=2);d.text((x,308),'Profundidad: '+depth,font=s,fill='#c4d4e8')
d.text((12,350),'La ampliación muestra píxeles reales. Profundidad normalizada y no lineal; un solo punto, no toda la escena.',font=s,fill='#c4d4e8')
d.text((12,375),'La GPU es Vulkan llvmpipe por software; el prototipo CPU no reemplaza la ruta base.',font=s,fill='#c4d4e8')
out.parent.mkdir(parents=True,exist_ok=True);can.save(out)
