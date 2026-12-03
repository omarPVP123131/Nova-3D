#!/usr/bin/env python3
"""Capture diagnostic UI after key presses on an X11 display (e.g. Xvfb).
Usage: xvfb-run -a python3 examples/verificar_controles_x11.py BINARY TEMP_DIR OUTPUT_DIR
Requires xdotool, ImageMagick import, and Pillow. This is an automated UI
smoke test, not a test of physical monitors, GPU or native Windows/macOS.
"""
import subprocess, sys, time, textwrap
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

binary, temp, out = sys.argv[1:]
temp, out = Path(temp), Path(out)
temp.mkdir(parents=True, exist_ok=True)
out.mkdir(parents=True, exist_ok=True)
log = (temp/'app.log').open('w')
p = subprocess.Popen([binary, '--output=' + str(temp)], stdout=log, stderr=subprocess.STDOUT)

def query_window():
    result = subprocess.run(['xdotool', 'search', '--name', 'Nova 3D'], capture_output=True, text=True)
    for wid in result.stdout.splitlines():
        title = subprocess.run(['xdotool', 'getwindowname', wid], capture_output=True, text=True).stdout.strip()
        if 'FPS render aprox' in title:
            return wid, title
    return None, ''

def wait_for(predicate, seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if p.poll() is not None:
            raise RuntimeError(f'La ventana cerró antes: {p.returncode}')
        wid, title = query_window()
        if wid and predicate(title):
            return wid, title
        time.sleep(.2)
    raise RuntimeError('No se observó el estado de ventana esperado')

def press(key):
    subprocess.run(['xdotool', 'keydown', key], check=True)
    time.sleep(.3)
    subprocess.run(['xdotool', 'keyup', key], check=True)

def capture(wid, title, step):
    time.sleep(.25)
    file = temp/f'{step:02}.png'
    subprocess.run(['import', '-window', wid, str(file)], check=True)
    return (Image.open(file).convert('RGB'), title)

try:
    wid, title = wait_for(lambda t: 'CPU' in t, 160)
    subprocess.run(['xdotool', 'windowfocus', '--sync', wid], check=True)
    shots = [capture(wid, title, 0)]
    actions = [('n', 'N niebla false'), ('s', 'S sombras false'), ('c', 'C cache false'),
               ('f', 'F filtro true'), ('s', 'S sombras true'), ('l', 'L ligero true'),
               ('b', 'LISTO - GPU |')]
    for number, (key, state) in enumerate(actions, 1):
        press(key)
        wid, title = wait_for(lambda t, state=state: state in t, 15)
        shots.append(capture(wid, title, number))
        print('KEY', key, 'TITLE', title, flush=True)
    press('Escape')
    p.wait(timeout=15)
    if p.returncode: raise RuntimeError(f'cierre incorrecto: {p.returncode}')
finally:
    if p.poll() is None:
        p.terminate()
        p.wait(timeout=10)
    log.close()

try: font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 15)
except OSError: font=ImageFont.load_default()
canvases = []
names=['Inicio', 'N: niebla desactivada', 'S: sombras desactivadas', 'C: cache desactivada',
       'F: filtro activado', 'S: sombras activadas', 'L: perfil ligero activado', 'B: ruta GPU / llvmpipe']
for i, ((image, title), name) in enumerate(zip(shots,names)):
    canvas=Image.new('RGB',(image.width, image.height+80),'#141c25')
    d=ImageDraw.Draw(canvas)
    d.text((8,5),f'VENTANA REAL - {name}  |  captura {i+1}/{len(shots)}',font=font,fill='white')
    for j,line in enumerate(textwrap.wrap(title, 90)[:2]):
        d.text((8,27+j*20),line,font=font,fill='#c9d6e0')
    canvas.paste(image,(0,80));canvases.append(canvas)
canvases[0].save(out/'contador-ventana.png', optimize=True)
# It is a slideshow of actual captured states, not a real-time recording.
palette=canvases[0].quantize(colors=256,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE)
frames=[c.quantize(palette=palette,dither=Image.Dither.NONE) for c in canvases]
frames[0].save(out/'controles-ventana.gif',save_all=True,append_images=frames[1:],duration=1700,loop=0,optimize=True,disposal=1)
print('WINDOW_SMOKE_OK',len(shots), 'exit=0')
