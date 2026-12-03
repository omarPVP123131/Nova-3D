#!/usr/bin/env python3
"""Fixed-camera GPU/CPU texture animation and synthetic CPU depth still.
Usage: armar_diagnostico_render.py TEXTURE_DIR DEPTH_DIR OUTPUT_DIR
Requires Pillow. PNG/APNG retain RGB; GIF has a limited palette.
"""
from pathlib import Path
import sys
from PIL import Image, ImageDraw, ImageFont
texture,depth,out=map(Path,sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
try: font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',14)
except OSError: font=ImageFont.load_default()
frames=[]
for i in range(24):
    a=Image.open(texture/f'cpu-{i:03}.png').convert('RGB')
    b=Image.open(texture/f'gpu-{i:03}.png').convert('RGB')
    a=a.resize((512,384),Image.Resampling.NEAREST);b=b.resize((512,384),Image.Resampling.NEAREST)
    canvas=Image.new('RGB',(1040,445),'#141c25');draw=ImageDraw.Draw(canvas)
    draw.text((8,5),'TEXTURA EN TRASLACION, GIRO Y PROFUNDIDAD | camara fija',font=font,fill='white')
    draw.text((8,26),'CPU',font=font,fill='#d6e7fa');draw.text((528,26),'GPU: llvmpipe por software',font=font,fill='#d6e7fa')
    canvas.paste(a,(4,48));canvas.paste(b,(524,48))
    draw.text((8,429),f'Estado {i+1}/24 | bilineal y mipmaps | sin sombras ni niebla',font=font,fill='#d6e7fa')
    frames.append(canvas)
indexes=list(range(24))+list(range(22,0,-1)); seq=[frames[i] for i in indexes]
seq[0].save(out/'textura-oblicua.png',save_all=True,append_images=seq[1:],duration=120,loop=0,format='PNG')
palette=seq[0].quantize(colors=256,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
gifs=[frame.quantize(palette=palette,dither=Image.Dither.NONE) for frame in seq]
gifs[0].save(out/'textura-oblicua.gif',save_all=True,append_images=gifs[1:],duration=120,loop=0,disposal=1,optimize=True)
visual=Image.new('RGB',(984,315),'#141c25');draw=ImageDraw.Draw(visual)
draw.text((8,5),'DIAGNOSTICO CPU: PLANOS INCLINADOS EN PANTALLA',font=font,fill='white')
for i,(title,name) in enumerate([('Plano rojo','plano-rojo.png'),('Dos planos coplanares','planos-coplanares.png'),('Azul mas cercano','plano-mas-cercano.png')]):
    draw.text((8+i*328,27),title,font=font,fill='#d6e7fa')
    visual.paste(Image.open(depth/name).convert('RGB'),(4+i*328,50))
draw.text((8,296),'Las manchas azules son un empate de profundidad inestable; no es una escena GPU.',font=font,fill='#d6e7fa')
visual.save(out/'coplanar-inclinada.png')
# Verify APNG frames preserve exact composite RGB, not just a GIF palette.
with Image.open(out/'textura-oblicua.png') as apng:
    assert apng.n_frames==len(seq)
    for i,reference in enumerate(seq):
        apng.seek(i)
        assert apng.convert('RGB').tobytes()==reference.tobytes(), i
print('APNG RGB 46 cuadros verificados; GIF limitado a 256 colores')
