"""Lámina con capturas reales, más recortes ampliados sin interpolación."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import sys
base,direct,out=map(Path,sys.argv[1:4]); name='l2-p5-f0-r0-00'
paths=[base/f'{name}-cpu-on.png',direct/f'{name}-cpu-on.png',base/f'{name}-gpu-on.png']
pics=[Image.open(p).convert('RGB') for p in paths]
c=Image.new('RGB',(1220,720),'#101b28');d=ImageDraw.Draw(c)
f=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',16);s=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13)
d.text((15,12),'Interpolación de profundidad: original / recalculada / GPU software',font=f,fill='white')
d.text((15,38),'Corredor 192×144, fase 0, cámara fija, 2 luces, PCF 5; niebla y retro desactivados.',font=s,fill='#c4d4e8')
for i,(title,im) in enumerate(zip(['CPU original','CPU f32 directa experimental','GPU Vulkan llvmpipe'],pics)):
 x=15+400*i;d.text((x,65),title,font=s,fill='white');c.paste(im.resize((384,288),Image.Resampling.NEAREST),(x,88))
for row,(x,y,msg) in enumerate([(30,111,'(30,111): original coincide con GPU; directo se aleja'),(136,127,'(136,127): directo coincide con GPU; original se aleja')]):
 yy=399+row*135;d.text((15,yy),msg,font=s,fill='white')
 for i,im in enumerate(pics):
  crop=im.crop((x-4,y-4,x+5,y+5)).resize((90,90),Image.Resampling.NEAREST);xx=15+400*i;c.paste(crop,(xx,yy+22));d.rectangle((xx+40,yy+62,xx+49,yy+71),outline='#ffcf4a',width=1)
d.text((15,686),'Ampliación por vecino más cercano; recuadro amarillo marca el píxel analizado. Sin paridad general.',font=s,fill='#c4d4e8')
out.parent.mkdir(parents=True,exist_ok=True);c.save(out)
