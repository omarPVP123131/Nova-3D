#!/usr/bin/env python3
"""Label and animate actual CPU/GPU captures; APNG retains verified RGB."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import sys
src,out=map(Path,sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
try: font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13)
except OSError: font=ImageFont.load_default()
frames=[]
for i in range(24):
 c=Image.new('RGB',(660,568),'#141d26');d=ImageDraw.Draw(c)
 d.text((8,5),'CAPTURA CONJUNTA | camara fija | 320x240 | GPU llvmpipe software',font=font,fill='white')
 for row,kind in enumerate(('color','depth')):
  for col,backend in enumerate(('cpu','gpu')):
   x=6+326*col;label=25+row*258;d.text((x,label),f'{backend.upper()} - {"color" if kind=="color" else "profundidad real"}',font=font,fill='#dbe7ff')
   c.paste(Image.open(src/f'{backend}-{kind}-{i:03}.png').convert('RGB'),(x,label+17))
 d.text((8,545),f'Grises: profundidad remapeada [0,97,1]; claro = cerca | cuadro {i+1}/24',font=font,fill='white')
 frames.append(c)
seq=frames+list(reversed(frames[1:-1]));apng=out/'captura-conjunta.png';seq[0].save(apng,save_all=True,append_images=seq[1:],duration=140,loop=0)
with Image.open(apng) as z:
 assert z.n_frames==len(seq)
 for i,f in enumerate(seq):z.seek(i);assert z.convert('RGB').tobytes()==f.tobytes()
palette=seq[0].quantize(colors=256,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
gif=[x.quantize(palette=palette,dither=Image.Dither.NONE) for x in seq];gif[0].save(out/'captura-conjunta.gif',save_all=True,append_images=gif[1:],duration=140,loop=0,optimize=True,disposal=1)
print('APNG:',len(seq),'RGB frames verified; GIF has limited palette')
