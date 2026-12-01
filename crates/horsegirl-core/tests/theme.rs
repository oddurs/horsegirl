//! The themes: their contrast, the distance of their owner slots, and the
//! listing of the plain theme in the reference.

mod support;

use horsegirl_core::svg::{draw, draw_with};
use horsegirl_core::theme::{
    FONT, MARGIN, NAMES, SLOT_DISTANCE, TEXT_CONTRAST, TOKENS, Theme, Token, check, contrast,
};
use support::scene;

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const REFERENCE: &str = include_str!("../../../docs/theme.md");
const PRIMITIVES: &str = include_str!("../../../site/system/tokens/primitives.css");
const SEMANTIC: &str = include_str!("../../../site/system/tokens/semantic.css");

fn token(name: &str) -> Token {
    *TOKENS.iter().find(|t| t.name == name).unwrap()
}

#[test]
fn the_contrast_check_knows_black_on_white() {
    assert!((contrast("#000000", "#FFFFFF") - 21.0).abs() < 1e-9);
    assert!((contrast("#777777", "#FFFFFF") - 4.48).abs() < 0.01);
}

#[test]
fn every_shipped_theme_passes_its_own_check() {
    for name in NAMES {
        let theme = Theme::named(name).unwrap();
        for c in check(&theme) {
            assert!(c.passes(), "{name}: {} is {}. {}", c.what, c.shown, c.hint);
        }
    }
}

// Every label is held to its width in FONT by `textLength`, so a shipped
// theme in another face would draw each label squeezed or spread.
#[test]
fn every_shipped_theme_draws_in_the_face_the_core_measures() {
    for name in NAMES {
        assert_eq!(Theme::named(name).unwrap().font(), FONT, "{name}");
    }
}

#[test]
fn each_pair_of_owner_slots_stays_apart_under_each_colour_vision() {
    // The threshold this item states: CIEDE2000 10, in fill or in stroke.
    assert!((SLOT_DISTANCE - 10.0).abs() < f64::EPSILON);
    for name in NAMES {
        let checks = check(&Theme::named(name).unwrap());
        for vision in ["deuteranopia", "protanopia", "tritanopia"] {
            for mode in ["light", "dark"] {
                let slots: Vec<_> = checks
                    .iter()
                    .filter(|c| c.what.starts_with(&format!("{mode}, {vision}: owner slot")))
                    .collect();
                assert_eq!(slots.len(), 3, "{name} {mode} {vision}: three pairs");
                for c in slots {
                    assert!(
                        c.measured >= SLOT_DISTANCE,
                        "{name}: {} is {}",
                        c.what,
                        c.shown
                    );
                }
            }
        }
    }
}

#[test]
fn a_grey_ink_on_white_fails_at_4_48_to_1() {
    let mut theme = Theme::plain();
    theme.set("ink", "#777777", "#E6E8EB").unwrap();
    let failed: Vec<_> = check(&theme).into_iter().filter(|c| !c.passes()).collect();
    // Paper first; the tinted fills are darker still, so they fail too.
    assert_eq!(failed.len(), 5, "{failed:?}");
    assert_eq!(failed[0].what, "light: ink #777777 on paper #FFFFFF");
    assert_eq!(failed[0].shown, "4.48:1");
    assert!((failed[0].needed - TEXT_CONTRAST).abs() < f64::EPSILON);
}

#[test]
fn a_failing_ratio_never_reads_as_the_threshold() {
    // #607A8E on white is 4.4951:1, which two decimals would round to 4.50.
    let mut theme = Theme::plain();
    theme.set("ink", "#607A8E", "#E6E8EB").unwrap();
    let c = &check(&theme)[0];
    assert!(!c.passes());
    assert_eq!(c.shown, "4.495:1");
}

#[test]
fn a_theme_refuses_a_value_that_is_not_a_colour_or_a_token() {
    let mut theme = Theme::plain();
    assert!(theme.set("ink", "#77777", "#000000").is_err());
    assert!(theme.set("ink", "red", "#000000").is_err());
    assert!(
        theme
            .set("inc", "#777777", "#000000")
            .unwrap_err()
            .contains("ink, paper")
    );
    for bad in [
        "x}</style><script>",
        "Arial /* x",
        "Arial) ; x",
        "\"Arial",
        "",
        " ",
    ] {
        assert!(theme.set_font(bad).is_err(), "{bad}");
    }
    assert!(
        theme
            .set_font("\"Noto Sans JP\", 'Hiragino Kaku Gothic', sans-serif")
            .is_ok()
    );
    assert!(theme.set_font("Georgia, serif").is_ok());
    assert_eq!(theme.font(), "Georgia, serif");
}

#[test]
fn the_text_of_the_reference_flow_has_4_5_to_1_in_both_modes() {
    let svg = draw(&scene(CHECKOUT), "checkout");
    // Each fill that a label of the picture sits on.
    let mut fills = vec!["paper", "c0"];
    for slot in 1..=3 {
        if svg.contains(&format!("slot-{slot}")) {
            fills.push(["c1", "c2", "c3"][slot - 1]);
        }
    }
    assert_eq!(fills.len(), 5, "the flow has three owners to colour");
    for fill in fills {
        let (ink, fill) = (token("ink"), token(fill));
        assert!(
            contrast(ink.light, fill.light) >= 4.5,
            "light {}",
            fill.name
        );
        assert!(contrast(ink.dark, fill.dark) >= 4.5, "dark {}", fill.name);
    }
    let (on, accent) = (token("accent-ink"), token("accent"));
    assert!(contrast(on.light, accent.light) >= 4.5);
    assert!(contrast(on.dark, accent.dark) >= 4.5);
}

#[test]
fn the_style_paints_the_text_with_ink_and_each_owner_with_its_slot() {
    let svg = draw(&scene(CHECKOUT), "checkout");
    assert!(svg.contains(
        ".horsegirl .label{fill:var(--hg-ink,light-dark(#1F2328,#E6E8EB));white-space:pre}"
    ));
    for slot in 1..=3 {
        assert!(svg.contains(&format!(".thing.slot-{slot}{{fill:var(--hg-c{slot},")));
    }
    // Five owners wrap round three slots.
    assert!(svg.contains("class=\"thing slot-1 owner-apps\""));
    assert!(svg.contains("class=\"thing slot-3 owner-commerce\""));
    assert!(svg.contains("class=\"thing slot-1 owner-growth\""));
}

#[test]
fn twelve_tokens_are_listed_in_the_reference_with_both_values() {
    assert_eq!(TOKENS.len(), 12);
    for t in TOKENS {
        let row = format!(
            "| `--hg-{}` | `{}` | `{}` | {} |",
            t.name, t.light, t.dark, t.role
        );
        assert!(REFERENCE.contains(&row), "docs/theme.md lacks: {row}");
    }
}

#[test]
fn each_other_theme_is_listed_in_the_reference_with_both_values() {
    for t in TOKENS {
        let cell = |name: &str| {
            let theme = Theme::named(name).unwrap();
            let (light, dark) = theme.value(t.name).unwrap();
            format!("`{light}` / `{dark}`")
        };
        let row = format!(
            "| `--hg-{}` | {} | {} | {} |",
            t.name,
            cell("rosette"),
            cell("blueprint"),
            cell("ink")
        );
        assert!(REFERENCE.contains(&row), "docs/theme.md lacks: {row}");
    }
}

/// Each custom property of `css`, with the rule it stands in and whether that
/// rule is inside the dark colour scheme. The token files hold only plain
/// rules and `@media` blocks, so a count of braces is enough to read them.
fn properties(css: &str) -> Vec<(bool, String, String, String)> {
    let mut text = String::new();
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        text.push_str(&rest[..start]);
        let end = rest[start..].find("*/").expect("a comment is closed");
        rest = &rest[start + end + 2..];
    }
    text.push_str(rest);
    let mut found = Vec::new();
    let mut open: Vec<String> = Vec::new();
    let mut piece = String::new();
    for c in text.chars() {
        match c {
            '{' => open.push(std::mem::take(&mut piece).trim().to_owned()),
            '}' => {
                open.pop();
                piece.clear();
            }
            ';' => {
                let declaration = std::mem::take(&mut piece);
                if let Some((name, value)) = declaration.trim().split_once(':')
                    && let Some(name) = name.trim().strip_prefix("--")
                {
                    let dark = open
                        .iter()
                        .any(|o| o.contains("prefers-color-scheme: dark"));
                    let rule = open.last().cloned().unwrap_or_default();
                    found.push((dark, rule, name.to_owned(), value.trim().to_owned()));
                }
            }
            _ => piece.push(c),
        }
    }
    found
}

/// The colour that `--name` has on an element inside `.hg-brand`, in the
/// light or the dark scheme: the dark rules win over the light ones, and
/// `.hg-brand` wins over `:root`.
fn brand(name: &str, dark: bool) -> String {
    let all: Vec<_> = properties(PRIMITIVES)
        .into_iter()
        .chain(properties(SEMANTIC))
        .collect();
    let mut order = Vec::new();
    for rule in [".hg-brand", ":root"] {
        if dark {
            order.push((true, rule));
        }
        order.push((false, rule));
    }
    let value = order
        .iter()
        .find_map(|&(d, rule)| {
            all.iter()
                .rev()
                .find(|(pd, pr, pn, _)| *pd == d && pr == rule && pn == name)
        })
        .map_or_else(
            || panic!("the site tokens do not set --{name}"),
            |(_, _, _, v)| v.clone(),
        );
    match value
        .strip_prefix("var(--")
        .and_then(|v| v.strip_suffix(')'))
    {
        Some(inner) => brand(inner, dark),
        None => value.to_ascii_uppercase(),
    }
}

#[test]
fn rosette_has_the_colours_that_the_site_brand_gives_each_token() {
    // Each dark rule must be read, or every dark value would fall back to
    // its light one and the dark half of this test would prove nothing.
    let semantic = properties(SEMANTIC);
    for (rule, name) in [(":root", "color-accent"), (".hg-brand", "hg-c1")] {
        assert!(
            semantic
                .iter()
                .any(|(dark, r, n, _)| *dark && r == rule && n == name),
            "semantic.css has no dark --{name} in {rule}"
        );
    }
    let rosette = Theme::named("rosette").unwrap();
    for t in TOKENS {
        let (light, dark) = rosette.value(t.name).unwrap();
        let name = format!("hg-{}", t.name);
        assert_eq!(light, brand(&name, false), "light --{name}");
        assert_eq!(dark, brand(&name, true), "dark --{name}");
    }
}

/// The least contrast of a line or an edge with what lies next to it, as WCAG
/// 2.1 success criterion 1.4.11 asks of a graphical object.
const EDGE_CONTRAST: f64 = 3.0;

// A link and a box sit on the page or inside a group, so each stroke that
// draws one is held to 3:1 against both. The stroke of a group is left out:
// the group fill and its label mark the group, and its stroke is a quiet
// border, as --color-border-strong is on the site.
#[test]
fn each_link_head_and_box_edge_has_3_to_1_on_the_page_and_in_a_group() {
    let edges = ["ink", "accent", "muted", "s2", "s3"];
    for name in NAMES {
        let theme = Theme::named(name).unwrap();
        for edge in edges {
            for under in ["paper", "c0"] {
                let (el, ed) = theme.value(edge).unwrap();
                let (ul, ud) = theme.value(under).unwrap();
                for (mode, a, b) in [("light", el, ul), ("dark", ed, ud)] {
                    let measured = contrast(a, b);
                    assert!(
                        measured >= EDGE_CONTRAST,
                        "{name} {mode}: {edge} {a} on {under} {b} is {measured:.2}:1"
                    );
                }
            }
        }
    }
}

// Only the CLI test pins one rosette value, so this holds every value that a
// picture drawn with rosette carries. No shape paints accent-ink yet, so the
// style leaves it out; when one does, this test asks for it.
#[test]
fn a_picture_drawn_with_rosette_carries_each_value_it_paints() {
    let rosette = Theme::named("rosette").unwrap();
    let svg = draw_with(&scene(CHECKOUT), "checkout", &rosette, MARGIN);
    let style = &svg[svg.find("<style>").unwrap()..svg.find("</style>").unwrap()];
    for t in TOKENS {
        let (light, dark) = rosette.value(t.name).unwrap();
        let pair = format!("var(--hg-{},light-dark({light},{dark}))", t.name);
        if t.name == "accent-ink" {
            assert!(
                !style.contains("--hg-accent-ink"),
                "the style paints accent-ink"
            );
        } else {
            assert!(style.contains(&pair), "the style lacks {pair}");
        }
    }
}
