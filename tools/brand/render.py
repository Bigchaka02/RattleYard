#!/usr/bin/env python3
"""Regenerates every picture made from the logo and the name: run it after
changing crates/rattleyard/assets/logo.svg. Needs cairosvg, Pillow, fontTools.

At 32 px and below the logo's thin ribs are left out: they only blur there.
"""

import io
import re
from pathlib import Path

import cairosvg
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "crates/rattleyard/assets"
SITE = ROOT / "site"
INK = "#1d2115"

FULL = (ASSETS / "logo.svg").read_text()
# The ribs are the last group, the only one with this stroke width.
SMALL = re.sub(r'\s*<g stroke-linecap="round" stroke-width="7">.*?</g>', "", FULL, flags=re.S)
assert SMALL != FULL, "logo.svg has no ribs to leave out"


def logo(size):
    svg = SMALL if size <= 32 else FULL
    png = cairosvg.svg2png(bytestring=svg.encode(), output_width=size, output_height=size)
    return Image.open(io.BytesIO(png)).convert("RGBA")


def ico(path, sizes):
    pictures = [logo(s) for s in sorted(sizes, reverse=True)]
    pictures[0].save(path, sizes=[p.size for p in pictures], append_images=pictures[1:])


def wordmark(text, height):
    """`text` as outlines, cropped to its ink, in a green that shows on both of the footer's skies."""
    font = TTFont(ASSETS / "fonts/Geist-SemiBold.ttf")
    glyphs, names = font.getGlyphSet(), font.getBestCmap()
    pen, bounds, x = SVGPathPen(glyphs, ntos=lambda n: f"{n:g}"), BoundsPen(glyphs), 0
    for c in text:
        name = names[ord(c)]
        for p in (pen, bounds):
            glyphs[name].draw(TransformPen(p, (1, 0, 0, -1, x, 0)))
        x += glyphs[name].width
    x0, y0, x1, y1 = bounds.bounds
    width = round((x1 - x0) / (y1 - y0) * height)
    return width, (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="{x0:g} {y0:g} {x1 - x0:g} {y1 - y0:g}"><path fill="#5a8a12" d="{pen.getCommands()}"/></svg>\n'
    )


def badge():
    text = 'font-family="Verdana,Geneva,DejaVu Sans,sans-serif" font-size="110" text-anchor="middle" text-rendering="geometricPrecision"'
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" width="116" height="20" role="img" aria-label="Listed on RattleYard">'
        "<title>Listed on RattleYard</title>"
        '<clipPath id="r"><rect width="116" height="20" rx="3"/></clipPath>'
        f'<g clip-path="url(#r)"><rect width="52" height="20" fill="{INK}"/><rect x="52" width="64" height="20" fill="#7ab51d"/></g>'
        f'<g {text}><g transform="scale(.1)"><text x="260" y="140" fill="#fff" textLength="450">listed on</text>'
        f'<text x="840" y="140" fill="{INK}" textLength="560">RattleYard</text></g></g></svg>\n'
    )


def main():
    logo(256).save(ASSETS / "logo-256.png", optimize=True)
    logo(64).save(ASSETS / "logo-64.png", optimize=True)
    ico(ASSETS / "rattleyard.ico", [16, 24, 32, 48, 64, 128, 256])
    ico(SITE / "favicon.ico", [16, 32, 48])
    # iPhones round the corners themselves and show transparency as black.
    touch = Image.new("RGBA", (180, 180), INK)
    touch.alpha_composite(logo(180))
    touch.convert("RGB").save(SITE / "apple-touch-icon.png", optimize=True)
    width, svg = wordmark("rattleyard", 94)
    (SITE / "art/wordmark.svg").write_text(svg)
    (SITE / "badge.svg").write_text(badge())
    print(f"done; the wordmark is {width} x 94")


if __name__ == "__main__":
    main()
