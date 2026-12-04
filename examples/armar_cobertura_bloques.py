"""Real render comparison; nearest scaling; marked showcase pixel."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import sys
root,out=map(Path,sys.argv[1:]);cv=root/'comparar_showcase_subpixel-combinado'
images=[root/'showcase-base/showcase-cpu.png',cv/'showcase-cpu.png',root/'showcase-base/showcase-gpu.png']
label='ortho-s2-p0p000001-01'
images += [root/'geometria-base'/f'{label}-cpu-ab.png',root/'geometria-combinado'/f'{label}-cpu-ab.png',root/'geometria-base'/f'{label}-gpu-ab.png']
c=Image.new('RGB',(1220,825),'#101b28');d=ImageDraw.Draw(c)
f=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',16);s=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13)
d.text((15,10),'Cobertura + profundidad por bloques: prueba, no adopción',font=f,fill='white')
d.text((15,34),'Showcase 256×192 (pixel amarillo 82,71): cubo en CPU original, suelo en combinado y llvmpipe.',font=s,fill='#c4d4e8')
for i,title in enumerate(['CPU original','CPU combinado experimental','GPU Vulkan llvmpipe software']):d.text((15+400*i,57),title,font=s,fill='white')
for i,p in enumerate(images[:3]):
 x=15+400*i;c.paste(Image.open(p).convert('RGB').resize((384,288),Image.Resampling.NEAREST),(x,80));d.rectangle((x+121,184,x+128,191),outline='#ffcf4a',width=1)
d.text((15,387),'Planos 192×144, ortográfica, inclinación 2, separación solicitada 0,000001, fase 1/8.',font=s,fill='#c4d4e8')
d.text((15,408),'A esta separación extrema hay dependencia del orden también en GPU; no hay ganador fiable garantizado.',font=s,fill='#c4d4e8')
for i,p in enumerate(images[3:]):c.paste(Image.open(p).convert('RGB').resize((384,288),Image.Resampling.NEAREST),(15+400*i,435))
d.text((15,744),'En este cuadro, combinado cambió 376 píxeles: 16 más cercanos y 360 más lejanos del RGB GPU (L1).',font=s,fill='white')
d.text((15,769),'Capturas reales, cámara fija, ampliadas sin interpolación; llvmpipe no es GPU física.',font=s,fill='#c4d4e8')
out.parent.mkdir(parents=True,exist_ok=True);c.save(out)
