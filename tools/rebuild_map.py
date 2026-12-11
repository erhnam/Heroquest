#!/usr/bin/env python3
"""Reconstruye un mapa de misión con la geometría canónica del tablero:
- Salas del SVG `images/Heroquest.svg` (26x19, salas exactas).
- Presencia de cada sala según el plano del libro (crema vs roca).
- Muros y puertas EN LOS BORDES (sección [DOORS]).
- Conserva monstruos/muebles/tesoros del mapa actual, reubicando lo mínimo.

Uso:
  python3 tools/rebuild_map.py maps/base/mision01.txt plano.png --out /tmp/new_m01.txt
"""
import argparse
import math
import re
import sys

from PIL import Image

# Rectángulos de sala del SVG en coordenadas del fichero (x, y, w, h).
# Interior del SVG 26x19; el fichero añade 1 casilla de borde.
ROOMS = [
    (2, 2, 4, 3), (6, 2, 4, 3), (10, 2, 3, 5), (2, 5, 4, 5), (6, 5, 4, 5),
    (15, 2, 3, 5), (18, 2, 4, 4), (22, 2, 4, 4), (18, 6, 4, 4), (22, 6, 4, 4),
    (2, 11, 4, 4), (6, 11, 2, 3), (8, 11, 2, 3), (2, 15, 4, 4), (6, 14, 4, 5),
    (10, 14, 3, 5), (22, 11, 4, 4), (15, 14, 4, 5), (19, 15, 3, 4), (22, 15, 4, 4),
    (11, 8, 6, 5),  # sala central
]

W, H = 28, 21


def calibrate(path):
    im = Image.open(path).convert("L")
    px = im.load()
    width, height = im.size

    def runs_at(fixed, rows):
        vals = [px[x, fixed] for x in range(width)] if rows else [px[fixed, y] for y in range(height)]
        out, start = [], None
        for i, v in enumerate(vals):
            if v < 135 and start is None:
                start = i
            elif v >= 135 and start is not None:
                out.append((start + i - 1) // 2)
                start = None
        return out

    def axis(rows):
        best = None
        span = height if rows else width
        for fixed in range(120, span - 60, 40):
            runs = runs_at(fixed, rows)
            diffs = [b - a for a, b in zip(runs, runs[1:])]
            common = [d for d in diffs if 40 <= d <= 130]
            if not common:
                continue
            cell = max(set(common), key=common.count)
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
                need = 24 if rows else 20
                if 130 <= chain[0] <= 700 and len(chain) >= need:
                    if best is None or len(chain) > len(best[0]):
                        best = (chain, cell)
        if best is None:
            raise SystemExit("no se pudo calibrar")
        return best[0][0], best[1]

    x0, cx = axis(True)
    y0, cy = axis(False)
    return x0, y0, (cx + cy) / 2.0


def cell_kind(px, x0, y0, cell, fx, fy):
    """Fracción de píxeles rosados (roca) muestreando un anillo interior,
    que esquiva muebles y monstruos del centro de la casilla."""
    ix, iy = fx - 1, fy - 1
    bx = x0 + ix * cell
    by = y0 + iy * cell
    offsets = [
        (0.18, 0.18), (0.82, 0.18), (0.18, 0.82), (0.82, 0.82),
        (0.50, 0.12), (0.50, 0.88), (0.12, 0.50), (0.88, 0.50),
    ]
    pink = total = 0
    for (ox, oy) in offsets:
        cx = int(bx + cell * ox)
        cy = int(by + cell * oy)
        for dy in range(-2, 3):
            for dx in range(-2, 3):
                p = px[cx + dx, cy + dy]
                r, g, b = p
                total += 1
                if r - g > 22 and b > 120:
                    pink += 1
    return pink / max(total, 1)


def edge_dark(px, x0, y0, cell, ax, ay, bx, by):
    """Fracción de píxeles oscuros en el borde: muro alto, puerta bajo."""
    if bx == ax + 1 and by == ay:
        ex, ey, horiz = x0 + ax * cell, y0 + (ay - 1) * cell, False
    elif by == ay + 1 and bx == ax:
        ex, ey, horiz = x0 + (ax - 1) * cell, y0 + ay * cell, True
    else:
        return 1.0
    dark = tot = 0
    for k in range(-10, 11):
        for t in range(int(cell * 0.3), int(cell * 0.7)):
            xx, yy = (int(ex + k), int(ey + t)) if horiz else (int(ex + t), int(ey + k))
            r, g, b = px[xx, yy]
            tot += 1
            if (r + g + b) / 3 < 140:
                dark += 1
    return dark / max(tot, 1)


def detect_doors(im, x0, y0, cell):
    """Detecta las barras de puerta del libro: componentes blancos pequeños
    (≈ media casilla de largo) centrados sobre una línea de la rejilla."""
    px = im.load()
    width, height = im.size
    bright = [[False] * width for _ in range(height)]
    for y in range(height):
        for x in range(width):
            r, g, b = px[x, y]
            bright[y][x] = r > 200 and g > 200 and b > 200
    seen = [[False] * width for _ in range(height)]
    doors = []
    from collections import deque
    for y in range(height):
        for x in range(width):
            if not bright[y][x] or seen[y][x]:
                continue
            queue = deque([(x, y)])
            seen[y][x] = True
            xs, ys = [], []
            while queue:
                cx, cy = queue.popleft()
                xs.append(cx)
                ys.append(cy)
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    nx, ny = cx + dx, cy + dy
                    if 0 <= nx < width and 0 <= ny < height and bright[ny][nx] and not seen[ny][nx]:
                        seen[ny][nx] = True
                        queue.append((nx, ny))
            bw = max(xs) - min(xs) + 1
            bh = max(ys) - min(ys) + 1
            cx = (min(xs) + max(xs)) / 2.0
            cy = (min(ys) + max(ys)) / 2.0
            # Barra horizontal (puerta en borde Sur) o vertical (borde Este).
            if 22 <= bw <= 42 and 5 <= bh <= 14:
                gy = round((cy - y0) / cell)
                if abs(cy - (y0 + gy * cell)) <= 5:
                    gx = math.floor((cx - x0) / cell) + 1
                    doors.append((gx, gy, "S"))
            elif 22 <= bh <= 42 and 5 <= bw <= 14:
                gx = round((cx - x0) / cell)
                if abs(cx - (x0 + gx * cell)) <= 5:
                    gy = math.floor((cy - y0) / cell) + 1
                    doors.append((gx, gy, "E"))
    # Quitar duplicados.
    out = []
    for d in doors:
        if d not in out:
            out.append(d)
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("mapa")
    ap.add_argument("plano")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    text = open(args.mapa, encoding="utf-8").read()
    m = re.search(r"\[TILES\]\n(.*?)(\n\[|\Z)", text, re.S)
    old_rows = [r for r in m.group(1).split("\n") if r.strip()]
    old_room = []
    for row in old_rows:
        line = []
        for ch in row:
            if ch.isdigit():
                line.append(int(ch))
            elif ch.isupper() and ch not in "XDP!":
                line.append(10 + ord(ch) - ord("A"))
            else:
                line.append(0)
        old_room.append(line)

    px = Image.open(args.plano).convert("RGB").load()
    x0, y0, cell = calibrate(args.plano)

    pink = {}
    for y in range(1, H):
        for x in range(1, W):
            pink[(x, y)] = cell_kind(px, x0, y0, cell, x, y)

    # Salas presentes y su número (el que ya usaba el mapa, por mayoría).
    # Una sala presente es suelo en TODAS sus casillas (los muebles no cuentan).
    room_id = {}
    for (rx, ry, rw, rh) in ROOMS:
        cells = [(x, y) for y in range(ry, min(ry + rh, H)) for x in range(rx, min(rx + rw, W))]
        rock = sum(1 for c in cells if pink.get(c, 0) > 0.5)
        if rock > len(cells) * 0.5:
            continue
        votes = {}
        for (x, y) in cells:
            old = old_room[y][x]
            if old:
                votes[old] = votes.get(old, 0) + 1
        ident = max(votes, key=votes.get) if votes else 0
        room_id[(rx, ry, rw, rh)] = ident
    # Salas presentes sin número previo: asignar uno libre.
    used = {v for v in room_id.values() if v}
    for key in list(room_id):
        if room_id[key] == 0:
            free = 1
            while free in used:
                free += 1
            room_id[key] = free
            used.add(free)

    def room_at(x, y):
        for (rx, ry, rw, rh), ident in room_id.items():
            if rx <= x < rx + rw and ry <= y < ry + rh:
                return ident
        return 0

    # Tiles.
    new_room = [[0] * W for _ in range(H)]
    for y in range(H):
        for x in range(W):
            if x == 0 or y == 0 or x == W - 1 or y == H - 1:
                continue
            if pink.get((x, y), 0) > 0.5:
                continue
            new_room[y][x] = room_at(x, y)

    def ch_for(ident):
        return str(ident) if ident < 10 else chr(ord("A") + ident - 10)

    # Bloques de piedra: casillas de pasillo con el icono de ladrillos
    # (trazo oscuro denso en el centro) no son suelo, son casillas bloqueadas.
    blocks = []
    rgb = Image.open(args.plano).convert("RGB")
    pxb = rgb.load()
    for y in range(1, H - 1):
        for x in range(1, W - 1):
            if pink.get((x, y), 0) > 0.5 or new_room[y][x] != 0:
                continue
            dark = total = 0
            for yy in range(int(y0 + (y - 1) * cell + cell * 0.2), int(y0 + (y - 1) * cell + cell * 0.8)):
                for xx in range(int(x0 + (x - 1) * cell + cell * 0.2), int(x0 + (x - 1) * cell + cell * 0.8)):
                    r, g, b = pxb[xx, yy]
                    total += 1
                    if (r + g + b) / 3 < 150:
                        dark += 1
            if total and dark / total > 0.10:
                blocks.append((x, y))
    for (x, y) in blocks:
        new_room[y][x] = -1

    rows = []
    for y in range(H):
        line = []
        for x in range(W):
            # Borde exterior del tablero y su anillo de pasillo: no forman
            # parte del mapa de la misión.
            if x == 0 or y == 0 or x == W - 1 or y == H - 1 or x == W - 2 or y == 1:
                line.append("#")
            elif pink.get((x, y), 0) > 0.5:
                line.append("#")
            elif new_room[y][x] == -1:
                line.append("X")
            elif new_room[y][x]:
                line.append(ch_for(new_room[y][x]))
            else:
                line.append(".")
        rows.append("".join(line))

    # Escalera 2x2: donde estaba antes (si sigue siendo suelo).
    stairs = [(x, y) for y in range(H) for x in range(W) if old_rows[y][x] == "<"]
    if not stairs:
        m2 = re.search(r"\[STAIRS\]\n(.*?)(\n\[|\Z)", text, re.S)
        if m2:
            for line in m2.group(1).split("\n"):
                parts = [p.strip() for p in line.split(",")]
                if len(parts) >= 2 and parts[0].isdigit() and parts[1].isdigit():
                    stairs.append((int(parts[0]), int(parts[1])))
    stairs = [(x, y) for (x, y) in stairs if pink.get((x, y), 0) <= 0.5]
    if len(stairs) < 4:
        stairs = []
    # La escalera 2x2 va en la esquina inferior izquierda de su sala, como en
    # el plano (el caracol se dibuja abajo).
    def room_rect_of(px_, py_):
        for (rx, ry, rw, rh) in room_id:
            if rx <= px_ < rx + rw and ry <= py_ < ry + rh:
                return (rx, ry, rw, rh)
        return None
    anchor = room_rect_of(stairs[0][0], stairs[0][1]) if stairs else None
    if anchor is None:
        # Sin pista: primera sala presente en orden de lectura.
        anchor = min(room_id, key=lambda r: (r[1], r[0]))
    rx, ry, _rw, _rh = anchor
    stairs = [(rx, ry), (rx + 1, ry), (rx, ry + 1), (rx + 1, ry + 1)]
    stair_tiles = sorted(stairs)

    # Puertas: en cada borde entre regiones distintas, el trazo del libro es
    # más claro en un hueco de puerta que en un muro (se combina con las
    # barras blancas detectadas por componentes).
    rgb = Image.open(args.plano).convert("RGB")
    px2 = rgb.load()
    doors = []
    seen = set()
    for (x, y, side) in detect_doors(rgb, x0, y0, cell):
        (nx, ny) = (x + 1, y) if side == "E" else (x, y + 1)
        if 1 <= x < W - 1 and 1 <= y < H - 1 and nx < W - 1 and ny < H - 1:
            if pink.get((x, y), 0) <= 0.5 and pink.get((nx, ny), 0) <= 0.5:
                if not (new_room[y][x] == new_room[ny][nx] and new_room[y][x] != 0):
                    if (x, y, side) not in seen:
                        seen.add((x, y, side))
                        doors.append((x, y, side))
    # El brillo del borde solo discrimina a alta resolución (>=300 dpi).
    use_brightness = False
    for y in range(1, H - 1):
        for x in range(1, W - 1):
            if not use_brightness:
                break
            if pink.get((x, y), 0) > 0.5:
                continue
            for (nx, ny, side) in ((x + 1, y, "E"), (x, y + 1, "S")):
                if nx >= W - 1 or ny >= H - 1:
                    continue
                if pink.get((nx, ny), 0) > 0.5:
                    continue
                if new_room[y][x] == new_room[ny][nx] and new_room[y][x] != 0:
                    continue
                if (x, y, side) in seen:
                    continue
                if edge_dark(px2, x0, y0, cell, x, y, nx, ny) < 0.44:
                    seen.add((x, y, side))
                    doors.append((x, y, side))
    doors = [f"{x}, {y}, {side}" for (x, y, side) in doors]

    head = []
    for line in text.split("\n"):
        if line.strip() == "[TILES]":
            break
        head.append(line)

    body = text.split("[ENTITIES]", 1)
    entities = body[1] if len(body) > 1 else ""
    # Conservar solo líneas de entidades/directivas, sin la vieja [TILES].
    ent_lines = []
    for line in entities.split("\n"):
        s = line.strip()
        if not s:
            continue
        if s.startswith("["):
            break
        ent_lines.append(line)

    out = "\n".join(head).rstrip() + "\n\n[TILES]\n"
    out += "\n".join(rows) + "\n\n[ENTITIES]\n"
    start_ident = new_room[stair_tiles[0][1]][stair_tiles[0][0]] if stair_tiles else 0

    def nearest_room_cell(old_room_id, fx, fy):
        best, bestd = None, None
        for yy in range(1, H - 1):
            for xx in range(1, W - 1):
                if old_room[yy][xx] != old_room_id or new_room[yy][xx] == 0:
                    continue
                d = abs(xx - fx) + abs(yy - fy)
                if bestd is None or d < bestd:
                    best, bestd = (xx, yy), d
        return best

    hero_i = 0
    fixed = []
    for line in ent_lines:
        s = line.strip()
        if s.startswith(("Hero,", "Enemy,")):
            parts = [x.strip() for x in line.split(",")]
            if len(parts) < 6:
                fixed.append(line)
                continue
            try:
                fx, fy, old_room_id = int(parts[1]), int(parts[2]), int(parts[3])
            except ValueError:
                fixed.append(line)
                continue
            if s.startswith("Hero,") and hero_i < len(stair_tiles):
                (fx, fy) = stair_tiles[hero_i]
                hero_i += 1
                parts[1], parts[2], parts[3] = str(fx), str(fy), str(start_ident)
            elif new_room[fy][fx] != 0:
                parts[3] = str(new_room[fy][fx])
            else:
                spot = nearest_room_cell(old_room_id, fx, fy)
                if spot:
                    parts[1], parts[2], parts[3] = str(spot[0]), str(spot[1]), str(new_room[spot[1]][spot[0]])
            line = ", ".join(parts)
        elif s.startswith("Furniture,"):
            parts = [x.strip() for x in line.split(",")]
            if len(parts) >= 8:
                try:
                    fx, fy = int(parts[1]), int(parts[2])
                    if new_room[fy][fx] == 0:
                        spot = nearest_room_cell(int(parts[3]), fx, fy)
                        if spot:
                            parts[1], parts[2] = str(spot[0]), str(spot[1])
                            fx, fy = spot
                    if new_room[fy][fx] != 0:
                        parts[3] = str(new_room[fy][fx])
                except (ValueError, IndexError):
                    pass
                line = ", ".join(parts)
        elif s.startswith(("Treasure,", "Scroll,", "Weapon,")):
            parts = [x.strip() for x in line.split(",")]
            if len(parts) >= 3:
                try:
                    parts[1] = str(new_room[int(float(parts[1]))][1]) if False else parts[1]
                except ValueError:
                    pass
        if s and s != "[ENTITIES]":
            fixed.append(line)
    out += "\n".join(fixed)
    out += "\n\n[STAIRS]\n"
    start_room_id = new_room[stair_tiles[0][1]][stair_tiles[0][0]]
    out += "\n".join(f"{x}, {y}, {start_room_id}" for (x, y) in stair_tiles)
    out += "\n\n[DOORS]\n"
    out += "\n".join(doors) if doors else "# (sin puertas detectadas)"
    out += "\n"
    open(args.out, "w", encoding="utf-8").write(out)
    print(f"salas presentes: {sorted(room_id.values())}, puertas: {len(doors)}, escalera: {stairs}")


if __name__ == "__main__":
    sys.exit(main())
