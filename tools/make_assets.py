#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: dark premium turquoise scoreboard — KPI strip,
composite ring for the selected supplier, ranking rows with bars and
white goal ticks, met/missing pills.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
TEAL = (45, 212, 191)
CYAN = (34, 211, 238)
ROSE = (251, 113, 133)
ROWS = [
    ("Prisma Packaging", 93.2, 90, "+2.2", True),
    ("Vetor Components", 89.8, 88, "+3.6", True),
    ("Lume Electronics", 86.4, 84, "+3.7", True),
    ("Orion Metals", 83.5, 85, "-1.0", False),
    ("Mare Logistics", 80.0, 80, "+3.6", False),
    ("Serra Plastics", 62.3, 75, "-9.0", False),
]


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else \
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (3, 22, 20))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(3 + int(6 * y / H), 22 + int(16 * y / H), 20 + int(14 * y / H)))
    d.ellipse([-200, -240, 420, 320], fill=TEAL + (52,))
    d.ellipse([840, 430, 1380, 920], fill=CYAN + (40,))
    # top bar + language pills
    d.rounded_rectangle([48, 32, 560, 88], 28, fill=(255, 255, 255, 16), outline=TEAL + (90,))
    d.text((72, 46), "ARA 1247 · Supplier Scoreboard", font=font(25, True), fill=(236, 253, 245))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 32, x + 60, 88], 28, fill=TEAL if i == 0 else (255, 255, 255, 20))
        d.text((x + 15, 48), lab, font=font(20, True), fill=(4, 33, 29) if i == 0 else (204, 251, 241))
    d.text((52, 108), "Supplier numbers & goals", font=font(32, True), fill=(236, 253, 245))
    # KPI strip
    kpis = [("MEAN COMPOSITE", "82.52"), ("GOALS MET", "3 / 6"),
            ("GOALS MISSING", "3"), ("ORDERS", "877")]
    for i, (lab, val) in enumerate(kpis):
        x = 48 + i * 282
        d.rounded_rectangle([x, 158, x + 262, 252], 24, fill=(255, 255, 255, 15), outline=TEAL + (80,))
        d.text((x + 22, 174), lab, font=font(17, True), fill=TEAL)
        d.text((x + 22, 198), val, font=font(40, True), fill=(255, 255, 255))
    # hero ring (selected: Prisma 93.2)
    d.rounded_rectangle([48, 276, 430, 706], 30, fill=(255, 255, 255, 14), outline=TEAL + (80,), width=2)
    d.text((76, 298), "SELECTED SUPPLIER", font=font(18, True), fill=TEAL)
    cx, cy, r = 239, 470, 118
    d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=(255, 255, 255, 40), width=22)
    sweep = 360 * 0.932 * (0.82 + 0.18 * t)
    d.arc([cx - r, cy - r, cx + r, cy + r], start=-90, end=-90 + sweep, fill=TEAL, width=22)
    d.text((cx - 62, cy - 34), "93.2", font=font(56, True), fill=(255, 255, 255))
    d.text((cx - 70, cy + 32), "composite · elite", font=font(19), fill=(167, 216, 207))
    d.text((96, 624), "Prisma Packaging", font=font(26, True), fill=(236, 253, 245))
    d.rounded_rectangle([150, 658, 330, 694], 18, fill=TEAL + (55,), outline=TEAL)
    d.text((172, 665), "goal met +3.20", font=font(18, True), fill=(94, 234, 212))
    # ranking rows with goal ticks
    for i, (name, comp, target, trend, met) in enumerate(ROWS):
        y = 276 + i * 73
        d.rounded_rectangle([458, y, 1152, y + 62], 20,
                            fill=(255, 255, 255, 20 if i == 0 else 12),
                            outline=TEAL + (200,) if i == 0 else (255, 255, 255, 35),
                            width=2 if i == 0 else 1)
        d.ellipse([476, y + 10, 518, y + 52], fill=TEAL if i == 0 else (255, 255, 255, 28))
        d.text((489, y + 19), str(i + 1), font=font(21, True),
               fill=(4, 33, 29) if i == 0 else (236, 253, 245))
        d.text((532, y + 8), name, font=font(20, True), fill=(236, 253, 245))
        bx0, bx1, by = 532, 920, y + 40
        d.rounded_rectangle([bx0, by, bx1, by + 13], 7, fill=(255, 255, 255, 34))
        w = (bx1 - bx0) * comp / 100 * (0.86 + 0.14 * t)
        d.rounded_rectangle([bx0, by, bx0 + w, by + 13], 7, fill=TEAL if met else (250, 204, 21) if comp >= 65 else ROSE)
        tx = bx0 + (bx1 - bx0) * target / 100
        d.rectangle([tx - 2, by - 5, tx + 2, by + 18], fill=(255, 255, 255))
        d.text((938, y + 18), trend, font=font(19, True),
               fill=TEAL if trend.startswith("+") else ROSE)
        d.text((1010, y + 10), f"{comp:.1f}", font=font(34, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
