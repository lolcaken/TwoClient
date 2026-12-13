#!/usr/bin/env python3
"""Generate the TwoClient icon set and wordmark (pixel-block '2' identity).

Writes packages/twoclient_app/icons/*.png, icon.ico and
packages/twoclient_app/assets/logo.svg. Original artwork: dark rounded
square, teal blocky digit two with a lime accent block.
"""
import pathlib

from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent
ICONS = ROOT / "packages" / "twoclient_app" / "icons"
LOGO = ROOT / "packages" / "twoclient_app" / "assets" / "logo.svg"

BG = (16, 19, 26, 255)
FG = (45, 212, 191, 255)
ACCENT = (163, 230, 53, 255)

TWO = [
    "01110",
    "10001",
    "00001",
    "00010",
    "00100",
    "01000",
    "11111",
]

FONT = {
    "T": ["11111", "00100", "00100", "00100", "00100", "00100", "00100"],
    "w": ["00000", "00000", "10001", "10001", "10001", "10101", "01010"],
    "o": ["00000", "00000", "01110", "10001", "10001", "10001", "01110"],
    "C": ["01110", "10001", "10000", "10000", "10000", "10001", "01110"],
    "l": ["01100", "01100", "01100", "01100", "01100", "01100", "01110"],
    "i": ["00100", "00100", "01110", "00100", "00100", "00100", "01110"],
    "e": ["00000", "00000", "01110", "10001", "11111", "10000", "01110"],
    "n": ["00000", "00000", "10001", "11001", "10101", "10001", "10001"],
    "t": ["00100", "00100", "01110", "00100", "00100", "00101", "00010"],
}


def master(size: int = 512) -> Image.Image:
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    radius = int(size * 0.22)
    draw.rounded_rectangle([0, 0, size - 1, size - 1], radius=radius, fill=BG)
    cell = size // 11
    grid_w = cell * 5
    grid_h = cell * 7
    x0 = (size - grid_w) // 2
    y0 = (size - grid_h) // 2
    for row, line in enumerate(TWO):
        for col, bit in enumerate(line):
            if bit != "1":
                continue
            x = x0 + col * cell
            y = y0 + row * cell
            # Lime accent is the final block of the digit's foot bar.
            fill = ACCENT if (row, col) == (6, 4) else FG
            draw.rounded_rectangle(
                [x + 3, y + 3, x + cell - 4, y + cell - 4],
                radius=max(2, cell // 4),
                fill=fill,
            )
    return img


def save_sizes(base: Image.Image) -> None:
    targets = {
        "icon.png": 512,
        "512x512.png": 512,
        "128x128@2x.png": 256,
        "128x128.png": 128,
        "64x64.png": 64,
        "32x32.png": 32,
        "StoreLogo.png": 50,
        "tray.png": 64,
    }
    for name, px in targets.items():
        img = base.resize((px, px), Image.NEAREST)
        img.save(ICONS / name)
    base.save(
        ICONS / "icon.ico",
        format="ICO",
        sizes=[(256, 256), (128, 128), (64, 64), (48, 48), (32, 32), (16, 16)],
    )


def icon_logo() -> None:
    """Monochrome pixel-2 mark used for IconLogo in navbars/dialogs."""
    path = ROOT / "packages" / "twoclient_app" / "assets" / "icons" / "icon-logo.svg"
    cw, ch = 24 / 5, 24 / 7
    rects = []
    for row, line in enumerate(TWO):
        for col, bit in enumerate(line):
            if bit == "1":
                rects.append(
                    f'<rect x="{col * cw:.2f}" y="{row * ch:.2f}" '
                    f'width="{cw - 0.7:.2f}" height="{ch - 0.7:.2f}" rx="0.8"/>'
                )
    svg = (
        '<svg width="24" height="24" viewBox="0 0 24 24" fill="currentColor" '
        'xmlns="http://www.w3.org/2000/svg">' + "".join(rects) + "</svg>\n"
    )
    path.write_text(svg, encoding="utf-8")


def wordmark() -> None:
    text = "TwoClient"
    cell = 5
    gap = 5
    char_w = 5 * cell
    width = len(text) * (char_w + gap) - gap
    height = 7 * cell
    rects = []
    for ci, ch in enumerate(text):
        glyph = FONT[ch]
        ox = ci * (char_w + gap)
        for row, line in enumerate(glyph):
            for col, bit in enumerate(line):
                if bit == "1":
                    rects.append(
                        f'<rect x="{ox + col * cell}" y="{row * cell}" '
                        f'width="{cell}" height="{cell}" rx="1"/>'
                    )
    svg = (
        f'<svg width="{width}" height="{height}" viewBox="0 0 {width} {height}" '
        f'fill="currentColor" xmlns="http://www.w3.org/2000/svg">'
        + "".join(rects)
        + "</svg>\n"
    )
    LOGO.write_text(svg, encoding="utf-8")


def main() -> None:
    ICONS.mkdir(parents=True, exist_ok=True)
    save_sizes(master())
    wordmark()
    icon_logo()
    print("icons and wordmark written")


if __name__ == "__main__":
    main()
