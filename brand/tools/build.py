"""Régénère les logos et les icônes de Baskul.
Usage : python3 build.py <SpaceGrotesk[wght].ttf> <racine du dépôt>
Dépendances : pip install cairosvg fonttools pillow skia-pathops"""
import io
import sys
from pathlib import Path as File

import cairosvg
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from marks import GRADIENT, MARK, MARK_SMALL, svg
from PIL import Image

FONT, ROOT = sys.argv[1], File(sys.argv[2])
BRAND, APP = ROOT / "brand", ROOT / "app"
ICONS = APP / "src-tauri/icons"
INK_ON_DARK, INK_ON_LIGHT = "#ECEFFF", "#151A2D"
SMALL_UP_TO = 48


def wordmark(text="baskul", tracking=-0.02):
    """Nom en Space Grotesk SemiBold, converti en tracé : aucune police à embarquer"""
    font = instantiateVariableFont(TTFont(FONT), {"wght": 600})
    glyphs, cmap, metrics = font.getGlyphSet(), font.getBestCmap(), font["hmtx"]
    em, x, parts = font["head"].unitsPerEm, 0, []
    for char in text:
        pen = SVGPathPen(glyphs, ntos=lambda v: f"{v:.0f}")
        glyphs[cmap[ord(char)]].draw(TransformPen(pen, (1, 0, 0, -1, x, 0)))
        parts.append(pen.getCommands())
        x += metrics[cmap[ord(char)]][0] + tracking * em
    return "".join(parts), round(x - tracking * em)


def write(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content)


def mark(commands, fill="url(#bk-mark)"):
    return f'<path d="{commands}" fill="{fill}"/>'


NAME, NAME_WIDTH = wordmark()


def lockup(ink, fill="url(#bk-mark)", defs=GRADIENT):
    name = f'<path transform="translate(74 45) scale(.0375)" fill="{ink}" d="{NAME}"/>'
    return svg(mark(MARK, fill) + name, defs, box=f"0 0 {round(74 + NAME_WIDTH * 0.0375 + 3)} 64")


write(BRAND / "logo/baskul-mark.svg", svg(mark(MARK), GRADIENT))
write(BRAND / "logo/baskul-mark-small.svg", svg(mark(MARK_SMALL), GRADIENT))
write(BRAND / "logo/baskul-mark-mono.svg", svg(mark(MARK, "currentColor")))
write(BRAND / "logo/baskul-mark-small-mono.svg", svg(mark(MARK_SMALL, "currentColor")))
write(BRAND / "logo/baskul-logo-dark-bg.svg", lockup(INK_ON_DARK))
write(BRAND / "logo/baskul-logo-light-bg.svg", lockup(INK_ON_LIGHT))
write(BRAND / "logo/baskul-logo-mono.svg", lockup("currentColor", "currentColor", ""))
write(
    BRAND / "logo/baskul-wordmark.svg",
    svg(f'<path transform="translate(0 740)" fill="currentColor" d="{NAME}"/>', box=f"0 0 {NAME_WIDTH} 760"),
)
write(APP / "src/assets/logo.svg", svg(mark(MARK_SMALL), GRADIENT))
write(APP / "src/assets/wordmark.svg", (BRAND / "logo/baskul-wordmark.svg").read_text())

TILE = (
    '<linearGradient id="bk-tile" x1="0" y1="0" x2="0" y2="1">'
    '<stop offset="0" stop-color="#8674FF"/><stop offset="1" stop-color="#5532DC"/></linearGradient>'
)


def icon(is_small, margin, radius):
    """Marque blanche sur le violet de Baskul ; `margin` : marge du gabarit macOS, presque nulle sous Windows"""
    side = 1024 - 2 * margin
    scale = side * (0.78 if is_small else 0.72) / 64
    offset = 512 - 32 * scale
    return svg(
        f'<rect x="{margin}" y="{margin}" width="{side}" height="{side}" rx="{radius}" fill="url(#bk-tile)"/>'
        f'<rect x="{margin + 2}" y="{margin + 2}" width="{side - 4}" height="{side - 4}" rx="{radius - 2}" '
        'fill="none" stroke="#fff" stroke-opacity=".16" stroke-width="4"/>'
        f'<path transform="translate({offset:.1f} {offset:.1f}) scale({scale:.3f})" fill="#fff" '
        f'd="{MARK_SMALL if is_small else MARK}"/>',
        TILE,
        box="0 0 1024 1024",
    )


SOURCES = {
    "app-icon": icon(False, 100, 185),
    "app-icon-small": icon(True, 100, 185),
    "windows-icon": icon(False, 16, 200),
    "windows-icon-small": icon(True, 16, 200),
}
for name, source in SOURCES.items():
    write(BRAND / f"{name}.svg", source)


def png(system, size):
    source = SOURCES[f"{system}-icon-small" if size <= SMALL_UP_TO else f"{system}-icon"]
    data = cairosvg.svg2png(bytestring=source.encode(), output_width=size, output_height=size)
    return Image.open(io.BytesIO(data)).convert("RGBA")


for name, size in {"32x32": 32, "128x128": 128, "128x128@2x": 256, "icon": 512}.items():
    png("app", size).save(ICONS / f"{name}.png")
icns = [16, 32, 64, 128, 256, 512, 1024]
png("app", 1024).save(ICONS / "icon.icns", append_images=[png("app", n) for n in icns[:-1]])
# Toutes les tailles que Windows demande, de 100 à 300 % : il ne réduit jamais une image plus grande
ico = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
png("windows", 256).save(
    ICONS / "icon.ico", sizes=[(n, n) for n in ico], append_images=[png("windows", n) for n in ico]
)
print("ok")
