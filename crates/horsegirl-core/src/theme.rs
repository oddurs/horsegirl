//! The themes: twelve colour tokens, each with a light and a dark value, and
//! a font.
//!
//! The values are the `--d-*` variables of each theme in
//! `docs/concept/index.html`, but for rosette, which has the colours of the
//! site's design system. The SVG backend writes each token as the CSS
//! variable `--hg-<name>` with the light and dark value as its fallback, and
//! `docs/theme.md` lists them. Tests hold the values, the SVG style and the
//! reference in step, and hold rosette to the tokens of the site in
//! `site/system/tokens`.
//!
//! A theme changes colours and the font only. The core measures every label
//! in [`FONT`], so a theme moves no shape.

/// A colour token of the plain theme.
#[derive(Clone, Copy, Debug)]
pub struct Token {
    /// The name without the `--hg-` prefix.
    pub name: &'static str,
    /// The value in light mode, as a hex colour.
    pub light: &'static str,
    /// The value in dark mode, as a hex colour.
    pub dark: &'static str,
    /// What the token paints.
    pub role: &'static str,
}

/// The font stack of every label. The core measures text in this face, so a
/// theme that names another face keeps every position.
pub const FONT: &str = "Arial,\"Liberation Sans\",Helvetica,sans-serif";

/// The room, in pixels, between the edge of the picture and the nearest box,
/// line, arrow head or label. A host that draws with `svg::draw_with` sets
/// another value.
pub const MARGIN: f64 = 16.0;

/// The twelve tokens, in the order the documentation lists them.
pub const TOKENS: [Token; 12] = [
    Token {
        name: "ink",
        light: "#1F2328",
        dark: "#E6E8EB",
        role: "Text and arrow strokes",
    },
    Token {
        name: "paper",
        light: "#FFFFFF",
        dark: "#15171B",
        role: "The fill of a thing",
    },
    Token {
        name: "line",
        light: "#D8DCE2",
        dark: "#343941",
        role: "The stroke of a group",
    },
    Token {
        name: "muted",
        light: "#667080",
        dark: "#9AA4B2",
        role: "The stroke of a thing",
    },
    Token {
        name: "accent",
        light: "#2F5FD0",
        dark: "#7AA2FF",
        role: "Arrow heads and the first owner stroke",
    },
    Token {
        name: "accent-ink",
        light: "#FFFFFF",
        dark: "#0B1020",
        role: "Text on an accent fill",
    },
    Token {
        name: "c0",
        light: "#F3F4F6",
        dark: "#23272E",
        role: "The fill of a group",
    },
    Token {
        name: "c1",
        light: "#E1EAFB",
        dark: "#1D2B47",
        role: "The fill of the first owner",
    },
    Token {
        name: "c2",
        light: "#E0F2E8",
        dark: "#17322A",
        role: "The fill of the second owner",
    },
    Token {
        name: "c3",
        light: "#FAEFD6",
        dark: "#3A2F17",
        role: "The fill of the third owner",
    },
    Token {
        name: "s2",
        light: "#1F7A55",
        dark: "#5FCB9B",
        role: "The stroke of the second owner",
    },
    Token {
        name: "s3",
        light: "#A8621B",
        dark: "#E3A75C",
        role: "The stroke of the third owner",
    },
];

/// The names of the themes that ship, in the order the documentation lists
/// them. The first is the default.
pub const NAMES: [&str; 4] = ["plain", "rosette", "blueprint", "ink"];

/// The light and dark value of each token, in the order of [`TOKENS`].
type Values = [(&'static str, &'static str); 12];

/// Rosette takes the colours of the website: each value is the one that
/// `.hg-brand` in `site/system/tokens/semantic.css` resolves to, and a test
/// holds the two together. The second stroke is blue, not green: a green
/// second stroke beside the pink accent fails [`SLOT_DISTANCE`] under
/// deuteranopia.
const ROSETTE: Values = [
    ("#17181C", "#F5F5F7"),
    ("#FFFFFF", "#17181C"),
    ("#CBCCD3", "#43454E"),
    ("#767985", "#767985"),
    ("#C92C6D", "#EA6FA3"),
    ("#FFFFFF", "#2E0A1A"),
    ("#F5F5F7", "#212228"),
    ("#FDF2F7", "#2E0A1A"),
    ("#E7EEFB", "#131D36"),
    ("#F9EFDC", "#2C2010"),
    ("#2553C0", "#7FA8FF"),
    ("#8A5300", "#E8AC5F"),
];

/// Blueprint is the concept page's, but for the light accent: white text on
/// its `#D9480F` is 4.30 to 1, so the accent is the darker `#C2410C`.
const BLUEPRINT: Values = [
    ("#173B6C", "#CFE1FF"),
    ("#F3F7FC", "#0D1F38"),
    ("#C5D5EA", "#27426B"),
    ("#5C7AA3", "#8FB0DD"),
    ("#C2410C", "#FFA94D"),
    ("#FFFFFF", "#2B1400"),
    ("#FFFFFF", "#132A4A"),
    ("#DCE9FA", "#1B3A66"),
    ("#E4F3F1", "#143A44"),
    ("#FFF1E0", "#3B2A14"),
    ("#0F766E", "#5EEAD4"),
    ("#D9480F", "#FFA94D"),
];

/// Ink is black and white. Every owner keeps the paper fill, and the owners
/// differ by the grey of their stroke.
const INK: Values = [
    ("#000000", "#FFFFFF"),
    ("#FFFFFF", "#000000"),
    ("#BDBDBD", "#555555"),
    ("#555555", "#AAAAAA"),
    ("#000000", "#FFFFFF"),
    ("#FFFFFF", "#000000"),
    ("#FFFFFF", "#000000"),
    ("#FFFFFF", "#000000"),
    ("#FFFFFF", "#000000"),
    ("#FFFFFF", "#000000"),
    ("#555555", "#AAAAAA"),
    ("#888888", "#777777"),
];

/// A theme: a font stack and a light and a dark value for each token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    font: String,
    values: Vec<(String, String)>,
}

impl Theme {
    /// The plain theme, the default look of every picture.
    #[must_use]
    pub fn plain() -> Theme {
        let values = TOKENS.map(|t| (t.light, t.dark));
        Theme::from_values(FONT, &values)
    }

    /// The theme that ships with `name`, one of [`NAMES`].
    ///
    /// Every shipped theme draws in [`FONT`]. Each label is held to its
    /// measured width in that face, so another face would be drawn squeezed
    /// or spread.
    #[must_use]
    pub fn named(name: &str) -> Option<Theme> {
        match name {
            "plain" => Some(Theme::plain()),
            "rosette" => Some(Theme::from_values(FONT, &ROSETTE)),
            "blueprint" => Some(Theme::from_values(FONT, &BLUEPRINT)),
            "ink" => Some(Theme::from_values(FONT, &INK)),
            _ => None,
        }
    }

    fn from_values(font: &str, values: &Values) -> Theme {
        Theme {
            font: font.to_owned(),
            values: values
                .iter()
                .map(|(l, d)| ((*l).to_owned(), (*d).to_owned()))
                .collect(),
        }
    }

    /// The font stack of the labels, as CSS.
    #[must_use]
    pub fn font(&self) -> &str {
        &self.font
    }

    /// The light and the dark value of token `name`, or `None` when no token
    /// has that name.
    #[must_use]
    pub fn value(&self, name: &str) -> Option<(&str, &str)> {
        let at = TOKENS.iter().position(|t| t.name == name)?;
        let (light, dark) = &self.values[at];
        Some((light, dark))
    }

    /// Sets token `name` to `light` and `dark`, each a colour `#RRGGBB`.
    ///
    /// # Errors
    ///
    /// Returns what to write instead when `name` is not a token or a value is
    /// not `#RRGGBB`.
    pub fn set(&mut self, name: &str, light: &str, dark: &str) -> Result<(), String> {
        let Some(at) = TOKENS.iter().position(|t| t.name == name) else {
            let names: Vec<&str> = TOKENS.iter().map(|t| t.name).collect();
            return Err(format!(
                "`{name}` is not a token. The tokens are: {}.",
                names.join(", ")
            ));
        };
        for value in [light, dark] {
            if rgb(value).is_none() {
                return Err(format!(
                    "`{value}` is not a colour. Write a colour as `#RRGGBB`, such as `#1F2328`."
                ));
            }
        }
        self.values[at] = (light.to_ascii_uppercase(), dark.to_ascii_uppercase());
        Ok(())
    }

    /// Sets the font stack of the labels.
    ///
    /// # Errors
    ///
    /// Returns what to write instead when `font` is empty, leaves a quote
    /// open, or holds a character other than a letter, a digit, a space, a
    /// quote, `,`, `-`, `_` or `.`.
    pub fn set_font(&mut self, font: &str) -> Result<(), String> {
        // A list of what may stand in a face name, not of what may not: a
        // `/*`, a `)`, a `<` or an unclosed quote would each reach past the
        // rule.
        let fits = |c: char| c.is_alphanumeric() || " ,\"'-_.".contains(c);
        let closed = |quote: char| font.matches(quote).count().is_multiple_of(2);
        if font.trim().is_empty() || !font.chars().all(fits) || !closed('"') || !closed('\'') {
            return Err(format!(
                "`{font}` is not a font stack. Name faces separated by commas, such as `Georgia, serif`, with letters, digits, spaces, closed quotes, `-`, `_` and `.` only."
            ));
        }
        font.clone_into(&mut self.font);
        Ok(())
    }

    /// The value of token `name` as CSS: the page's own `--hg-<name>`, or the
    /// light and dark value of this theme when the page sets none.
    ///
    /// # Panics
    ///
    /// Panics when `name` is not a token. The callers in this crate pass literals.
    #[must_use]
    pub fn var(&self, name: &str) -> String {
        let (light, dark) = self
            .value(name)
            .unwrap_or_else(|| panic!("{name} is not a token"));
        format!("var(--hg-{name},light-dark({light},{dark}))")
    }
}

/// The least contrast of text and the fill under it, as WCAG 2 level AA asks
/// of body text.
pub const TEXT_CONTRAST: f64 = 4.5;

/// The least CIEDE2000 distance between two owner slots, under each kind of
/// colour vision. Two slots are apart when their fills or their strokes are.
///
/// A distance of 10 is a difference a reader sees at a glance, not only side
/// by side; near 2 it is the least that a trained eye sees.
pub const SLOT_DISTANCE: f64 = 10.0;

/// One measure that [`check`] takes of a theme.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    /// What was measured, and in which mode.
    pub what: String,
    /// The measure: a contrast ratio or a CIEDE2000 distance.
    pub measured: f64,
    /// The least measure that passes.
    pub needed: f64,
    /// The measure as a person reads it, such as `4.48:1`.
    pub shown: String,
    /// What to change when the measure fails.
    pub hint: String,
}

impl Check {
    /// Whether the measure is at least what is needed.
    #[must_use]
    pub fn passes(&self) -> bool {
        self.measured >= self.needed
    }
}

/// The kinds of colour vision the slots must stay apart under, with the
/// Machado (2009) matrix at severity 1, which acts on linear RGB.
const VISIONS: [(&str, [[f64; 3]; 3]); 4] = [
    (
        "typical vision",
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    ),
    (
        "deuteranopia",
        [
            [0.367_322, 0.860_646, -0.227_968],
            [0.280_085, 0.672_501, 0.047_413],
            [-0.011_820, 0.042_940, 0.968_881],
        ],
    ),
    (
        "protanopia",
        [
            [0.152_286, 1.052_583, -0.204_868],
            [0.114_503, 0.786_281, 0.099_216],
            [-0.003_882, -0.048_116, 1.051_998],
        ],
    ),
    (
        "tritanopia",
        [
            [1.255_528, -0.076_749, -0.178_779],
            [-0.078_411, 0.930_809, 0.147_602],
            [0.004_733, 0.691_367, 0.303_900],
        ],
    ),
];

/// The fill and the stroke of each owner slot, as `svg` paints them.
const SLOTS: [(&str, &str); 3] = [("c1", "accent"), ("c2", "s2"), ("c3", "s3")];

/// Every measure of `theme`, in both modes: the contrast of each text colour
/// with each fill it sits on, and the distance of each pair of owner slots
/// under each kind of colour vision.
///
/// # Panics
///
/// Never: each token it reads is one of [`TOKENS`], and [`Theme::set`] lets
/// in only colours `#RRGGBB`.
#[must_use]
pub fn check(theme: &Theme) -> Vec<Check> {
    let mut checks = Vec::new();
    for mode in ["light", "dark"] {
        let get = |name: &str| {
            let (light, dark) = theme.value(name).expect("the names are tokens");
            if mode == "light" { light } else { dark }
        };
        let pairs = [
            ("ink", "paper"),
            ("ink", "c0"),
            ("ink", "c1"),
            ("ink", "c2"),
            ("ink", "c3"),
            ("accent-ink", "accent"),
        ];
        for (text, fill) in pairs {
            let (a, b) = (get(text), get(fill));
            let measured = contrast(a, b);
            checks.push(Check {
                what: format!("{mode}: {text} {a} on {fill} {b}"),
                measured,
                needed: TEXT_CONTRAST,
                shown: format!("{}:1", shown(measured, TEXT_CONTRAST)),
                hint: format!(
                    "Text needs {TEXT_CONTRAST}:1. Make {text} and {fill} further apart in lightness."
                ),
            });
        }
        for (vision, matrix) in &VISIONS {
            for (first, &(f1, s1)) in SLOTS.iter().enumerate() {
                for (second, &(f2, s2)) in SLOTS.iter().enumerate().skip(first + 1) {
                    let apart = |x: &str, y: &str| {
                        ciede2000(lab(see(get(x), matrix)), lab(see(get(y), matrix)))
                    };
                    let measured = apart(f1, f2).max(apart(s1, s2));
                    checks.push(Check {
                        what: format!(
                            "{mode}, {vision}: owner slot {} ({f1}, {s1}) and slot {} ({f2}, {s2})",
                            first + 1,
                            second + 1
                        ),
                        measured,
                        needed: SLOT_DISTANCE,
                        shown: format!("ΔE {}", shown(measured, SLOT_DISTANCE)),
                        hint: format!(
                            "Two owners need a fill or a stroke {SLOT_DISTANCE} apart in CIEDE2000. Change the fill or the stroke of one slot."
                        ),
                    });
                }
            }
        }
    }
    checks
}

/// `value` with two decimals, or three when two would round a failing
/// measure up to `needed`.
fn shown(value: f64, needed: f64) -> String {
    let two = format!("{value:.2}");
    if value < needed && two.parse::<f64>().is_ok_and(|v| v >= needed) {
        format!("{value:.3}")
    } else {
        two
    }
}

/// The red, green and blue of `#RRGGBB`.
fn rgb(hex: &str) -> Option<[u8; 3]> {
    let digits = hex.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

/// The linear RGB of a colour `#RRGGBB`, each channel from 0 to 1.
fn linear(hex: &str) -> [f64; 3] {
    let [r, g, b] = rgb(hex).expect("a theme holds only `#RRGGBB` colours");
    [r, g, b].map(|c| {
        let v = f64::from(c) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// The contrast ratio of two colours `#RRGGBB`, as WCAG 2 defines it: from 1
/// for the same colour to 21 for black on white.
///
/// # Panics
///
/// Panics when `a` or `b` is not a colour `#RRGGBB`.
#[must_use]
pub fn contrast(a: &str, b: &str) -> f64 {
    let luminance = |hex: &str| {
        let [r, g, b] = linear(hex);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The linear RGB of `hex` as a reader with the vision of `matrix` sees it.
fn see(hex: &str, matrix: &[[f64; 3]; 3]) -> [f64; 3] {
    let c = linear(hex);
    matrix.map(|row| (row[0] * c[0] + row[1] * c[1] + row[2] * c[2]).clamp(0.0, 1.0))
}

/// CIE L*a*b* of a linear sRGB colour, under the D65 white.
fn lab([red, green, blue]: [f64; 3]) -> [f64; 3] {
    let x = (0.412_456_4 * red + 0.357_576_1 * green + 0.180_437_5 * blue) / 0.950_47;
    let y = 0.212_672_9 * red + 0.715_152_2 * green + 0.072_175_0 * blue;
    let z = (0.019_333_9 * red + 0.119_192_0 * green + 0.950_304_1 * blue) / 1.088_83;
    let curve = |ratio: f64| {
        if ratio > 216.0 / 24389.0 {
            ratio.cbrt()
        } else {
            (24389.0 / 27.0 * ratio + 16.0) / 116.0
        }
    };
    let (fx, fy, fz) = (curve(x), curve(y), curve(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// The CIEDE2000 colour difference of two L*a*b* colours, as Sharma, Wu and
/// Dalal (2005) state it.
#[allow(clippy::many_single_char_names, clippy::similar_names)]
fn ciede2000([l1, a1, b1]: [f64; 3], [l2, a2, b2]: [f64; 3]) -> f64 {
    let pow7 = |c: f64| c.powi(7);
    let c_bar = f64::midpoint(a1.hypot(b1), a2.hypot(b2));
    let g = 0.5 * (1.0 - (pow7(c_bar) / (pow7(c_bar) + pow7(25.0))).sqrt());
    let (a1, a2) = ((1.0 + g) * a1, (1.0 + g) * a2);
    let (c1, c2) = (a1.hypot(b1), a2.hypot(b2));
    let hue = |b: f64, a: f64| {
        if a == 0.0 && b == 0.0 {
            0.0
        } else {
            b.atan2(a).to_degrees().rem_euclid(360.0)
        }
    };
    let (h1, h2) = (hue(b1, a1), hue(b2, a2));
    let both = c1 * c2 != 0.0;
    let dh = if !both {
        0.0
    } else if h2 - h1 > 180.0 {
        h2 - h1 - 360.0
    } else if h2 - h1 < -180.0 {
        h2 - h1 + 360.0
    } else {
        h2 - h1
    };
    let dl = l2 - l1;
    let dc = c2 - c1;
    let dh = 2.0 * (c1 * c2).sqrt() * (dh / 2.0).to_radians().sin();
    let l_bar = f64::midpoint(l1, l2);
    let c_bar = f64::midpoint(c1, c2);
    let h_bar = if !both {
        h1 + h2
    } else if (h1 - h2).abs() <= 180.0 {
        f64::midpoint(h1, h2)
    } else if h1 + h2 < 360.0 {
        (h1 + h2 + 360.0) / 2.0
    } else {
        (h1 + h2 - 360.0) / 2.0
    };
    let cos = |deg: f64| deg.to_radians().cos();
    let t =
        1.0 - 0.17 * cos(h_bar - 30.0) + 0.24 * cos(2.0 * h_bar) + 0.32 * cos(3.0 * h_bar + 6.0)
            - 0.20 * cos(4.0 * h_bar - 63.0);
    let theta = 30.0 * (-((h_bar - 275.0) / 25.0).powi(2)).exp();
    let rc = 2.0 * (pow7(c_bar) / (pow7(c_bar) + pow7(25.0))).sqrt();
    let sl = 1.0 + 0.015 * (l_bar - 50.0).powi(2) / (20.0 + (l_bar - 50.0).powi(2)).sqrt();
    let sc = 1.0 + 0.045 * c_bar;
    let sh = 1.0 + 0.015 * c_bar * t;
    let rt = -(2.0 * theta).to_radians().sin() * rc;
    let (dl, dc, dh) = (dl / sl, dc / sc, dh / sh);
    (dl * dl + dc * dc + dh * dh + rt * dc * dh).sqrt()
}

#[cfg(test)]
mod tests {
    use super::{ciede2000, lab, linear};

    #[test]
    fn ciede2000_gives_the_published_differences() {
        // Pairs 1, 7, 13, 17 and 25 of the test data of Sharma, Wu and Dalal.
        let pairs = [
            ([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485], 2.0425),
            ([50.0, 0.0, 0.0], [50.0, -1.0, 2.0], 2.3669),
            ([50.0, 2.49, -0.001], [50.0, -2.49, 0.0011], 7.2195),
            ([50.0, 2.5, 0.0], [73.0, 25.0, -18.0], 27.1492),
            (
                [60.2574, -34.0099, 36.2677],
                [60.4626, -34.1751, 39.4387],
                1.2644,
            ),
        ];
        for (a, b, expected) in pairs {
            let found = ciede2000(a, b);
            assert!((found - expected).abs() < 1e-4, "{a:?} {b:?}: {found}");
        }
    }

    #[test]
    fn white_is_lab_100_and_black_is_lab_0() {
        let white = lab(linear("#FFFFFF"));
        assert!((white[0] - 100.0).abs() < 1e-3 && white[1].abs() < 1e-2);
        assert!(lab(linear("#000000"))[0].abs() < 1e-9);
    }
}
