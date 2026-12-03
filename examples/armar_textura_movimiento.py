#!/usr/bin/env python3
"""Assemble actual CPU/base GPU/candidate GPU comparisons and amplified error.
Usage: armar_textura_movimiento.py BASE_CAPTURES CANDIDATE_CAPTURES OUTPUT
APNG RGB is checked against the source panels; GIF is palette-limited.
"""
from PIL import Image,ImageDraw,ImageFont,ImageChops
from pathlib import Path
import sys
base,new,out=map(Path,sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
try:font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13)
except OSError:font=ImageFont.load_default()
for name,label in [('uv_repetida-bilinear-mips','UV repetida en movimiento | bilineal + mipmaps'),('distancia-nearest-mips','Distancia variable | nearest + mipmaps')]:
    frames=[]
    for i in range(24):
        stem=lambda d,mode: d/f'{name}-{mode}-{i:03}.png'
        c=Image.open(stem(base,'cpu')).convert('RGB');g=Image.open(stem(base,'gpu')).convert('RGB');n=Image.open(stem(new,'gpu')).convert('RGB')
        canvas=Image.new('RGB',(784,480),'#111b24');d=ImageDraw.Draw(canvas)
        d.text((8,5),label+' | camara fija | 256 x 192',font=font,fill='white')
        for x,t in [(4,'CPU'),(264,'GPU anterior'),(524,'GPU candidata' )]:d.text((x,26),t,font=font,fill='#d9e8f3')
        for x,img in [(4,c),(264,g),(524,n)]:canvas.paste(img,(x,46))
        d.text((4,247),'Diferencia GPU anterior - CPU x16',font=font,fill='#d9e8f3')
        d.text((264,247),'Diferencia candidata - CPU x16',font=font,fill='#d9e8f3')
        for x,img in [(4,g),(264,n)]:
            diff=ImageChops.difference(c,img).point(lambda v:min(255,v*16))
            canvas.paste(diff,(x,267))
        d.text((526,277),'Diferencias amplificadas',font=font,fill='white')
        d.text((526,298),'16 veces; negro = igual.',font=font,fill='white')
        d.text((526,325),'Vulkan / llvmpipe:',font=font,fill='white')
        d.text((526,346),'GPU por software.',font=font,fill='white')
        d.text((526,381),f'Estado {i+1}/24',font=font,fill='white')
        frames.append(canvas)
    seq=[frames[i] for i in list(range(24))+list(range(22,0,-1))]
    png=out/f'{name}.png';seq[0].save(png,format='PNG',save_all=True,append_images=seq[1:],duration=130,loop=0)
    with Image.open(png) as z:
        assert z.n_frames==len(seq)
        for i,f in enumerate(seq):z.seek(i);assert z.convert('RGB').tobytes()==f.tobytes()
    pal=seq[0].quantize(colors=256,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
    gif=[f.quantize(palette=pal,dither=Image.Dither.NONE) for f in seq]
    gif[0].save(out/f'{name}.gif',save_all=True,append_images=gif[1:],duration=130,loop=0,optimize=True,disposal=1)
    print(name,'APNG 46 cuadros RGB verificados; GIF paleta limitada')
