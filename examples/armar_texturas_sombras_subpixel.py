"""Compose unretouched CPU/GPU screenshots; Pillow + DejaVu."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import sys
T0,T1,S0,S1,out=map(Path,sys.argv[1:6]);im=lambda p:Image.open(p).convert('RGB')
canvas=Image.new('RGB',(1120,760),'#101b28');d=ImageDraw.Draw(canvas)
f=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',16);s=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13)
d.text((15,10),'Texturas y sombras móviles | Vulkan llvmpipe: software, no GPU física',font=f,fill='white')
d.text((15,37),'Textura en alejamiento, 256×192, nearest + mipmaps, cuadro 10/24, cámara fija',font=s,fill='#c4d4e8')
for i,(title,path) in enumerate([('CPU original',T0/'distancia-nearest-mips-cpu-009.png'),('CPU experimental',T1/'distancia-nearest-mips-cpu-009.png'),('GPU llvmpipe',T1/'distancia-nearest-mips-gpu-009.png')]):
 x=15+i*355;d.text((x,60),title,font=s,fill='white');canvas.paste(im(path),(x,82))
d.text((15,296),'Sombras: luz móvil, pantalla 192×144, mapa 128×128, PCF 1, cuadro 5/12',font=s,fill='#c4d4e8')
label='light-128-pcf1-04';base=im(S0/(label+'-cpu-on.png'));exp=im(S1/(label+'-cpu-on.png'));gpu=im(S1/(label+'-gpu-on.png'))
d.text((15,321),'CPU original: vista completa ampliada 2×',font=s,fill='white');canvas.paste(base.resize((384,288),Image.Resampling.NEAREST),(15,343));d.rectangle((15+2*133,343+2*57,15+2*143+1,343+2*67+1),outline='#ff3030',width=2)
for i,(name,img) in enumerate([('CPU original',base),('CPU experimental',exp),('GPU llvmpipe',gpu)]):
 x=425+220*i;d.text((x,321),name,font=s,fill='white');crop=img.crop((133,57,144,68)).resize((154,154),Image.Resampling.NEAREST);canvas.paste(crop,(x,343))
d.text((15,667),'Recortes reales ampliados sin interpolación; en este cuadro cambian 4 píxeles al aplicar el prototipo.',font=s,fill='#c4d4e8')
d.text((15,691),'La fila superior conserva una diferencia de mipmap interior; esto no demuestra paridad general.',font=s,fill='#c4d4e8')
out.parent.mkdir(parents=True,exist_ok=True);canvas.save(out)
