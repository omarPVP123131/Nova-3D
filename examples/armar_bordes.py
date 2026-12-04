"""Compose actual captured pixels; requires Pillow. No generated imagery."""
from pathlib import Path
import sys
from PIL import Image, ImageDraw, ImageFont

root, output = map(Path, sys.argv[1:3])
adapter = sys.argv[3] if len(sys.argv) > 3 else "adaptador no especificado"
font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 16)
small = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 13)
canvas = Image.new("RGB", (1120, 710), "#101b28")
d = ImageDraw.Draw(canvas)
d.text((15, 10), "Borde compartido: dos triángulos coplanares | 64 × 64 | " + adapter, font=font, fill="white")
d.text((15, 36), "Misma geometría, cámara fija y colores; sin retro ni niebla. Ampliación nearest de píxeles reales.", font=small, fill="#c4d4e8")
columns = [("CPU: A luego B", "cpu-ab"), ("CPU: B luego A", "cpu-ba"), ("GPU: A luego B", "gpu-ab"), ("GPU: B luego A", "gpu-ba")]
for row, (title, prefix) in enumerate([("Borde en centros de píxel (desplazamiento 0)", "zero"), ("Desplazamiento horizontal +1/1024 píxel", "plus")]):
    y = 78 + row * 300
    d.text((15,y), title, font=font, fill="white")
    for j,(label,tag) in enumerate(columns):
        x=15+j*275
        d.text((x,y+27),label,font=small,fill="#d7e6ff")
        img=Image.open(root / f"{prefix}-{tag}.png").convert("RGB")
        img=img.crop((14,14,38,38)).resize((240,240),Image.Resampling.NEAREST)
        canvas.paste(img,(x,y+48))
d.text((15, 686), "La diferencia de orden en CPU ocurre en este caso coplanar; GPU llvmpipe es software, no GPU física.", font=small, fill="#c4d4e8")
output.parent.mkdir(parents=True,exist_ok=True)
canvas.save(output)
