#!/usr/bin/env python3
"""Superpone la rejilla del tablero (28x21, interior 26x19) sobre el plano
del Libro de Misiones, para leer coordenadas exactas de cada casilla.

Uso:
  python3 tools/grid_overlay.py plano.png salida.png --x0 0 --y0 0 --cell 38.6

- plano.png: render del plano (pdftoppm -r 200 -png ...).
- x0,y0,cell: esquina superior izquierda del tablero y tamaño de casilla en px.
  Calibra con dos líneas de rejilla conocidas (p. ej. los bordes del tablero).
- Dibuja líneas en coordenadas de FICHERO (0..27 x 0..20): la casilla (1,1) es
  la primera jugable y el borde exterior es la fila/columna 0 y 27/20.
"""
import argparse
from PIL import Image, ImageDraw, ImageFont


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("src")
    ap.add_argument("dst")
    ap.add_argument("--x0", type=float, required=True)
    ap.add_argument("--y0", type=float, required=True)
    ap.add_argument("--cell", type=float, required=True)
    ap.add_argument("--cols", type=int, default=28)
    ap.add_argument("--rows", type=int, default=21)
    args = ap.parse_args()

    img = Image.open(args.src).convert("RGB")
    draw = ImageDraw.Draw(img)
    try:
        font = ImageFont.truetype("DejaVuSans-Bold.ttf", 11)
    except OSError:
        font = ImageFont.load_default()

    for cx in range(args.cols + 1):
        x = args.x0 + cx * args.cell
        draw.line([(x, args.y0), (x, args.y0 + args.rows * args.cell)], fill=(0, 120, 255), width=1)
    for cy in range(args.rows + 1):
        y = args.y0 + cy * args.cell
        draw.line([(args.x0, y), (args.x0 + args.cols * args.cell, y)], fill=(0, 120, 255), width=1)

    # Etiquetas de columna arriba y de fila a la izquierda.
    for cx in range(args.cols):
        x = args.x0 + cx * args.cell + 2
        draw.text((x, max(0, args.y0 - 14)), str(cx), fill=(200, 0, 0), font=font)
    for cy in range(args.rows):
        y = args.y0 + cy * args.cell + 1
        draw.text((max(0, args.x0 - 18), y), str(cy), fill=(200, 0, 0), font=font)

    img.save(args.dst)
    print(f"escrito {args.dst}")


if __name__ == "__main__":
    main()
