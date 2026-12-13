#!/usr/bin/env python3
"""Generate TwoClient icons from the official dove artwork.

Sources (user-provided official artwork, committed under
packages/twoclient_app/assets/official/):
  TwoClient-Ribbon.svg        32x32 dove mark (rect-run paths)
  TwoClient-Ribbon-Header.svg 472x96 dove + pixel wordmark lockup

Outputs:
  packages/twoclient_app/icons/{32x32,64x64,128x128,128x128@2x,512x512,icon,StoreLogo,tray}.png
  packages/twoclient_app/icons/icon.ico
  packages/twoclient_app/assets/official/TwoClient-Ribbon-Header.png (black bg, README)
  packages/twoclient_app/assets/icons/icon-logo.svg  (currentColor mark)
  packages/twoclient_app/assets/logo.svg             (currentColor lockup)
"""
import pathlib
import re
import xml.etree.ElementTree as ET

from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = ROOT / "packages" / "twoclient_app"
ICONS = APP / "icons"
OFFICIAL = APP / "assets" / "official"
SVG_NS = "{http://www.w3.org/2000/svg}"

RUN = re.compile(r"M([\d.]+) ([\d.]+)H([\d.]+)v1H([\d.]+)Z")
TRANSFORM = re.compile(r"translate\(([-\d.]+)?[ ,]?([-\d.]+)?\)\s*scale\(([-\d.]+)?\)")


def hex_rgb(value: str) -> tuple[int, ...]:
    value = value.lstrip("#")
    return tuple(int(value[i:i + 2], 16) for i in (0, 2, 4)) + (255,)


def parse_transform(text: str | None) -> tuple[float, float, float]:
    if not text:
        return 0.0, 0.0, 1.0
    m = TRANSFORM.search(text)
    if not m:
        return 0.0, 0.0, 1.0
    tx = float(m.group(1) or 0)
    ty = float(m.group(2) or 0)
    s = float(m.group(3) or 1)
    return tx, ty, s


def iter_rects(elem, tx=0.0, ty=0.0, scale=1.0, inherited_fill=None):
    """Yield (x, y, w, h, fill) in root coords for rect-run paths and rects."""
    t = parse_transform(elem.get("transform"))
    if t != (0.0, 0.0, 1.0):
        # Compose: parent transform applied after this element's own.
        tx, ty, scale = tx + t[0] * scale, ty + t[1] * scale, scale * t[2]
    fill = elem.get("fill") or inherited_fill
    if elem.tag == SVG_NS + "path" and fill:
        for m in RUN.finditer(elem.get("d", "")):
            x1, y, x2 = float(m.group(1)), float(m.group(2)), float(m.group(3))
            x0, x1 = min(x1, x2), max(x1, x2)
            yield (tx + scale * x0, ty + scale * y, scale * (x1 - x0), scale, fill)
    if elem.tag == SVG_NS + "rect" and fill:
        yield (
            tx + scale * float(elem.get("x", 0)),
            ty + scale * float(elem.get("y", 0)),
            scale * float(elem.get("width", 0)),
            scale * float(elem.get("height", 0)),
            fill,
        )
    for child in elem:
        yield from iter_rects(child, tx, ty, scale, fill)


def rasterize(svg_path: pathlib.Path, width: int, bg=None) -> Image.Image:
    tree = ET.parse(svg_path)
    root = tree.getroot()
    vb = [float(v) for v in root.get("viewBox").split()]
    vb_w, vb_h = vb[2], vb[3]
    k = width / vb_w
    height = round(vb_h * k)
    img = Image.new("RGBA", (width, height), bg or (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    default_fill = root.get("fill")
    for x, y, w, h, fill in iter_rects(root):
        color = hex_rgb(fill if fill != "none" else default_fill or "#000000")
        draw.rectangle([x * k, y * k, (x + w) * k - 1, (y + h) * k - 1], fill=color)
    return img


def master_icon() -> Image.Image:
    """512px app icon: dove on black rounded square (official presentation)."""
    size = 512
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle([0, 0, size - 1, size - 1], radius=int(size * 0.22), fill=(0, 0, 0, 255))
    dove = rasterize(OFFICIAL / "TwoClient-Ribbon.svg", 448)
    img.alpha_composite(dove, ((size - dove.width) // 2, (size - dove.height) // 2))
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
        base.resize((px, px), Image.NEAREST).save(ICONS / name)
    base.save(
        ICONS / "icon.ico",
        format="ICO",
        sizes=[(256, 256), (128, 128), (64, 64), (48, 48), (32, 32), (16, 16)],
    )


def header_png() -> None:
    img = rasterize(OFFICIAL / "TwoClient-Ribbon-Header.svg", 1416, bg=(0, 0, 0, 255))
    img.save(OFFICIAL / "TwoClient-Ribbon-Header.png")


def recolor(source: pathlib.Path, dest: pathlib.Path) -> None:
    text = source.read_text(encoding="utf-8")
    text = re.sub(r'fill="#[0-9a-fA-F]{3,8}"', 'fill="currentColor"', text)
    dest.write_text(text, encoding="utf-8")


def main() -> None:
    ICONS.mkdir(parents=True, exist_ok=True)
    save_sizes(master_icon())
    header_png()
    recolor(OFFICIAL / "TwoClient-Ribbon.svg", APP / "assets" / "icons" / "icon-logo.svg")
    recolor(
        OFFICIAL / "TwoClient-Ribbon.svg",
        APP / "assets" / "icons" / "pixel" / "icon-logo.svg",
    )
    recolor(OFFICIAL / "TwoClient-Ribbon-Header.svg", APP / "assets" / "logo.svg")
    print("official logo assets written")


if __name__ == "__main__":
    main()
