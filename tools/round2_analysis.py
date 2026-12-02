#!/usr/bin/env python3
"""Diagnóstico Ronda 2 — análisis de píxeles de las dos imágenes del showcase.

Pregunta 1: ¿el brillo especular de la esfera está desplazado entre GPU (=CPU
sin texturas) y CPU (con texturas)? → comparamos el centroide y el tamaño del
blob más brillante de la zona de la esfera en ambas imágenes.

Pregunta 2: ¿hay una "muesca/escalón" en el borde superior del suelo? →
extraemos, columna por columna, la primera fila que no es fondo, y clasificamos
a qué objeto pertenece cada tramo por color.
"""
from PIL import Image

BG = (10, 13, 20)  # Color::rgb(0.04, 0.05, 0.08) → ~10,13,20

def near_bg(p, tol=12):
    return (abs(p[0]-BG[0]) <= tol and abs(p[1]-BG[1]) <= tol
            and abs(p[2]-BG[2]) <= tol)

def classify(p):
    r, g, b = p[0], p[1], p[2]
    if b > r + 25 and b > 90:            return "CUBO(azul)"
    if r > 150 and g < 130 and b < 110:  return "ESFERA(rojo)"
    if r > 160 and g > 110 and b < 100 and r > b + 60: return "TORO(oro)"
    if r > 150 and g > 150 and b > 150:  return "claro"
    return "?"

def specular_analysis(path, label):
    im = Image.open(path).convert("RGB")
    w, h = im.size
    px = im.load()
    # Buscar el pixel más brillante (suma máxima) en todo el frame
    best = (0, 0, 0)  # brillo, x, y
    bright_pts = []
    for y in range(h):
        for x in range(w):
            p = px[x, y]
            s = p[0] + p[1] + p[2]
            if s > best[0]:
                best = (s, x, y)
            if s > 690:  # >90 de promedio por canal
                bright_pts.append((x, y, s))
    if bright_pts:
        n = len(bright_pts)
        cx = sum(p[0] for p in bright_pts) / n
        cy = sum(p[1] for p in bright_pts) / n
        xs = [p[0] for p in bright_pts]; ys = [p[1] for p in bright_pts]
        print(f"[{label}] blob brillante: {n} px, centroide=({cx:.1f},{cy:.1f}), "
              f"bbox x[{min(xs)},{max(xs)}] y[{min(ys)},{max(ys)}], "
              f"pixel más brillante=({best[1]},{best[2]}) brillo={best[0]}")
    else:
        print(f"[{label}] sin blob brillante; máx=({best[1]},{best[2]}) {best[0]}")

def silhouette_analysis(path, label):
    im = Image.open(path).convert("RGB")
    w, h = im.size
    px = im.load()
    cols = []
    for x in range(w):
        top = None
        for y in range(h):
            if not near_bg(px[x, y]):
                top = y
                break
        cols.append(top)
    # Compresión a tramos: (x_inicio, x_fin, y_del_borde, clase)
    runs = []
    cur = None
    for x in range(w):
        t = cols[x]
        key = t if t is not None else -1
        if cur and abs((cur[2] or 999) - (t if t is not None else 999)) <= 2 and t is not None:
            cur[1] = x
        else:
            if cur: runs.append(cur)
            cur = [x, x, t]
    if cur: runs.append(cur)
    print(f"\n[{label}] tramos del borde superior (columna x → fila y; menor y = más arriba):")
    for r in runs:
        x0, x1, y = r
        if y is None:
            print(f"  x[{x0:3d}-{x1:3d}] columna completa de fondo")
            continue
        # clasificar por el color justo bajo el borde
        p = px[x0, min(y + 5, h - 1)]
        print(f"  x[{x0:3d}-{x1:3d}] borde y={y:3d}  color_borde={p}  → {classify(p)}")
    # ¿Dónde sube y baja el borde (bumps/notches)?
    ys = [c if c is not None else h for c in cols]
    print(f"  borde más alto (menor y): {min(ys)} en x={ys.index(min(ys))}")
    print(f"  borde del suelo (mediana): {sorted(ys)[len(ys)//2]}")
    # tramos de suelo puro (borde bajo y estable)
    floor_ys = [y for y in ys if y > 200]
    if floor_ys:
        print(f"  filas del borde del suelo: min={min(floor_ys)} max={max(floor_ys)} "
              f"(rango={max(floor_ys)-min(floor_ys)})")

print("=" * 70)
print("PREGUNTA 1 — brillo especular (posición y tamaño)")
print("=" * 70)
specular_analysis("round2_cpu_plain.png", "GPU-igual (sin texturas)")
specular_analysis("round2_cpu_textures.png", "CPU (con texturas)")

print()
print("=" * 70)
print("PREGUNTA 2 — silueta del borde superior del suelo")
print("=" * 70)
silhouette_analysis("round2_cpu_plain.png", "GPU-igual (sin texturas)")
silhouette_analysis("round2_cpu_textures.png", "CPU (con texturas)")
