"""Lámina de capturas reales y valores medidos; requiere Pillow y DejaVu."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import sys
base,cand,out=map(Path,sys.argv[1:4]);im=lambda p:Image.open(p).convert('RGB')
canvas=Image.new('RGB',(1210,590),'#101b28');d=ImageDraw.Draw(canvas);f=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',16);s=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13)
d.text((15,10),'Sombras por luz | GPU Vulkan llvmpipe, software',font=f,fill='white')
d.text((15,38),'Cámara fija 192×144 ampliada 2×, 2 luces, mapas 192×192, PCF 5, niebla y retro 5 bits con dithering.',font=s,fill='#c4d4e8')
name='l2-p5-f1-r1-03'
for i,(title,p) in enumerate([('CPU original',base/(name+'-cpu-on.png')),('CPU experimental',cand/(name+'-cpu-on.png')),('GPU llvmpipe',cand/(name+'-gpu-on.png'))]):
 x=15+400*i;d.text((x,62),title,font=s,fill='white');canvas.paste(im(p).resize((384,288),Image.Resampling.NEAREST),(x,85))
d.text((15,394),'Caso anterior: tres texels del suelo en mapa 256×256, con un triángulo recortado.',font=f,fill='white')
d.text((15,421),'Texel (162,94): CPU incremental 0,959170818  |  f32 directo 0,959156930  |  GPU 0,959156632.',font=s,fill='#c4d4e8')
d.text((15,447),'La prueba directa es un cálculo de diagnóstico; NO se aplicó como corrección al motor.',font=s,fill='#c4d4e8')
d.text((15,473),'Capturas reales sin modificación, ampliadas sin interpolación. No demuestra paridad general.',font=s,fill='#c4d4e8')
out.parent.mkdir(parents=True,exist_ok=True);canvas.save(out)
