#!/usr/bin/env python3
"""Validate reported frame-rate statistics against recorded samples.
Usage: python3 examples/verificar_informe_fps.py INFORME-NOVA.zip
No data is uploaded. An unavailable backend is not treated as a success.
"""
import ast
import math
import re
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as archive:
    if archive.testzip() is not None:
        raise ValueError("ZIP corrupto")
    text = archive.read("INFORME.txt").decode("utf-8")

pattern = re.compile(
    r"fps_render_avg=([\d.]+) fps_render_min=([\d.]+) "
    r"fps_render_max=([\d.]+) fps_muestras=(\d+).*muestras_ms=(\[.*\])"
)
count = 0
for line in text.splitlines():
    if "fps_render_avg=" not in line:
        continue
    match = pattern.search(line)
    if not match:
        raise ValueError("FPS sin muestras completas: " + line[:120])
    avg, minimum, maximum = map(float, match.group(1, 2, 3))
    n = int(match.group(4))
    values = ast.literal_eval(match.group(5))
    if len(values) != n or not values or not all(math.isfinite(v) and v > 0 for v in values):
        raise ValueError("Muestras invalidas")
    expected = (n * 1000 / sum(values), 1000 / max(values), 1000 / min(values))
    if any(abs(a - b) > 0.00051 for a, b in zip((avg, minimum, maximum), expected)):
        raise ValueError("FPS incompatibles con las muestras")
    count += 1
if count == 0:
    raise ValueError("No hay registros de FPS")
print(f"Registros FPS verificables: {count}")
for name in ("cpu", "gpu"):
    match = re.search(rf"^estado_{name}=.*$", text, re.MULTILINE)
    print(match.group(0) if match else f"estado_{name}=no_consta")
