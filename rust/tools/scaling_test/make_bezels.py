"""Writes a bezel of one's own for each scaling test ROM (lot SCALING / BEZELS), in the layout of
The Bezel Project's: 1920 x 1080, the 4:3 screen x 240 to 1679, a hole with rounded corners, an
opaque rim around it that ends in a gradient, and sides of a colour of their own (NTSC blue, PAL
red, Dendy green) with a grid that shows any squeeze or stretch.

Usage: python make_bezels.py <user data folder>
Writes <user data>/bezels/Custom/Scaling Test (USA|Europe|Russia).png.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

W, H = 1920, 1080
AREA = (240, 0, 1680, 1080)
RIM = 30          # opaque rim, pixels of the bezel
FADE = 18         # its gradient towards the hole
RADIUS = 60


def bezel(colour, label):
    image = Image.new("RGBA", (W, H), colour + (255,))
    draw = ImageDraw.Draw(image)
    # A grid on the sides: squares of 60, to see a squeeze.
    for x in range(0, W, 60):
        draw.line([(x, 0), (x, H)], fill=(255, 255, 255, 255), width=2)
    for y in range(0, H, 60):
        draw.line([(0, y), (W, y)], fill=(255, 255, 255, 255), width=2)
    font = ImageFont.truetype("C:/Windows/Fonts/segoeuib.ttf", 72)
    for x in (120, W - 120):
        draw.text((x, H // 2), label, fill=(255, 255, 255, 255), font=font, anchor="mm",
                  stroke_width=4, stroke_fill=(0, 0, 0, 255))
    # The screen's frame: dark grey over the area.
    draw.rectangle(AREA, fill=(40, 40, 40, 255))
    # The hole's alpha: 0 inside, a gradient of FADE, opaque beyond, rounded corners.
    alpha = Image.new("L", (W, H), 255)
    a = ImageDraw.Draw(alpha)
    inner = (AREA[0] + RIM, AREA[1] + RIM, AREA[2] - RIM, AREA[3] - RIM)
    for step in range(FADE, -1, -1):
        level = int(255 * step / (FADE + 1) * 0.6)
        box = (inner[0] + FADE - step, inner[1] + FADE - step, inner[2] - FADE + step,
               inner[3] - FADE + step)
        a.rounded_rectangle(box, RADIUS, fill=level)
    a.rounded_rectangle((inner[0] + FADE, inner[1] + FADE, inner[2] - FADE, inner[3] - FADE),
                        RADIUS, fill=0)
    image.putalpha(alpha)
    return image


def main():
    root = Path(sys.argv[1]) / "bezels" / "Custom"
    root.mkdir(parents=True, exist_ok=True)
    for region, colour in (("USA", (30, 70, 170)), ("Europe", (170, 40, 40)),
                           ("Russia", (30, 130, 60))):
        label = {"USA": "NTSC", "Europe": "PAL", "Russia": "Dendy"}[region]
        bezel(colour, label).save(root / f"Scaling Test ({region}).png")
        print(root / f"Scaling Test ({region}).png")


if __name__ == "__main__":
    main()
