#!/usr/bin/env python3
"""Draws the social preview picture: python3 tools/brand/hero.py <logo.svg> <band.svg> <font dir> <hero.png>"""
import io, sys
import cairosvg
from PIL import Image, ImageDraw, ImageFont
logo, band, fonts, out = sys.argv[1:]
W, H = 1280, 640
def svg(path, width): return Image.open(io.BytesIO(cairosvg.svg2png(url=path, output_width=width))).convert("RGBA")
img = Image.new("RGB", (W, H), "#faf9f5")
art = svg(band, 1596); img.paste(art, (-150, H - 252), art)
mark = svg(logo, 92); img.paste(mark, (84, 78), mark)
d = ImageDraw.Draw(img)
semi = lambda n: ImageFont.truetype(f"{fonts}/Geist-SemiBold.ttf", n)
regular = lambda n: ImageFont.truetype(f"{fonts}/Geist-Regular.ttf", n)
d.text((196, 96), "rattleyard", font=semi(48), fill="#1f1e1d")
d.text((84, 196), "Software written in Rattle,\nready to run.", font=semi(66), fill="#1f1e1d", spacing=10)
d.text((88, 384), "Find it by the program you use. See what was proved.", font=regular(28), fill="#4a4945")
img.save(out)
