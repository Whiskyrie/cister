"""Generates every cister logo variant from the geometry below.

Usage: build_logo.py <output dir> [--check]   (--check also writes the review sheet _check.svg)
"""
import sys
from pathlib import Path

OUT = Path(sys.argv[1])
RUBRIC, INK, PARCH = "#B7410E", "#1A1714", "#F4EFE6"

TILE = "M56 0H200A56 56 0 0 1 256 56V200A56 56 0 0 1 200 256H56A56 56 0 0 1 0 200V56A56 56 0 0 1 56 0Z"
# 1098: stroke 24, counter 32, 4-unit grid
GLYPH = "M60 40H140V96H172V40H196V120H140V216H60V192H116V120H60ZM84 64H116V96H84Z"
# cut for sizes under 48 px: stroke 32, 16-unit grid
GLYPH_SMALL = "M48 48H144V112H176V48H208V144H144V208H48V176H112V144H48ZM80 80H112V112H80Z"

# letters: x-height 120, ascender 48, stroke 24; origin at the top of the x-height
LETTERS = {
    "c": (96, "M0 0H96V24H24V96H96V120H0Z"),
    "i": (24, "M0 0H24V120H0ZM0 -48H24V-24H0Z"),
    "s": (96, "M0 0H96V24H24V48H96V120H0V96H72V72H0Z"),
    "t": (84, "M24 -48H48V0H84V24H48V96H84V120H24V24H0V0H24Z"),
    "e": (96, "M0 0H96V72H24V96H96V120H0ZM24 24H72V48H24Z"),
    "r": (72, "M0 0H72V24H24V120H0Z"),
}
GAP = 24


def shift(d, dx, dy):
    """Shifts a path made only of absolute M/H/V/Z commands."""
    out, i, toks = [], 0, d.replace("M", " M ").replace("H", " H ").replace("V", " V ").replace("Z", " Z ").split()
    while i < len(toks):
        t = toks[i]
        if t == "M":
            out.append(f"M{int(toks[i+1]) + dx} {int(toks[i+2]) + dy}"); i += 3
        elif t == "H":
            out.append(f"H{int(toks[i+1]) + dx}"); i += 2
        elif t == "V":
            out.append(f"V{int(toks[i+1]) + dy}"); i += 2
        else:
            out.append("Z"); i += 1
    return "".join(out)


def wordmark(x0, ytop):
    """Single path for 'cister'; returns (d, width)."""
    x, parts = x0, []
    for ch in "cister":
        w, d = LETTERS[ch]
        parts.append(shift(d, x, ytop))
        x += w + GAP
    return "".join(parts), x - GAP - x0


WM_W = wordmark(0, 0)[1]


def svg(w, h, title, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img" '
            f'aria-labelledby="title">\n  <title id="title">{title}</title>\n{body}</svg>\n')


def symbol(fill, glyph=GLYPH, dx=0, dy=0):
    t = f' transform="translate({dx} {dy})"' if dx or dy else ""
    return f'  <g id="symbol"{t}><path fill="{fill}" fill-rule="evenodd" d="{TILE}{glyph}"/></g>\n'


def word(fill, x0, ytop):
    return f'  <g id="wordmark"><path fill="{fill}" fill-rule="evenodd" d="{wordmark(x0, ytop)[0]}"/></g>\n'


H_W = 256 + 64 + WM_W          # horizontal: seal, 64 gap, wordmark
S_W, S_H = WM_W, 256 + 48 + 168  # stacked
S_DX = (S_W - 256) // 2

files = {}
for name, tile, text in (("color", RUBRIC, INK), ("color-on-dark", RUBRIC, PARCH), ("black", "#000000", "#000000"),
                         ("white", "#FFFFFF", "#FFFFFF")):
    if name != "color-on-dark":
        files[f"cister-symbol-{name}.svg"] = svg(256, 256, "cister", symbol(tile))
        files[f"cister-symbol-small-{name}.svg"] = svg(256, 256, "cister", symbol(tile, GLYPH_SMALL))
    files[f"cister-horizontal-{name}.svg"] = svg(H_W, 256, "cister", symbol(tile) + word(text, 320, 68))
    files[f"cister-stacked-{name}.svg"] = svg(S_W, S_H, "cister", symbol(tile, dx=S_DX) + word(text, 0, 352))
for name, text in (("black", "#000000"), ("white", "#FFFFFF")):
    files[f"cister-wordmark-{name}.svg"] = svg(WM_W, 168, "cister", word(text, 0, 48))
files["favicon.svg"] = files["cister-symbol-small-color.svg"]

OUT.mkdir(parents=True, exist_ok=True)
for name, text in files.items():
    (OUT / name).write_text(text, encoding="utf-8")

print(f"{len(files)} files; wordmark {WM_W} wide; horizontal {H_W}x256; stacked {S_W}x{S_H}")
if "--check" not in sys.argv:
    sys.exit(0)


# review sheet (not a deliverable; it has live text)
def at(x, y, s, inner):
    return f'<g transform="translate({x} {y}) scale({s})">{inner}</g>'


def sym(fill, glyph=GLYPH):
    return f'<path fill="{fill}" fill-rule="evenodd" d="{TILE}{glyph}"/>'


def lock(tile, text):
    return sym(tile) + f'<path fill="{text}" fill-rule="evenodd" d="{wordmark(320, 68)[0]}"/>'


def stack(tile, text):
    return (f'<g transform="translate({S_DX} 0)">{sym(tile)}</g>'
            f'<path fill="{text}" fill-rule="evenodd" d="{wordmark(0, 352)[0]}"/>')


def label(x, y, t, fill="#666"):
    return f'<text x="{x}" y="{y}" font-family="sans-serif" font-size="13" fill="{fill}">{t}</text>'


b = [f'<rect width="1200" height="760" fill="{PARCH}"/>', f'<rect x="600" width="600" height="760" fill="{INK}"/>']
b += [at(40, 40, 0.75, sym(RUBRIC)), at(260, 40, 0.75, sym("#000000")), at(640, 40, 0.75, sym(RUBRIC)),
      at(860, 40, 0.75, sym("#FFFFFF"))]
b += [at(40, 270, 0.5, lock(RUBRIC, INK)), at(640, 270, 0.5, lock(RUBRIC, PARCH)),
      at(40, 430, 0.4, stack(RUBRIC, INK)), at(640, 430, 0.4, stack("#FFFFFF", "#FFFFFF"))]
x = 330
for px in (64, 48, 32, 16):
    b.append(at(x, 470 - px, px / 256, sym(RUBRIC)))
    b.append(at(x, 580 - px, px / 256, sym(RUBRIC, GLYPH_SMALL)))
    x += px + 24
b += [label(330, 490, "main: 64, 48, 32, 16 px"), label(330, 600, "small cut: 64, 48, 32, 16 px")]
b.append(f'<clipPath id="c"><circle cx="128" cy="128" r="128"/></clipPath>')
b.append(at(920, 440, 0.6, f'<g clip-path="url(#c)">{sym(RUBRIC)}</g>'))
b.append(label(920, 620, "circular crop", "#bbb"))
b.append(at(330, 640, 0.35, f'<g transform="translate(256 0) scale(-1 1)">{sym("#000000")}</g>'))
b.append(at(440, 640, 0.35, f'<g transform="rotate(180 128 128)">{sym("#000000")}</g>'))
b.append(label(330, 748, "mirrored · rotated 180°"))
(OUT / "_check.svg").write_text(
    f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 760" width="1200" height="760">{"".join(b)}</svg>\n',
    encoding="utf-8")
