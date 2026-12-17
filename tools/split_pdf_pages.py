#!/usr/bin/env python3
"""Renderiza un libro de misiones PDF a páginas individuales para revisarlo.

Muchos PDF de expansiones vienen preparados para imprenta: cada página PDF
vertical contiene dos páginas de libro apiladas (mitad superior/inferior).
Este script las separa en ficheros `pNN.png` (página apaisada suelta) o
`pNNa.png` / `pNNb.png` (mitad superior/inferior), y opcionalmente genera
hojas de contacto con la etiqueta de cada recorte.

Uso:
  python3 tools/split_pdf_pages.py \
      "pdf/05.1. .../Libro de Misiones.pdf" /tmp/libro_trowl \
      --dpi 90 --sheets

Requisitos: `pdftoppm` y Pillow. No modifica los PDF ni los mapas del juego;
solo sirve de apoyo para el índice de planos/notas.
"""
import argparse
import shutil
import subprocess
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("pdf")
    ap.add_argument("out")
    ap.add_argument("--dpi", type=int, default=90)
    ap.add_argument("--sheets", action="store_true")
    ap.add_argument("--cols", type=int, default=4)
    ap.add_argument("--rows", type=int, default=4)
    ap.add_argument("--thumb-width", type=int, default=340)
    args = ap.parse_args()

    out = Path(args.out)
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)
    raw = out / ".raw"
    raw.mkdir()
    subprocess.run(
        ["pdftoppm", "-png", "-r", str(args.dpi), args.pdf, str(raw / "p")],
        check=True,
    )

    pages: list[Path] = []
    for f in sorted(raw.glob("p-*.png")):
        num = int(f.stem.split("-")[-1])
        im = Image.open(f).convert("RGB")
        if im.width > im.height:
            dest = out / f"p{num:02}.png"
            im.save(dest)
            pages.append(dest)
        else:
            half = im.height // 2
            top = out / f"p{num:02}a.png"
            bottom = out / f"p{num:02}b.png"
            im.crop((0, 0, im.width, half)).save(top)
            im.crop((0, half, im.width, im.height)).save(bottom)
            pages.extend([top, bottom])
    shutil.rmtree(raw)
    print(f"{len(pages)} recortes en {out}")
    if not args.sheets:
        return

    try:
        font = ImageFont.truetype("DejaVuSans-Bold.ttf", 18)
    except OSError:
        font = ImageFont.load_default()
    thumbs = []
    for f in pages:
        im = Image.open(f).convert("RGB")
        height = int(im.height * args.thumb_width / im.width)
        im = im.resize((args.thumb_width, height))
        thumbs.append((f.name, im))
    per_sheet = args.cols * args.rows
    top_margin = 26
    row_height = max(im.height for _, im in thumbs) + top_margin
    for start in range(0, len(thumbs), per_sheet):
        chunk = thumbs[start : start + per_sheet]
        nrows = (len(chunk) + args.cols - 1) // args.cols
        sheet = Image.new(
            "RGB",
            (args.cols * args.thumb_width, nrows * row_height),
            (30, 30, 30),
        )
        draw = ImageDraw.Draw(sheet)
        for i, (name, im) in enumerate(chunk):
            x = (i % args.cols) * args.thumb_width
            y = (i // args.cols) * row_height
            draw.text((x + 4, y + 2), name, fill=(255, 255, 0), font=font)
            sheet.paste(im, (x, y + top_margin))
        dest = out / f"hoja_{start // per_sheet + 1}.jpg"
        sheet.save(dest, quality=82)
        print(f"contacto {dest}")


if __name__ == "__main__":
    main()
