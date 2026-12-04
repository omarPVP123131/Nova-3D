"""Shows real CPU/GPU captures and a clearly labeled offline model mask."""
from pathlib import Path
import sys
from PIL import Image, ImageDraw, ImageFont

root, output = map(Path, sys.argv[1:3])
adapter = sys.argv[3] if len(sys.argv) > 3 else "adaptador no especificado"
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',15)
small=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',12)
can=Image.new('RGB',(1160,495),'#101b28'); d=ImageDraw.Draw(can)
d.text((15,10),'Triángulo con recorte lateral | Perspectiva 97×73 | '+adapter,font=font,fill='white')
d.text((15,35),'Cámara fija, fondo negro y triángulo blanco; desplazamiento horizontal −1/1024 píxel.',font=small,fill='#c4d4e8')
cpu=Image.open(root/'lateral-cpu.png').convert('RGB');gpu=Image.open(root/'lateral-gpu.png').convert('RGB');model=Image.open(root/'lateral-modelo.png').convert('RGB')
differences=[(x,y) for y in range(cpu.height) for x in range(cpu.width) if cpu.getpixel((x,y))!=gpu.getpixel((x,y))]
if len(differences)!=1: raise ValueError(f'expected one RGB difference for this captured example, got {len(differences)}')
x,y=differences[0];d.text((15,70),'Vista completa CPU',font=font,fill='white');can.paste(cpu.resize((388,292),Image.Resampling.NEAREST),(15,95))
d.rectangle((15+x*4-3,95+y*4-3,15+x*4+6,95+y*4+6),outline='#ff3030',width=2)
for i,(label,img) in enumerate([('CPU: captura real',cpu),('GPU: captura real',gpu),('Modelo: máscara calculada',model)]):
 left=425+i*240;d.text((left,70),label,font=small,fill='white')
 crop=img.crop((x-4,y-4,x+5,y+5)).resize((216,216),Image.Resampling.NEAREST)
 can.paste(crop,(left,95));d.rectangle((left+4*24,95+4*24,left+5*24-1,95+5*24-1),outline='#ff3030',width=2)
d.text((425,332),f'Píxel ({x}, {y}) marcado en rojo. Blanco = cubierto; negro = no cubierto.',font=small,fill='#c4d4e8')
d.text((15,415),'El modelo usa recorte CPU, redondeo 1/256 y regla top-left: es una hipótesis, no una captura GPU.',font=small,fill='#c4d4e8')
d.text((15,438),'En este caso coincide con GPU; no garantiza paridad general ni identifica una GPU física.',font=small,fill='#c4d4e8')
output.parent.mkdir(parents=True,exist_ok=True);can.save(output)
