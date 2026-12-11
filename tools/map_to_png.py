#!/usr/bin/env python3
"""Dibuja un mapa .txt del juego como PNG a la misma escala que el libro,
para compararlo con el plano oficial.

Uso:
  python3 tools/map_to_png.py maps/base/mision01.txt /tmp/out.png [--cell 54]

Colores: muro gris oscuro, suelo crema, puerta marrón, secreta morado,
escalera gris, trampa roja, foso azul, bloque negro. Monstruos verde,
héroes azul, muebles marrón claro.
"""
import argparse
import re
from PIL import Image, ImageDraw, ImageFont


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("mapa")
    ap.add_argument("dst")
    ap.add_argument("--cell", type=float, default=54.0)
    args = ap.parse_args()

    text = open(args.mapa, encoding="utf-8").read()
    m = re.search(r"\[TILES\]\n(.*?)(\n\[|\Z)", text, re.S)
    rows = [r for r in m.group(1).split("\n") if r.strip()]
    h = len(rows)
    w = max(len(r) for r in rows)
    cell = args.cell
    img = Image.new("RGB", (int(w * cell), int(h * cell)), (30, 30, 30))
    d = ImageDraw.Draw(img)
    try:
        font = ImageFont.truetype("DejaVuSans-Bold.ttf", int(cell * 0.4))
    except OSError:
        font = ImageFont.load_default()

    def square(x, y, color):
        d.rectangle([x * cell, y * cell, (x + 1) * cell - 1, (y + 1) * cell - 1], fill=color)

    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch == "#":
                square(x, y, (70, 66, 72))
            elif ch in ". ":
                square(x, y, (232, 222, 192))
            elif ch in "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ":
                square(x, y, (240, 228, 200))
            elif ch in "Dd":
                square(x, y, (196, 150, 60))
            elif ch in "Ss":
                square(x, y, (150, 90, 170))
            elif ch == "<":
                square(x, y, (150, 150, 150))
            elif ch == "X":
                square(x, y, (20, 20, 20))
            elif ch in "^@!=~":
                square(x, y, (200, 70, 70))
            elif ch in "P0":
                square(x, y, (60, 80, 180))
            else:
                square(x, y, (120, 120, 120))
            d.text((x * cell + 2, y * cell + 1), f"{x},{y}", fill=(90, 90, 90), font=font)

    for line in text.split("\n"):
        parts = [p.strip() for p in line.split(",")]
        if not parts:
            continue
        if parts[0] in ("Hero", "Enemy") and len(parts) >= 3:
            try:
                x, y = int(parts[1]), int(parts[2])
            except ValueError:
                continue
            color = (40, 90, 200) if parts[0] == "Hero" else (40, 150, 60)
            d.ellipse(
                [
                    x * cell + cell * 0.2,
                    y * cell + cell * 0.2,
                    (x + 1) * cell - cell * 0.2,
                    (y + 1) * cell - cell * 0.2,
                ],
                fill=color,
            )
            d.text((x * cell + 6, y * cell + cell * 0.25), parts[0][0], fill=(255, 255, 255), font=font)
        elif parts[0] == "Furniture" and len(parts) >= 8:
            try:
                x, y = int(parts[1]), int(parts[2])
                fw, fh = int(parts[6]), int(parts[7])
            except ValueError:
                continue
            d.rectangle(
                [x * cell + 3, y * cell + 3, (x + fw) * cell - 3, (y + fh) * cell - 3],
                outline=(120, 70, 20),
                width=3,
            )
            d.text((x * cell + 6, y * cell + cell * 0.3), parts[4][:3], fill=(120, 70, 20), font=font)

    img.save(args.dst)
    print(f"escrito {args.dst} ({w}x{h} casillas, {cell}px)")


if __name__ == "__main__":
    main()
