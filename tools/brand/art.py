#!/usr/bin/env python3
"""Draws RattleYard's pixel scenes: a diamondback winding through a desert yard.

    python3 tools/brand/art.py <output dir>

Writes band.svg, footer.svg and footer-night.svg. Every cell comes from a small deterministic function, so the
same script always draws the same picture. The app reads band.svg as rows of 6 px cells, one path per colour.
"""
import math, sys
from pathlib import Path

INK, DEEP, SHADE, BODY, GREEN, LIGHT, PALE = "#1d2115", "#2f4a08", "#365507", "#5a8a12", "#7ab51d", "#a5d64c", "#d6efaa"
GROUND, SPECKLE = "#faf9f5", "#e7dccb"   # the app paints these in its own page and line colours


def noise(x, y, seed=0):
    h = (x * 0x9E3779B1 ^ y * 0x85EBCA77 ^ seed * 0xC2B2AE3D) & 0xFFFFFFFF
    h ^= h >> 15; h = h * 0x2C1B3C6D & 0xFFFFFFFF
    h ^= h >> 12; h = h * 0x297A2D39 & 0xFFFFFFFF
    return ((h ^ h >> 15) >> 8) / (1 << 24)


class Grid:
    def __init__(self, cols, rows, cell):
        self.cols, self.rows, self.cell = cols, rows, cell
        self.at = [[None] * cols for _ in range(rows)]

    def put(self, x, y, color):
        if color and 0 <= x < self.cols and 0 <= y < self.rows:
            self.at[y][x] = color

    def svg(self):
        runs = {}
        for y, row in enumerate(self.at):
            x = 0
            while x < self.cols:
                color, start = row[x], x
                while x < self.cols and row[x] == color:
                    x += 1
                if color:
                    runs.setdefault(color, []).append((start, y, x - start))
        c = self.cell
        paths = "".join(
            f'<path fill="{color}" d="' + "".join(f"M{x*c} {y*c}h{w*c}v{c}h-{w*c}z" for x, y, w in cells) + '"/>'
            for color, cells in runs.items())
        return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {self.cols*c} {self.rows*c}" '
                f'shape-rendering="crispEdges">{paths}</svg>\n')


def skin(s, v, x, y):
    """The colour of the snake `s` cells along its body and `v` (-1 to 1) across it."""
    period = 15
    u = abs((s % period) / period * 2 - 1)
    d = u + abs(v) * 0.85
    if abs(v) > 0.86:
        return INK
    if d < 0.30: return PALE
    if d < 0.58: return GREEN
    if d < 0.80: return DEEP
    if d < 0.98: return LIGHT
    return SHADE if v > 0.35 or noise(x, y, 7) < 0.22 else BODY


def coil(g, cx, width, height, base, radius, offset):
    """One arch of the body rising out of the ground, as an ellipse."""
    a, b = width / 2, height
    steps = 900
    pts, s = [], 0.0
    for i in range(steps + 1):
        t = math.pi * i / steps
        p = (cx - a * math.cos(t), base - b * math.sin(t))
        if pts:
            s += math.dist(p, pts[-1][:2])
        pts.append((*p, s))
    x0, x1 = int(cx - a - radius) - 1, int(cx + a + radius) + 2
    for y in range(max(0, int(base - b - radius) - 1), base):
        for x in range(x0, x1):
            px, py = x + 0.5, y + 0.5
            best = min(pts[::4], key=lambda p: (p[0] - px) ** 2 + (p[1] - py) ** 2)
            dist = math.hypot(best[0] - px, best[1] - py)
            if dist <= radius:
                outside = ((px - cx) / a) ** 2 + ((py - base) / b) ** 2 > 1
                g.put(x, y, skin(best[2] + offset, dist / radius * (-1 if outside else 1), x, y))
    return pts[-1][2]


def rattle(g, x, base):
    """The tail standing up: a stack of segments, as in the logo, with the lines of its shaking."""
    y = base
    for width, tall, fill, rib in ((13, 5, BODY, DEEP), (11, 5, GREEN, SHADE), (9, 4, LIGHT, BODY), (7, 4, LIGHT, BODY), (5, 3, PALE, None)):
        y -= tall
        for r in range(tall):
            for c in range(width):
                corner = r in (0, tall - 1) and c in (0, width - 1)
                edge = c in (0, width - 1) or r == tall - 1
                rib_here = rib and 0 < r < tall - 1 and c % 2 == 0 and not edge
                if not corner:
                    g.put(x - width // 2 + c, y + r, INK if edge else rib if rib_here else fill)
    for side in (-1, 1):
        for i, (dx, dy) in enumerate(((7, 1), (8, 3), (8, 5), (7, 7))):
            g.put(x + side * dx, y + dy, GREEN if i % 3 else LIGHT)
            g.put(x + side * (dx + 3), y + dy, GREEN if i in (1, 2) else None)


def head(g, x, base):
    """The head, looking left, resting on the ground."""
    shape = ["......######....", "....##oooooo##..", "..##ooLLoooooo##", ".#ooooLLooDDoooo", "#oooKKooooooDDoo", "#ooooooooooooooo", ".##ssssssssssoo.", "...##########..."]
    colors = {"#": INK, "o": GREEN, "L": LIGHT, "K": INK, "D": DEEP, "s": PALE}
    top = base - len(shape)
    for r, row in enumerate(shape):
        for c, ch in enumerate(row):
            if ch != ".":
                g.put(x + c, top + r, colors[ch])
    for dx, dy in ((-1, 5), (-2, 5), (-3, 5), (-4, 4), (-4, 6)):
        g.put(x + dx, top + dy, "#c2413a")


def cactus(g, x, base, tall, color, dark):
    arm = max(3, tall // 3)
    for y in range(base - tall, base):
        for dx, c in ((-1, color), (0, color), (1, dark)):
            if not (y == base - tall and dx):
                g.put(x + dx, y, c)
    for side, up in ((-1, tall * 55 // 100), (1, tall * 40 // 100)):
        y = base - up
        for i in range(1, 4):
            g.put(x + side * (i + 1), y, color)
        for j in range(arm):
            g.put(x + side * 4, y - j, dark if side > 0 else color)
            g.put(x + side * 5, y - j, color if side > 0 and j < arm - 1 else None if side > 0 else color if j < arm - 1 else None)


def speckle(g, base):
    for y in range(base, g.rows):
        for x in range(g.cols):
            g.put(x, y, SPECKLE if noise(x, y, 3) < 0.16 else GROUND)


def band():
    g = Grid(266, 42, 6)
    base = 38
    for x, tall in ((12, 17), (58, 12), (104, 21), (171, 14), (208, 19), (258, 15)):
        cactus(g, x, base, tall, "#5a544d", "#3b3733")
    s = 0
    for cx, w, h in ((46, 44, 17), (90, 36, 11), (132, 50, 21), (178, 38, 13), (216, 34, 16)):
        s += coil(g, cx, w, h, base, 6.2, s)
    head(g, 8, base)
    rattle(g, 246, base)
    speckle(g, base)
    return g.svg()


def footer(night):
    g = Grid(200, 70, 8)
    if night:
        page, far, near, sky, disc = "#191816", "#262b1c", "#1f2417", ["#191816", "#1b1d17", "#1e2118", "#23281a"], PALE
        ground, dust, plant, plant_dark = "#12140d", "#1d2115", "#2c3320", "#20261a"
    else:
        page, far, near, sky, disc = "#faf9f5", "#c9d3a4", "#a9b97b", ["#faf9f5", "#f3f6e9", "#e9efd6", "#dde7c0"], GREEN
        ground, dust, plant, plant_dark = "#1d2115", "#2b3120", "#4f5e33", "#3b4727"
    horizon = 50
    for y in range(horizon):
        level = y / horizon * (len(sky) - 1)
        for x in range(g.cols):
            low = int(level)
            pick = low + (noise(x, y, 11) < level - low)
            g.put(x, y, sky[min(pick, len(sky) - 1)])
    cx, cy, r = 146, 27, 11
    for y in range(cy - r, cy + r + 1):
        for x in range(cx - r, cx + r + 1):
            if (x - cx) ** 2 + (y - cy) ** 2 <= r * r + 2 and not (not night and y > cy and y % 3 == 0):
                g.put(x, y, disc)
    if night:
        for y in range(4, 30):
            for x in range(g.cols):
                if noise(x, y, 21) < 0.006 and (x - cx) ** 2 + (y - cy) ** 2 > (r + 2) ** 2:
                    g.put(x, y, "#a8a39a")
    def mesa(left, right, top, color):
        for y in range(top, horizon + 3):
            slope = (y - top) * 0.55
            for x in range(int(left - slope), int(right + slope) + 1):
                g.put(x, y, color)
    for m in ((8, 34, 34), (60, 74, 30), (110, 128, 36), (168, 192, 33)):
        mesa(*m, far)
    for m in ((-6, 14, 41), (38, 58, 42), (84, 100, 40), (140, 160, 43), (188, 206, 41)):
        mesa(*m, near)
    for y in range(horizon + 2, g.rows):
        for x in range(g.cols):
            g.put(x, y, dust if noise(x, y, 5) < 0.10 else ground)
    base = 62
    for x, tall in ((16, 15), (52, 10), (98, 17), (176, 13)):
        cactus(g, x, base - 4, tall, plant, plant_dark)
    s = 0
    for cx2, w, h in ((52, 40, 13), (90, 32, 8), (126, 42, 15), (162, 28, 10)):
        s += coil(g, cx2, w, h, base, 5.6, s)
    head(g, 18, base)
    rattle(g, 186, base)
    return g.svg()


if __name__ == "__main__":
    out = Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
    (out / "band.svg").write_text(band())
    (out / "footer.svg").write_text(footer(False))
    (out / "footer-night.svg").write_text(footer(True))
