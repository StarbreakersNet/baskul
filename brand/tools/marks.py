"""Marques de Baskul, "Le passage" : un seul cadre pour deux écrans, et le curseur qui franchit leur bord commun.
Géométrie dans un carré de 64, réduite à un seul tracé plein : ni masque ni clip, il se dessine pareil partout."""
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.svgLib.path import parse_path
from pathops import Path, PathOp, op

LIGHT, DEEP = "#B3AEFF", "#5B36E8"
GRADIENT = (
    '<linearGradient id="bk-mark" x1="4" y1="10" x2="60" y2="54" gradientUnits="userSpaceOnUse">'
    f'<stop offset="0" stop-color="{LIGHT}"/><stop offset="1" stop-color="{DEEP}"/></linearGradient>'
)
CURSOR = (
    "M1.5 .4L19.2 7.3C20.4 7.8 20.35 9.5 19.1 9.9L12.3 12.3L9.9 19.1"
    "C9.5 20.35 7.8 20.4 7.3 19.2L.4 1.5C.12 .75 .75 .12 1.5 .4Z"
)
CURSOR_CENTER = 8.2
ARC = 0.4477


def shape(commands, transform=(1, 0, 0, 1, 0, 0)):
    path = Path()
    parse_path(commands, TransformPen(path.getPen(glyphSet=None), transform))
    return path


def cursor(x, y, scale):
    return shape(CURSOR, (scale, 0, 0, scale, x - scale * CURSOR_CENTER, y - scale * CURSOR_CENTER))


def screen(x, y, w, h, left, right):
    """Rectangle, rayon des deux coins de gauche et des deux coins de droite"""
    a, b, ka, kb = left, right, left * ARC, right * ARC
    return shape(
        f"M{x + a} {y}H{x + w - b}C{x + w - kb} {y} {x + w} {y + kb} {x + w} {y + b}V{y + h - b}"
        f"C{x + w} {y + h - kb} {x + w - kb} {y + h} {x + w - b} {y + h}H{x + a}"
        f"C{x + ka} {y + h} {x} {y + h - ka} {x} {y + h - a}V{y + a}C{x} {y + ka} {x + ka} {y} {x + a} {y}Z"
    )


def passage(x, y, w, h, radius, stroke, gap, cursor_at, cursor_scale, edge=32):
    """Écran quitté en contour, ouvert sur le bord commun ; écran actif plein ; le curseur s'inverse au passage"""
    left_side = shape(f"M0 0H{edge}V64H0Z")
    frame = op(
        screen(x, y, w, h, radius, radius),
        screen(x + stroke, y + stroke, w - 2 * stroke, h - 2 * stroke, radius - stroke, radius - stroke),
        PathOp.DIFFERENCE,
    )
    frame = op(frame, shape(f"M0 0H{edge - gap}V64H0Z"), PathOp.INTERSECTION)
    pointer = cursor(*cursor_at, cursor_scale)
    active = op(screen(edge, y, x + w - edge, h, 0, radius), pointer, PathOp.DIFFERENCE)
    return op(op(frame, active, PathOp.UNION), op(pointer, left_side, PathOp.INTERSECTION), PathOp.UNION)


def commands(path):
    pen = SVGPathPen(None, ntos=lambda v: f"{v:.2f}".rstrip("0").rstrip("."))
    path.draw(pen)
    return pen.getCommands()


MARK = commands(passage(2.5, 12.5, 59, 39, 9, 3.2, 2.4, (32.2, 33), 1.32))
# 16 à 32 px : cadre épais, curseur plus grand, bord commun plus ouvert
MARK_SMALL = commands(passage(2, 8, 60, 48, 10, 5.6, 4.5, (33, 34), 1.75))


def svg(body, defs="", box="0 0 64 64", title="Baskul"):
    head = f"<defs>{defs}</defs>" if defs else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{box}" role="img" aria-label="{title}">{head}{body}</svg>\n'
