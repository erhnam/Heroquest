#!/usr/bin/env python3
"""Extrae la rejilla 26x19 (suelo vs roca/muro) de un plano renderizado.

Sirve para revisar la geometría real de los planos de los libros de misiones
(las páginas ya separadas con tools/split_pdf_pages.py) frente a los mapas
`.txt` del juego. No genera habitaciones ni puertas: solo la máscara de
casillas transitables y no transitables.

Uso:
  python3 tools/map_plan_extract.py plano.png
  python3 tools/map_plan_extract.py plano.png --compare maps/exp/mision01.txt
  python3 tools/map_plan_extract.py plano.png --dump

Calibración automática: busca la progresión de 27 líneas verticales y 20
horizontales de la rejilla (26x19 casillas) puntuando las líneas oscuras.
"""
import argparse
import re
from pathlib import Path

import numpy as np
from PIL import Image


def line_mask(im: Image.Image) -> np.ndarray:
    a = np.array(im.convert("RGB")).astype(int)
    # Líneas de rejilla/muro marrón-magenta de los planos de misión.
    return (
        (a[:, :, 0] < 200)
        & (a[:, :, 1] < 140)
        & (a[:, :, 2] > 40)
        & (a[:, :, 2] < 180)
        & (a[:, :, 1] < a[:, :, 0] * 0.74)
    )


def fit_axis(score: np.ndarray, count: int, span: int) -> tuple[float, float] | None:
    """Busca (inicio, paso) que maximiza la suma de la proyección en `count` líneas."""
    smooth = np.convolve(score.astype(float), np.ones(3) / 3.0, mode="same")
    best = None
    lo = max(6.0, span / (count + 8))
    hi = span / count * 1.35
    steps = np.arange(lo, hi, 0.05)
    for step in steps:
        total_span = (count - 1) * step
        if total_span >= span:
            continue
        max_start = span - total_span
        for start in np.arange(0.0, max_start + 0.01, 0.25):
            pos = np.round(start + np.arange(count) * step).astype(int)
            if pos[-1] >= len(smooth):
                continue
            val = smooth[pos].sum()
            if best is None or val > best[0]:
                best = (val, float(start), float(step))
    if best is None:
        return None
    return best[1], best[2]


def calibrate(im: Image.Image) -> tuple[float, float, float, float]:
    m = line_mask(im)
    h, w = m.shape
    cols = m.sum(axis=0)
    rows = m.sum(axis=1)
    # Evita que el borde de la página/marco exterior domine la proyección.
    cols[:10] = 0
    cols[-10:] = 0
    rows[:10] = 0
    rows[-10:] = 0
    bx = fit_axis(cols, 27, w)
    by = fit_axis(rows, 20, h)
    if bx is None or by is None:
        raise SystemExit("No se pudo calibrar la rejilla 26x19 del plano.")
    return bx[0], bx[1], by[0], by[1]


def extract_mask(im: Image.Image, x0: float, sx: float, y0: float, sy: float) -> list[str]:
    """Devuelve 19 filas de 26 caracteres: '.' transitable, '#' roca/muro,
    '?' icono/mueble que no se puede clasificar por color."""
    xs = np.round(x0 + np.arange(27) * sx).astype(int)
    ys = np.round(y0 + np.arange(20) * sy).astype(int)
    grid: list[str] = []
    # Muestreo interior amplio (ignora líneas de rejilla, sombras e iconos
    # que solo ocupan una parte pequeña de la casilla).
    samples = [
        (0.18 + 0.64 * ix / 6.0, 0.18 + 0.64 * iy / 6.0)
        for iy in range(7)
        for ix in range(7)
    ]
    for r in range(19):
        row: list[str] = []
        for c in range(26):
            xa, xb = xs[c], xs[c + 1]
            ya, yb = ys[r], ys[r + 1]
            pink = bright = dark = other = 0
            for fx, fy in samples:
                x = int(xa + (xb - xa) * fx)
                y = int(ya + (yb - ya) * fy)
                R, G, B = im.getpixel((x, y))
                lum = R + G + B
                if (
                    18 <= R - G <= 55
                    and abs(G - B) <= 24
                    and 130 <= G <= 200
                    and 125 <= B <= 205
                    and R < 235
                ):
                    pink += 1
                elif lum > 520:
                    bright += 1
                elif lum < 330:
                    dark += 1
                else:
                    other += 1
            total = len(samples)
            pink_frac = pink / total
            bright_frac = bright / total
            # La roca no usada es un relleno rosa uniforme (casi sin píxeles
            # claros). Las salas con suelo rosa moteado (p. ej. la sala A de
            # El Horror Congelado) tienen muchos puntos claros y son suelo.
            if pink_frac >= 0.80 and bright_frac <= 0.18:
                row.append("#")
            elif dark / total >= 0.55:
                row.append("?")
            else:
                row.append(".")
        grid.append("".join(row))
    return grid


def ours_mask(path: str) -> list[str]:
    def tiles(p: str) -> list[str]:
        s = Path(p).read_text().splitlines()
        sec = False
        out: list[str] = []
        for line in s:
            t = line.strip()
            if t == "[TILES]":
                sec = True
                continue
            if sec and t.startswith("["):
                break
            if sec and t and not t.startswith("# "):
                out.append(t)
        return out

    content = Path(path).read_text()
    tpl = tiles("maps/templates/board.txt")
    rows = tiles(path)
    if "[BASE]" in content and len(rows) == len(tpl):
        rows = [
            "".join(tpl[y][x] if ch == ":" else ch for x, ch in enumerate(row))
            for y, row in enumerate(rows)
        ]
    elif any(":" in r for r in rows) and len(rows) == len(tpl):
        # Mapas con rejilla completa que aún usan ':' como copia de plantilla.
        rows = [
            "".join(tpl[y][x] if ch == ":" else ch for x, ch in enumerate(row))
            for y, row in enumerate(rows)
        ]
    out = []
    for r in range(19):
        line = ""
        for c in range(26):
            ch = rows[r + 1][c + 1] if r + 1 < len(rows) and c + 1 < len(rows[r + 1]) else "#"
            line += "." if ch not in "#X" else "#"
        out.append(line)
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("plano")
    ap.add_argument("--compare", help="mapa .txt con el que comparar")
    ap.add_argument("--dump", action="store_true")
    ap.add_argument("--manual", nargs=4, type=float, metavar=("X0", "SX", "Y0", "SY"))
    args = ap.parse_args()

    im = Image.open(args.plano).convert("RGB")
    if args.manual:
        x0, sx, y0, sy = args.manual
    else:
        x0, sx, y0, sy = calibrate(im)
    print(f"# calibración: x0={x0:.2f} sx={sx:.2f} y0={y0:.2f} sy={sy:.2f}")
    src = extract_mask(im, x0, sx, y0, sy)
    if args.dump:
        for r, row in enumerate(src, 1):
            print(f"{r:2} {row}")

    if args.compare:
        ours = ours_mask(args.compare)
        mismatches = []
        icon = 0
        for r in range(19):
            for c in range(26):
                if src[r][c] == "?":
                    icon += 1
                    continue
                if src[r][c] != ours[r][c]:
                    mismatches.append((c + 1, r + 1, src[r][c], ours[r][c]))
        print(f"# casillas dudosas por icono/mueble: {icon}")
        print(f"# discrepancias suelo/roca: {len(mismatches)}")
        for x, y, s, o in mismatches[:80]:
            print(f"  ({x:2},{y:2}) plano={s} mapa={o}")


if __name__ == "__main__":
    main()
