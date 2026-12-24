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
from marks import CURSOR, CURSOR_CENTER, DEEP, GRADIENT, LIGHT, MARK, MARK_SMALL, svg
from PIL import Image

FONT, ROOT = sys.argv[1], File(sys.argv[2])
BRAND, APP = ROOT / "brand", ROOT / "app"
ICONS = APP / "src-tauri/icons"
INSTALLER = APP / "src-tauri/installer"
INK_ON_DARK, INK_ON_LIGHT = "#ECEFFF", "#151A2D"
PAGE_ON_DARK, PAGE_ON_LIGHT = "#0D1020", "#F4F6FB"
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


def dots(width, height, color, opacity):
    """Le fond quadrillé des scènes de l'app"""
    return (
        f'<pattern id="bk-dots" width="12" height="12" patternUnits="userSpaceOnUse">'
        f'<circle cx="6" cy="6" r=".9" fill="{color}" fill-opacity="{opacity}"/></pattern>'
    ), f'<rect width="{width}" height="{height}" fill="url(#bk-dots)"/>'


def dmg_background():
    """L'app est posée sur l'écran de gauche, le dossier Applications sur celui de droite : la glisser rejoue le logo.
    Fond clair partout : le Finder écrit le nom des icônes en noir par-dessus."""
    pattern, grid = dots(660, 400, DEEP, 0.16)
    left, top, edge, right, bottom, r = 60, 52, 330, 600, 308, 24
    defs = pattern + (
        '<linearGradient id="bk-active" x1="0" y1="0" x2="1" y2="1">'
        '<stop offset="0" stop-color="#E4E0FF"/><stop offset="1" stop-color="#C3BAFF"/></linearGradient>'
        f'<linearGradient id="bk-frame" x1="{left}" y1="0" x2="{edge}" y2="0" gradientUnits="userSpaceOnUse">'
        f'<stop offset="0" stop-color="{LIGHT}"/><stop offset="1" stop-color="#8674FF"/></linearGradient>'
    )
    scale = 2.4
    x, y = edge - scale * CURSOR_CENTER, 180 - scale * CURSOR_CENTER
    trail = "".join(
        f'<circle cx="{edge - 32 - 14 * i}" cy="180" r="{3.6 - 0.6 * i:.1f}" fill="{DEEP}" fill-opacity="{0.6 - 0.18 * i:.2f}"/>'
        for i in range(3)
    )
    return svg(
        f'<rect width="660" height="400" fill="{PAGE_ON_LIGHT}"/>{grid}'
        f'<path d="M{edge - 8} {top}H{left + r}a{r} {r} 0 0 0 -{r} {r}V{bottom - r}a{r} {r} 0 0 0 {r} {r}H{edge - 8}" '
        'fill="#fff" fill-opacity=".7" stroke="url(#bk-frame)" stroke-width="4" stroke-linecap="round"/>'
        f'<path d="M{edge} {top - 2}H{right - r}a{r} {r} 0 0 1 {r} {r}V{bottom + 2 - r}a{r} {r} 0 0 1 -{r} {r}H{edge}Z" '
        'fill="url(#bk-active)"/>'
        f'{trail}<path transform="translate({x:.1f} {y:.1f}) scale({scale})" d="{CURSOR}" fill="{DEEP}" '
        'stroke="#fff" stroke-width="1.4" stroke-linejoin="round" paint-order="stroke"/>',
        defs,
        box="0 0 660 400",
    )


def setup_sidebar():
    pattern, grid = dots(164, 314, LIGHT, 0.2)
    glow = (
        '<radialGradient id="bk-glow" cx="82" cy="157" r="150" gradientUnits="userSpaceOnUse">'
        f'<stop offset="0" stop-color="{DEEP}" stop-opacity=".55"/><stop offset="1" stop-color="{DEEP}" stop-opacity="0"/>'
        "</radialGradient>"
    )
    return svg(
        f'<rect width="164" height="314" fill="{PAGE_ON_DARK}"/><rect width="164" height="314" fill="url(#bk-glow)"/>{grid}'
        f'<g transform="translate(26 101) scale(1.75)">{mark(MARK)}</g>',
        pattern + glow + GRADIENT,
        box="0 0 164 314",
    )


def picture(name, source, width):
    """Exportée au double de sa taille, pour les écrans à haute densité"""
    write(BRAND / f"installer/{name}.svg", source)
    data = cairosvg.svg2png(bytestring=source.encode(), output_width=2 * width)
    return Image.open(io.BytesIO(data)).convert("RGB")


INSTALLER.mkdir(exist_ok=True)
# À 144 points par pouce, le Finder l'affiche à sa taille
picture("dmg-background", dmg_background(), 660).save(INSTALLER / "dmg-background.png", dpi=(144, 144))
picture("setup-sidebar", setup_sidebar(), 164).save(INSTALLER / "setup-sidebar.bmp")
print("ok")
