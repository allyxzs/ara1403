#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the shadow-overlap stage UI: rose sun disc, dark moon disc
sliding across it, big coverage number, countdown cards.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = (251, 113, 133)   # #fb7185
VIOLET = (167, 139, 250)   # #a78bfa


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold \
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (18, 6, 13))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(18 + int(14 * y / H), 6, 13 + int(12 * y / H)))
    d.ellipse([760, -260, 1340, 320], fill=ACCENT + (42,))
    d.ellipse([-220, 430, 340, 990], fill=VIOLET + (34,))
    for i in range(46):  # deterministic stars
        x = (i * 173) % W
        y = (i * 97) % H
        d.ellipse([x, y, x + 3, y + 3], fill=(255, 241, 242, 150))
    # header pills
    d.rounded_rectangle([48, 36, 520, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1403 · Eclipse Scout", font=font(26, True), fill=(255, 241, 242))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=ACCENT if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True),
               fill=(42, 6, 13) if i == 0 else (255, 228, 230))
    d.text((52, 118), "Shadow-overlap stage · 2025–2030", font=font(30, True), fill=(255, 241, 242))
    # stage panel with overlapping discs
    d.rounded_rectangle([48, 180, 700, 690], 32, fill=(255, 255, 255, 14),
                        outline=(255, 255, 255, 50), width=2)
    cx, cy, r = 330, 420, 165
    for rr, a in [(r + 42, 36), (r + 22, 55)]:
        d.ellipse([cx - rr, cy - rr, cx + rr, cy + rr], fill=ACCENT + (a,))
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(253, 164, 175))
    d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=ACCENT, width=4)
    cov = 0.18 + 0.74 * t                     # coverage sweeps up in the gif
    mx = cx + (1 - cov) * 1.7 * r * 0.62
    mr = r - 7
    d.ellipse([mx - mr, cy - 26 - mr, mx + mr, cy - 26 + mr], fill=(9, 9, 11),
              outline=VIOLET + (210,), width=3)
    pct = int(round(cov * 100))
    d.text((520, 560), f"{pct}%", font=font(64, True), fill=ACCENT)
    d.text((522, 638), "of the disc covered", font=font(20), fill=(254, 205, 211))
    # slider
    d.rounded_rectangle([100, 648, 470, 662], 7, fill=(255, 255, 255, 40))
    d.rounded_rectangle([100, 648, 100 + 370 * cov, 662], 7, fill=ACCENT)
    # side countdown cards
    cards = [("NEXT ECLIPSE", "2027-02-06"), ("DAYS TO GO", "50"),
             ("SOLAR / LUNAR", "8 / 6"), ("SAROS", "6,585.32 d")]
    for i, (lab, val) in enumerate(cards):
        y = 180 + i * 132
        d.rounded_rectangle([732, y, 1152, y + 112], 28, fill=(255, 255, 255, 16),
                            outline=(255, 255, 255, 45))
        d.text((762, y + 16), lab, font=font(19, True), fill=ACCENT if i % 2 == 0 else VIOLET)
        d.text((762, y + 46), val, font=font(40, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.62).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
