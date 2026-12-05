"""Build a contact sheet from real CPU/GPU demo captures, no synthesized imagery."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import sys
root, out = map(Path, sys.argv[1:]); out.parent.mkdir(parents=True, exist_ok=True)
image = Image.new('RGB', (1020, 620), '#101c28'); d = ImageDraw.Draw(image)
font = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 15)
small = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 12)
def text(x,y,t,f=small,c='#d8e5ef'): d.text((x,y),t,font=f,fill=c)
text(12,10,'Nova 3D · demostración técnica interactiva, no juego final',font,'white')
text(12,33,'320×240 · sin sombras ni audio · cámara estable · capturas reales del recorrido automático')
for x,t in [(12,'Inicio'),(350,'Antes de E'),(688,'Después de E')]:text(x,55,t,font,'white')
for row,mode in enumerate(('cpu','gpu')):
 y=78+row*260
 for col,frame in enumerate((0,129,130)):
  x=12+338*col; image.paste(Image.open(root/f'salida-{mode}'/f'frame-{frame:04}.png').convert('RGB'),(x,y))
 text(12,y+241,'CPU software' if mode=='cpu' else 'GPU Vulkan llvmpipe (software; no GPU física)')
text(12,602,'El panel cambia de amarillo a cian; antes y después son capturas consecutivas desde la misma posición.')
image.save(out)
