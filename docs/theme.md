# The themes

A theme is twelve colour tokens, each with a light and a dark value, and one
font. The plain theme is the default look of every picture. It sits inside any
document, in light mode and in dark mode. Three more themes ship:
`rosette`, `blueprint` and `ink`. `horsegirl draw --theme <name>` picks one.

A theme changes colours and the font only. The core measures every label in
the plain font, so each box, line and label keeps its place under every theme.

## How a page restyles it

Each token is the CSS variable `--hg-<name>`. A page that holds the SVG inline
sets a variable to change that colour. Where the page sets none, the picture
uses the value in the table. The picture follows the reader's colour scheme.
A page sets `--hg-scheme` to `light` or `dark` to force one.

## The tokens

| Token | Light | Dark | Paints |
| --- | --- | --- | --- |
| `--hg-ink` | `#1F2328` | `#E6E8EB` | Text and arrow strokes |
| `--hg-paper` | `#FFFFFF` | `#15171B` | The fill of a thing |
| `--hg-line` | `#D8DCE2` | `#343941` | The stroke of a group |
| `--hg-muted` | `#667080` | `#9AA4B2` | The stroke of a thing |
| `--hg-accent` | `#2F5FD0` | `#7AA2FF` | Arrow heads and the first owner stroke |
| `--hg-accent-ink` | `#FFFFFF` | `#0B1020` | Text on an accent fill |
| `--hg-c0` | `#F3F4F6` | `#23272E` | The fill of a group |
| `--hg-c1` | `#E1EAFB` | `#1D2B47` | The fill of the first owner |
| `--hg-c2` | `#E0F2E8` | `#17322A` | The fill of the second owner |
| `--hg-c3` | `#FAEFD6` | `#3A2F17` | The fill of the third owner |
| `--hg-s2` | `#1F7A55` | `#5FCB9B` | The stroke of the second owner |
| `--hg-s3` | `#A8621B` | `#E3A75C` | The stroke of the third owner |

The font is `--hg-font`. Its value is `Arial, "Liberation Sans", Helvetica,
sans-serif`. The core measures every label in Arial widths, under every theme.
Each label carries `textLength`, its measured width, and
`lengthAdjust="spacingAndGlyphs"`. A theme file can name another face, and
positions stay the same, but the label is held to its Arial width. A face that
is wider than Arial, such as a monospace face or Georgia, is drawn narrower
than its natural width. A narrower face is drawn wider. Every shipped theme
uses the plain font for this reason. A label with a character outside the
metrics table carries neither attribute and keeps its natural width.

A label keeps its white space. The rule `.horsegirl .label` sets
`white-space: pre`, so a leading, trailing or repeated space is drawn, and the
measured width and the drawn width agree.

## The margin

The picture keeps 16 px clear on each side: no box, line, arrow head or label
lies nearer than that to the edge of the view box. The page rectangle covers
the margin, so it has the colour of `--hg-paper`. A CSS variable cannot move a
view box, so the margin is a constant of the core, `theme::MARGIN`, and not a
`--hg-` variable. A host that draws with the library passes another size to
`svg::draw_with_margin`, or to `svg::draw_with` with a theme.

## The other themes

Each cell holds the light value, then the dark value.

| Token | `rosette` | `blueprint` | `ink` |
| --- | --- | --- | --- |
| `--hg-ink` | `#17181C` / `#F5F5F7` | `#173B6C` / `#CFE1FF` | `#000000` / `#FFFFFF` |
| `--hg-paper` | `#FFFFFF` / `#17181C` | `#F3F7FC` / `#0D1F38` | `#FFFFFF` / `#000000` |
| `--hg-line` | `#CBCCD3` / `#43454E` | `#C5D5EA` / `#27426B` | `#BDBDBD` / `#555555` |
| `--hg-muted` | `#767985` / `#767985` | `#5C7AA3` / `#8FB0DD` | `#555555` / `#AAAAAA` |
| `--hg-accent` | `#C92C6D` / `#EA6FA3` | `#C2410C` / `#FFA94D` | `#000000` / `#FFFFFF` |
| `--hg-accent-ink` | `#FFFFFF` / `#2E0A1A` | `#FFFFFF` / `#2B1400` | `#FFFFFF` / `#000000` |
| `--hg-c0` | `#F5F5F7` / `#212228` | `#FFFFFF` / `#132A4A` | `#FFFFFF` / `#000000` |
| `--hg-c1` | `#FDF2F7` / `#2E0A1A` | `#DCE9FA` / `#1B3A66` | `#FFFFFF` / `#000000` |
| `--hg-c2` | `#E7EEFB` / `#131D36` | `#E4F3F1` / `#143A44` | `#FFFFFF` / `#000000` |
| `--hg-c3` | `#F9EFDC` / `#2C2010` | `#FFF1E0` / `#3B2A14` | `#FFFFFF` / `#000000` |
| `--hg-s2` | `#2553C0` / `#7FA8FF` | `#0F766E` / `#5EEAD4` | `#555555` / `#AAAAAA` |
| `--hg-s3` | `#8A5300` / `#E8AC5F` | `#D9480F` / `#FFA94D` | `#888888` / `#777777` |

- `rosette` has the colours of the website: a pink accent on a cool grey and
  white. Each value is the one that `.hg-brand` in
  `site/system/tokens/semantic.css` gives. The second owner stroke is blue,
  because green and pink are close under deuteranopia. Its font is the plain
  font.
- `blueprint` is navy ink on a pale blue paper, with an orange accent. Its
  font is the plain font.
- `ink` is black on white, for print. Every owner keeps the paper fill, and
  the owners differ by the grey of their stroke. Its font is the plain font.

## A theme file

`--theme` and `theme check` also take the path of a theme file. The file is
one JSON object. Each key is a token without `--hg-`, and its value is the
light and the dark colour as `#RRGGBB`. The key `font` names a font stack. A
token the file does not name keeps its plain value.

```json
{
  "accent": ["#AA0000", "#FF8080"],
  "font": "Georgia, serif"
}
```

## The palette and the `owner` fact

The palette follows the fact that the lens binds to `colour`. The flow lens
binds `colour: owner`, so the palette follows the `owner` fact. The owners are numbered in the order
that their things appear in the picture. The first owner gets `--hg-c1` and
the accent stroke, the second gets `--hg-c2` and `--hg-s2`, and the third gets
`--hg-c3` and `--hg-s3`. A fourth owner starts again at the first. A thing
with no owner keeps `--hg-paper`. The class `slot-1`, `slot-2` or `slot-3`
on the thing names the slot. A lane takes the fill of the slot of its owner
at half strength, and the lanes take the slots from top to bottom.

## Contrast and the owner colours

The picture draws one rectangle of `--hg-paper` over its whole area, so link
strokes and labels sit on `--hg-paper` on any host page. Text in the picture
is `--hg-ink`. It sits on `--hg-paper`, on `--hg-c0` (a
group) or on one of `--hg-c1` to `--hg-c3`. In both modes the ratio is at
least 4.5 to 1. So is `--hg-accent-ink` on `--hg-accent`.

The three owner slots must stay apart for a reader with any colour vision.
Each pair of slots differs by at least 10 in CIEDE2000, in the fill or in the
stroke, under typical vision and under simulated deuteranopia, protanopia and
tritanopia. The simulation is the Machado (2009) model at full severity. A
distance of 10 is a difference a reader sees at a glance.

`horsegirl theme check <theme>` takes both measures in both modes, prints each
one that fails, and exits 1 when one does. A test in
`crates/horsegirl-core/tests/theme.rs` runs the check on every theme that
ships.
