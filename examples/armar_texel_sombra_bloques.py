"""Shadow-map readbacks, fixed linear grayscale and nearest-neighbor crops."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import numpy as np
import sys
base,cov,out=map(Path,sys.argv[1:4]); maps=[base/'shadow-cpu.f32le',cov/'shadow-cpu.f32le',base/'shadow-gpu.f32le']
arrays=[np.fromfile(p,dtype='<f4').reshape((128,128)) for p in maps]
canvas=Image.new('RGB',(1070,680),'#101b28');d=ImageDraw.Draw(canvas);f=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',16);s=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13)
d.text((15,12),'Texel de sombra (63,43): selección por cobertura',font=f,fill='white')
d.text((15,38),'Mapas reales 128×128, fase 4 de luz móvil; GPU Vulkan llvmpipe por software.',font=s,fill='#c4d4e8')
for i,(arr,title) in enumerate(zip(arrays,['CPU original: suelo','CPU top-left experimental: cubo','GPU llvmpipe: cubo'])):
 x=15+350*i; d.text((x,68),title,font=s,fill='white')
 gray=np.uint8(np.round(np.clip((1.0-arr)/0.20,0,1)*255));im=Image.fromarray(gray,'L').convert('RGB')
 canvas.paste(im.resize((256,256),Image.Resampling.NEAREST),(x,91));d.rectangle((x+2*63,y:=91+2*43,x+2*63+1,y+1),outline='#ffd633')
 crop=im.crop((58,38,69,49)).resize((176,176),Image.Resampling.NEAREST);canvas.paste(crop,(x,385));d.rectangle((x+80,465,x+95,480),outline='#ffd633',width=2)
 d.text((x,572),f'Depth: {arr[43,63]:.9f}',font=s,fill='white')
d.text((15,615),'Escala idéntica en los tres: negro = 1, blanco = 0,8 o menos. Recorte ampliado sin interpolación.',font=s,fill='#c4d4e8')
d.text((15,641),'Reanclar profundidad no cambia este borde; el prototipo top-left sí. Ninguno está adoptado.',font=s,fill='#c4d4e8')
out.parent.mkdir(parents=True,exist_ok=True);canvas.save(out)
