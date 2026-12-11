#!/usr/bin/env python3
"""Autocalibra la rejilla del tablero (26x19 jugables) sobre una página del
Libro de Misiones y compara roca/suelo con nuestro .txt.

Uso:
  python3 tools/compare_book.py plano.png mapa.txt [--grid 28x21]

Salida: calibración detectada (x0,y0,cell) y lista de casillas donde nuestro
mapa no coincide con el libro (roca `#` frente a suelo y al revés).
"""
import argparse
import collections
import re
import sys

from PIL import Image

INTERIOR_W = 26
INTERIOR_H = 19


def dark_runs(values, thresh):
    runs = []
    start = None
    for i, v in enumerate(values):
        dark = v < thresh
        if dark and start is None:
            start = i
        if not dark and start is not None:
            runs.append((start + i - 1) // 2)
            start = None
    return runs


def detect_axis(grey, along_rows: bool, thresh=135):
    """Devuelve (origen, celda) detectando la progresión de líneas de rejilla."""
    W, H = grey.size
    px = grey.load()
    best = None
    # Prueba varias líneas de barrido y se queda con la progresión más larga.
    coords = range(120, H - 60, 40) if along_rows else range(120, W - 60, 40)
    for fixed in coords:
        if along_rows:
            vals = [px[x, fixed] for x in range(W)]
        else:
            vals = [px[fixed, y] for y in range(H)]
        runs = dark_runs(vals, thresh)
        if len(runs) < INTERIOR_W // 2:
            continue
        diffs = [b - a for a, b in zip(runs, runs[1:])]
        common = [d for d in diffs if 48 <= d <= 60]
        if not common:
            continue
        cell = collections.Counter(common).most_common(1)[0][0]
        # Cadena más larga con paso ~cell.
        # Cadena saltando el ruido (muebles, iconos) entre líneas.
        for i, start in enumerate(runs):
            chain = [start]
            for pos in runs[i + 1:]:
                gap = pos - chain[-1]
                if abs(gap - cell) <= 3:
                    chain.append(pos)
                elif gap < cell - 3:
                    continue
                else:
                    break
            # El tablero empieza pasada la cenefa y tiene 27 líneas en el eje
            # de 26 casillas y 20 en el de 19.
            min_len = 24 if along_rows else 20
            if not (130 <= chain[0] <= 300) or len(chain) < min_len:
                continue
            if best is None or len(chain) > len(best[0]):
                best = (chain, cell)
    if best is None:
        raise SystemExit("no se pudo calibrar la rejilla")
    chain, cell = best
    return chain[0], cell


def classify(px, x, y, cell):
    """roca / suelo / verde(monstruo) / oscuro según el color medio."""
    x0 = int(x + cell * 0.28)
    x1 = int(x + cell * 0.72)
    y0 = int(y + cell * 0.28)
    y1 = int(y + cell * 0.72)
    vals = [px[xx, yy] for yy in range(y0, y1) for xx in range(x0, x1)]
    n = len(vals)
    r = sum(v[0] for v in vals) / n
    g = sum(v[1] for v in vals) / n
    b = sum(v[2] for v in vals) / n
    if r < 160:
        return "oscuro"
    if g > r + 5:
        return "verde"
    if r - g > 22 and b > 120:
        return "roca"
    return "suelo"


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("plano")
    ap.add_argument("mapa")
    ap.add_argument("--dump", action="store_true", help="imprime la rejilla del libro")
    args = ap.parse_args()

    im = Image.open(args.plano).convert("RGB")
    grey = im.convert("L")
    x0, cell = detect_axis(grey, along_rows=True)
    y0, cell_y = detect_axis(grey, along_rows=False)
    cell = (cell + cell_y) / 2.0
    print(f"# calibración: x0={x0} y0={y0} cell={cell:.2f}")

    text = open(args.mapa, encoding="utf-8").read()
    m = re.search(r"\[TILES\]\n(.*?)(\n\[|\Z)", text, re.S)
    rows = [r for r in m.group(1).split("\n") if r.strip()]
    px = im.load()

    mismatches = []
    for iy in range(INTERIOR_H):
        for ix in range(INTERIOR_W):
            # casilla del fichero = (ix+1, iy+1)
            fx, fy = ix + 1, iy + 1
            ch = rows[fy][fx] if fy < len(rows) and fx < len(rows[fy]) else " "
            ours_wall = ch in "#X"
            kind = classify(
                px,
                x0 + ix * cell,
                y0 + iy * cell,
                cell,
            )
            book_wall = kind in ("roca", "oscuro")
            if kind == "verde":
                continue  # monstruo encima: no se puede juzgar
            if args.dump:
                print(
                    f"{fx:2},{fy:2} libro={kind:6} nuestro={'#' if ours_wall else '.'}"
                )
            if ours_wall != book_wall:
                mismatches.append((fx, fy, kind, "muro" if ours_wall else "suelo"))

    print(f"# discrepancias: {len(mismatches)}")
    for fx, fy, kind, ours in mismatches:
        print(f"({fx:2},{fy:2}) libro={kind:6} nuestro={ours}")


if __name__ == "__main__":
    sys.exit(main())
