"""Two real, paired-frame comparisons; integer nearest-neighbor crops."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import sys
root,out=map(Path,sys.argv[1:]); out.parent.mkdir(parents=True,exist_ok=True)
canvas=Image.new('RGB',(1230,1140),'#101b28');draw=ImageDraw.Draw(canvas)
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',16)
small=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13)
columns=['CPU original','CPU cobertura experimental','GPU llvmpipe (software)']
def line(x,y,text,ft=small,col='#d4e1f0'): draw.text((x,y),text,font=ft,fill=col)
def row(y,paths,pixel):
    for i,path in enumerate(paths):
        im=Image.open(path).convert('RGB'); x=25+i*405
        line(x,y,columns[i],font,'#fff');canvas.paste(im,(x,y+25))
        px,py=pixel;draw.rectangle((x+px-2,y+25+py-2,x+px+2,y+25+py+2),outline='#ffd54a',width=1)
        crop=im.crop((px-8,py-8,px+9,py+9)).resize((204,204),Image.Resampling.NEAREST)
        canvas.paste(crop,(x,y+285)); draw.rectangle((x+96,y+285+96,x+107,y+285+107),outline='#ffd54a',width=1)
        line(x+217,y+288,'17 × 17 píxeles',small);line(x+217,y+309,'zoom 12×',small)
line(20,10,'Cobertura aislada: dónde está la diferencia visible',font,'white')
line(20,34,'Capturas reales • cámara fija • recuadro amarillo: el píxel que cambió • no se actualizó el golden')
show=root/'showcase-base';cov=root/'showcase-cobertura'
row(62,[show/'showcase-cpu.png',cov/'showcase-cpu.png',show/'showcase-gpu.png'],(82,71))
line(20,565,'Showcase 256×192: CPU cambia un píxel de cubo a suelo; GPU ve suelo en este adaptador.')
line(20,595,'Pasillo 320×240: caja desplazada, fase 4/8, niebla + retro + dos sombras; cambia un píxel.',font,'white')
label='e1-s1-04';base=root/'pasillo-base';cand=root/'pasillo-cobertura'
row(625,[base/f'{label}-cpu.png',cand/f'{label}-cpu.png',base/f'{label}-gpu.png'],(133,127))
line(20,1110,'En las 32 capturas del pasillo cambiaron 4 píxeles acumulados; no implica paridad general.')
canvas.save(out)
