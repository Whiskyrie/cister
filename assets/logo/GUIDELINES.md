# cister logo: usage guide

## The idea

The seal carries the number **1098** written as a Cistercian numeral: one
stave with a digit in each corner. 1098 is the year Cîteaux Abbey was founded.
The glyph has six strokes besides the stave, one for each stage of the flow.

The wordmark is drawn with the same stroke as the glyph. No font is involved.

## Files

| File | When to use it |
|------|----------------|
| `cister-horizontal-color.svg` | default, on light backgrounds (README, docs) |
| `cister-horizontal-color-on-dark.svg` | default, on dark backgrounds |
| `cister-stacked-*.svg` | spaces taller than they are wide |
| `cister-symbol-color.svg` | the seal alone, from 48 px up (repository avatar) |
| `cister-symbol-small-*.svg` | the seal under 48 px (heavier stroke) |
| `cister-wordmark-*.svg` | the name alone, when the seal already appears nearby |
| `*-black.svg`, `*-white.svg` | one colour only: print, engraving, over photos |
| `favicon.svg`, `favicon.ico` | site icon (16, 32 and 48 px) |
| `cister-symbol-512.png`, `cister-horizontal-256.png` | where SVG is not accepted |
| `build_logo.py` | generates every SVG from the geometry (`python3 build_logo.py .`); edit there, not in the files |

## Colours

| Name | HEX | RGB | Use |
|------|-----|-----|-----|
| Rubric | `#B7410E` | 183, 65, 14 | the seal |
| Ink | `#1A1714` | 26, 23, 20 | wordmark on light backgrounds; dark background |
| Parchment | `#F4EFE6` | 244, 239, 230 | light background; wordmark on dark backgrounds |

Rubric comes from the red used to highlight passages in manuscripts, and it is
also the colour rust. Measured contrast: rubric on parchment 4.86:1, rubric on
white 5.56:1, ink on parchment 15.58:1. Rubric on ink is 3.21:1, which is fine
for the seal but not for small text.

The glyph is a cut-out: it shows whatever background sits behind the seal.

## Clear space and minimum size

- **Clear space:** keep at least twice the width of the glyph's stave around
  the logo (about 1/5 of the seal's height).
- **Main seal:** 48 px or larger.
- **Small cut:** under 48 px, down to a minimum of 16 px.
- **Horizontal:** minimum height of 48 px, because it contains the main seal.
- **Stacked:** minimum height of 96 px, for the same reason.

## Don't

- Don't swap the colours for others, and don't add gradients or shadows.
- Don't stretch, rotate or skew it.
- Don't redraw the wordmark with a font.
- Don't fill the glyph with a colour different from the background.
- Don't use the main seal at 16 px.

## Tested, and still open

Checked on renders: 48, 32 and 16 px at true size, enlarged without smoothing;
light and dark backgrounds; one colour in black and in white; mirrored and
rotated 180°; circular crop. At 16 px the main seal blurs and the small cut
stays sharp, aligned to the pixel grid. The final SVGs have no live text,
embedded images, filters or strokes: only filled paths, with coordinates on a
4-unit grid (16 for the small cut).

Reading the wordmark: a reader with no context, shown only the lettering, read
"cister" at first glance. They flagged two letters as slightly ambiguous: the
squared `s` recalls a 5, and the `r` (a stem with one arm at the top) could
pass for a squared `c`.

Still open before publishing widely:

- **Trademark:** no search has been done. Search the trademark databases and
  run a reverse image search first.
- **Print:** the colours exist only as HEX and RGB. There is no checked CMYK
  or Pantone equivalent.
- **Reversed version:** it uses the same geometry as the main one, with no
  optical adjustment.
