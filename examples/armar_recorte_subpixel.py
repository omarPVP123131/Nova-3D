"""Lámina de capturas reales del showcase anterior y el caso nuevo de recorte."""
from pathlib import Path
from zipfile import ZipFile
from PIL import Image, ImageDraw, ImageFont
import io, sys
archive,base,candidate,out=map(Path,sys.argv[1:5])
with ZipFile(archive) as z:
    captures=[Image.open(io.BytesIO(z.read(p))).convert('RGB') for p in ('capturas/base/showcase-cpu.png','capturas/candidato/showcase-cpu.png','capturas/candidato/showcase-gpu.png')]
near=[Image.open(p).convert('RGB') for p in (base/'near-cpu.png',candidate/'near-cpu.png',candidate/'near-gpu.png')]
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',16)
small=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13)
canvas=Image.new('RGB',(1100,740),'#101b28');draw=ImageDraw.Draw(canvas)
draw.text((15,10),'Diagnóstico subpíxel | GPU Vulkan llvmpipe por software',font=font,fill='white')
draw.text((15,38),'Showcase 256×192: recorte real 11×11 ampliado, punto (82,71) marcado en rojo',font=small,fill='#c4d4e8')
for i,(label,im) in enumerate(zip(('CPU original: cubo','CPU experimental: suelo','GPU llvmpipe: suelo'),captures)):
    x=18+i*350;draw.text((x,60),label,font=small,fill='white');canvas.paste(im.crop((77,66,88,77)).resize((220,220),Image.Resampling.NEAREST),(x,82));draw.rectangle((x+100,182,x+119,201),outline='#ff3333',width=2)
draw.text((15,321),'Dos triángulos cruzan el plano cercano | 97×73, cámara fija, recorte real ampliado 3×',font=small,fill='#c4d4e8')
for i,(label,im) in enumerate(zip(('CPU original','CPU experimental','GPU llvmpipe'),near)):
    x=18+i*350;draw.text((x,345),label,font=small,fill='white');canvas.paste(im.resize((291,219),Image.Resampling.NEAREST),(x,367))
draw.text((15,608),'Caso ilustrativo: diferencias CPU original/GPU en bordes; experimental y GPU coinciden en color aquí.',font=small,fill='#c4d4e8')
draw.text((15,632),'La inspección del showcase aisló el borde del cubo. No demuestra paridad general ni GPU física.',font=small,fill='#c4d4e8')
out.parent.mkdir(parents=True,exist_ok=True);canvas.save(out)
