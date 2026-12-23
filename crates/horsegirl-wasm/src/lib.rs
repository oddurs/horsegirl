//! The horsegirl core as a WebAssembly module for `wasm32-unknown-unknown`.
//!
//! The interface is small and hand-written, so the package needs no binding
//! generator. The module owns two buffers. A call goes in three steps:
//!
//! 1. `input(len)` sizes the input buffer to `len` bytes and returns its
//!    address. The caller writes UTF-8 there.
//! 2. A command (`check`, `fix`, `draw`, `redraw`, `describe`) reads the input
//!    buffer, writes one JSON value to the output buffer and returns its length.
//! 3. `output()` returns the address of the output buffer.
//!
//! `text` reads three strings in the same way: the character set, the width
//! limit written as digits, and the source. Its arguments are the lengths of
//! the first two.
//!
//! `redraw` reads what `draw` reads and draws from the places of its last
//! pictures, which the module keeps until `forget`. It is the one command whose
//! answer depends on an earlier call.
//!
//! `draw`, `redraw` and `describe` read three strings from the input buffer, one after
//! the other: the title, the theme name and the source. Their arguments are
//! the lengths of the first two.
//!
//! The module imports nothing: no clock, no file and no host function. So the
//! same source gives the same bytes in a browser, in Node and natively. It
//! reads no table, so `check`, `fix`, `draw`, `describe` and `text` give `E0800`
//! for each `load` line.

use std::cell::RefCell;

use horsegirl_core::check::fix_all_with;
use horsegirl_core::data;
use horsegirl_core::describe::describe as describe_scene;
use horsegirl_core::diagnostic::{Diagnostic, LineIndex, Severity, json_string};
use horsegirl_core::lens::NamedSeed;
use horsegirl_core::picture::{Picture, Wanted, pictures_seeded, texts};
use horsegirl_core::terminal::{self, Charset};
use horsegirl_core::theme::{self, Theme};

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
    /// The places of the last picture of `redraw` with each label.
    static KEPT: RefCell<Vec<(String, NamedSeed)>> = const { RefCell::new(Vec::new()) };
}

/// Sizes the input buffer to `len` bytes and returns its address.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn input(len: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|buffer| {
        buffer.clear();
        buffer.resize(len, 0);
        buffer.as_mut_ptr()
    })
}

/// The address of the output buffer. The length is what the last command
/// returned.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn output() -> *const u8 {
    OUTPUT.with_borrow(|buffer| buffer.as_ptr())
}

/// Writes `[diagnostic, ...]` for the source in the input buffer.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn check() -> usize {
    respond(|input| {
        let source = text(input);
        diagnostics(source, &checked(source))
    })
}

/// Writes `{"text", "applied", "diagnostics"}`: the source with every safe fix
/// applied, the count of fixes, and the diagnostics that are left.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn fix() -> usize {
    respond(|input| {
        let fixed = fix_all_with(text(input), data::NONE);
        let left = checked(&fixed.text);
        format!(
            "{{\"text\":{},\"applied\":{},\"diagnostics\":{}}}",
            json_string(&fixed.text),
            fixed.applied,
            diagnostics(&fixed.text, &left)
        )
    })
}

/// Writes `{"diagnostics", "pictures"}`, each picture `{"label", "svg"}`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn draw(title_len: usize, theme_len: usize) -> usize {
    respond(|input| drawn(input, title_len, theme_len, |_| None, svg_json))
}

/// [`draw`], with each picture laid out from the places of the last picture of
/// `redraw` with its label: a thing moves only where a change needs the room.
/// The first call, and the first after [`forget`], gives the bytes of `draw`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn redraw(title_len: usize, theme_len: usize) -> usize {
    respond(|input| {
        KEPT.with_borrow_mut(|kept| {
            let mut next = Vec::new();
            let earlier = |wanted: &Wanted| {
                let found = kept.iter().find(|(label, _)| label == wanted.label);
                // `keep` takes the kept places as they are. The choice between
                // them and a fresh layout costs three solves, which a key
                // press cannot pay (item 0252).
                found.map(|(_, seed)| NamedSeed {
                    keep: true,
                    ..seed.clone()
                })
            };
            let answer = drawn(input, title_len, theme_len, earlier, |picture| {
                if let Some(seed) = &picture.seed {
                    next.push((picture.label.clone(), seed.clone()));
                }
                svg_json(picture)
            });
            // A source with an error draws nothing, and the places stay.
            for (label, seed) in next {
                match kept.iter_mut().find(|(known, _)| *known == label) {
                    Some(entry) => entry.1 = seed,
                    None => kept.push((label, seed)),
                }
            }
            answer
        })
    })
}

/// Drops the places that `redraw` keeps.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn forget() {
    KEPT.with_borrow_mut(Vec::clear);
}

fn svg_json(picture: &Picture) -> String {
    format!(
        "{{\"label\":{},\"svg\":{}}}",
        json_string(&picture.label),
        json_string(&picture.svg)
    )
}

/// Writes `{"diagnostics", "pictures"}`, each picture `{"label", "text"}`: the
/// flow drawn on character cells, the same bytes as `horsegirl draw --to text`.
/// A picture wider than the limit gives E0306 and no picture. A character set
/// or a width that is not valid gives `{"error"}` and nothing else.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn text_picture(chars_len: usize, width_len: usize) -> usize {
    respond(|input| {
        let (chars, rest) = input.split_at(chars_len);
        let (width, source) = rest.split_at(width_len);
        let (chars, width, source) = (text(chars), text(width), text(source));
        let charset = match chars {
            "ascii" => Charset::Ascii,
            "boxes" => Charset::Boxes,
            _ => {
                let message =
                    format!("`{chars}` is not a set of characters. The sets are: ascii, boxes.");
                return format!("{{\"error\":{}}}", json_string(&message));
            }
        };
        let Some(width) = width.parse::<usize>().ok().filter(|n| *n > 0) else {
            let message = format!(
                "`{width}` is not a number of columns. Write a whole number above 0, such as 100."
            );
            return format!("{{\"error\":{}}}", json_string(&message));
        };
        let mut found = checked(source);
        let clean = !found.iter().any(|d| d.severity() == Severity::Error);
        let mut drawn = Vec::new();
        if clean {
            match texts(source, terminal::Options { charset, width }) {
                Ok(texts) => {
                    drawn = texts
                        .iter()
                        .map(|(label, picture)| {
                            format!(
                                "{{\"label\":{},\"text\":{}}}",
                                json_string(label),
                                json_string(picture)
                            )
                        })
                        .collect();
                }
                Err(diagnostic) => found.push(diagnostic),
            }
        }
        format!(
            "{{\"diagnostics\":{},\"pictures\":[{}]}}",
            diagnostics(source, &found),
            drawn.join(",")
        )
    })
}

/// Writes `{"diagnostics", "pictures"}`, each picture
/// `{"label", "description", "text"}`: the read-back as an object and as the
/// text that `horsegirl describe` prints.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn describe(title_len: usize, theme_len: usize) -> usize {
    respond(|input| {
        drawn(
            input,
            title_len,
            theme_len,
            |_| None,
            |picture| {
                let read = describe_scene(&picture.scene);
                format!(
                    "{{\"label\":{},\"description\":{},\"text\":{}}}",
                    json_string(&picture.label),
                    read.to_json(),
                    json_string(&read.text())
                )
            },
        )
    })
}

/// Runs `command` on the input buffer and keeps its answer in the output
/// buffer. Returns the length of the answer.
fn respond(command: impl FnOnce(&[u8]) -> String) -> usize {
    let answer = INPUT.with_borrow(|input| command(input));
    OUTPUT.with_borrow_mut(|buffer| {
        *buffer = answer;
        buffer.len()
    })
}

/// The input as text. The package writes it with `TextEncoder`, which writes
/// only UTF-8, so other bytes mean the caller broke the interface.
fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("the input buffer holds UTF-8")
}

/// The diagnostics of `source` with no table read, so each `load` line is
/// `E0800`, as the MCP server gives it.
fn checked(source: &str) -> Vec<Diagnostic> {
    data::check(source, data::NONE)
}

/// The diagnostics as a JSON array, in the shape of `horsegirl check --json`.
fn diagnostics(source: &str, diagnostics: &[Diagnostic]) -> String {
    let lines = LineIndex::new(source);
    let objects: Vec<String> = diagnostics.iter().map(|d| d.to_json(&lines)).collect();
    format!("[{}]", objects.join(","))
}

/// The pictures of the source after the title and the theme name, each
/// written by `picture`, with the diagnostics of the source. A source with an
/// error has no picture. An unknown theme gives `{"error"}` and nothing else.
fn drawn(
    input: &[u8],
    title_len: usize,
    theme_len: usize,
    earlier: impl FnMut(&Wanted) -> Option<NamedSeed>,
    picture: impl FnMut(&Picture) -> String,
) -> String {
    let (title, rest) = input.split_at(title_len);
    let (name, source) = rest.split_at(theme_len);
    let (title, name, source) = (text(title), text(name), text(source));
    let Some(theme) = Theme::named(name) else {
        let message = format!(
            "`{name}` is not a theme. The themes are: {}.",
            theme::NAMES.join(", ")
        );
        return format!("{{\"error\":{}}}", json_string(&message));
    };
    let mut found = checked(source);
    let clean = !found.iter().any(|d| d.severity() == Severity::Error);
    let drawn = if clean {
        match pictures_seeded(source, title, &theme, data::NONE, earlier) {
            Ok(drawn) => drawn.iter().map(picture).collect(),
            Err(diagnostic) => {
                found.push(diagnostic);
                Vec::new()
            }
        }
    } else {
        Vec::new()
    };
    format!(
        "{{\"diagnostics\":{},\"pictures\":[{}]}}",
        diagnostics(source, &found),
        drawn.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use horsegirl_core::lens::SeedUnit;
    use horsegirl_core::picture::pictures;

    const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");

    /// The answer of `redraw` for `source`.
    fn kept(source: &str) -> String {
        call(&["t", "plain", source], || redraw(1, 5))
    }

    /// The things of each rank in the order of the flow picture that `answer`
    /// holds.
    fn ranks(answer: &str) -> Vec<(usize, f64, String)> {
        // The answer is JSON, so the line feeds of the SVG are `\n`.
        let svg = answer.replace("\\n", "\n").replace("\\\"", "\"");
        let (seed, note) = NamedSeed::read(&svg, "flow", SeedUnit::Px, 1000);
        assert_eq!(note, None);
        let nodes = seed.expect("a seed").nodes.into_iter();
        let mut found: Vec<_> = nodes.map(|(name, (rank, at))| (rank, at, name)).collect();
        found.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        found
    }

    /// The names of each rank of `picture`, only those in `of`.
    fn order(
        picture: &[(usize, f64, String)],
        of: &[(usize, f64, String)],
    ) -> Vec<(usize, String)> {
        let old = picture
            .iter()
            .filter(|(_, _, n)| of.iter().any(|o| &o.2 == n));
        old.map(|(rank, _, name)| (*rank, name.clone())).collect()
    }

    #[test]
    fn redraw_keeps_every_rank_and_order_while_a_line_is_typed() {
        forget();
        let first = ranks(&kept(CHECKOUT));
        let mut source = format!("{CHECKOUT}\n");
        let mut last = String::new();
        for key in "New thing -> Payments".chars() {
            source.push(key);
            let answer = kept(&source);
            // A half-typed line can be an error, which draws no picture.
            if !answer.ends_with("\"pictures\":[]}") {
                last = answer;
            }
        }
        let now = ranks(&last);
        assert!(now.iter().any(|(_, _, name)| name == "New thing"));
        assert_eq!(order(&now, &first), order(&first, &first));
    }

    #[test]
    fn redraw_after_forget_gives_the_bytes_of_draw() {
        forget();
        let moved = format!("{CHECKOUT}Events -> Web app\nPayments -> Mobile app\n");
        let fresh = call(&["t", "plain", &moved], || draw(1, 5));
        kept(CHECKOUT);
        assert_ne!(kept(&moved), fresh);
        forget();
        assert_eq!(kept(&moved), fresh);
    }

    /// Runs one command on `parts`, written one after the other, as the
    /// package does, and returns the answer.
    fn call(parts: &[&str], command: impl FnOnce() -> usize) -> String {
        let bytes = parts.concat();
        let address = input(bytes.len());
        INPUT.with_borrow_mut(|buffer| {
            assert_eq!(buffer.as_mut_ptr(), address);
            buffer.copy_from_slice(bytes.as_bytes());
        });
        let len = command();
        OUTPUT.with_borrow(|buffer| {
            assert_eq!(buffer.as_ptr(), output());
            assert_eq!(buffer.len(), len);
            buffer.clone()
        })
    }

    #[test]
    fn check_writes_the_json_lines_of_the_command_line_as_an_array() {
        let answer = call(&["A\nB -> C\n"], || check());
        assert!(answer.starts_with("[{\"code\":\"W0107\""), "{answer}");
        assert!(answer.ends_with("}]"), "{answer}");
        assert_eq!(call(&["A -> B\n"], || check()), "[]");
    }

    #[test]
    fn a_load_line_is_e0800_and_no_picture() {
        let source = "load data/calls.csv\nA -> B\n";
        let answer = call(&[source], || check());
        assert!(answer.starts_with("[{\"code\":\"E0800\""), "{answer}");
        let drawn = call(&["t", "plain", source], || draw(1, 5));
        assert!(drawn.ends_with("\"pictures\":[]}"), "{drawn}");
    }

    #[test]
    fn fix_applies_the_safe_fixes() {
        let answer = call(&["A -> API@v2\n"], || fix());
        assert!(
            answer.starts_with("{\"text\":\"A -> \\\"API@v2\\\"\\n\",\"applied\":1,"),
            "{answer}"
        );
    }

    #[test]
    fn draw_gives_the_svg_of_the_picture_module() {
        let source = "A -> B\n";
        let answer = call(&["t", "plain", source], || draw(1, 5));
        let svg = &pictures(source, "t", &Theme::plain()).unwrap()[0].svg;
        let expected = format!(
            "{{\"diagnostics\":[],\"pictures\":[{{\"label\":\"flow\",\"svg\":{}}}]}}",
            json_string(svg)
        );
        assert_eq!(answer, expected);
    }

    #[test]
    fn a_source_with_an_error_has_no_picture() {
        let answer = call(&["t", "plain", "A -> \n"], || draw(1, 5));
        assert!(answer.ends_with(",\"pictures\":[]}"), "{answer}");
        assert!(answer.contains("\"severity\":\"error\""), "{answer}");
    }

    #[test]
    fn a_lens_not_drawn_as_text_is_a_diagnostic() {
        let answer = call(&["ascii", "100", "A -> B\nshow matrix\n"], || {
            text_picture(5, 3)
        });
        assert!(answer.contains("\"code\":\"E0302\""), "{answer}");
        assert!(answer.ends_with(",\"pictures\":[]}"), "{answer}");
    }

    #[test]
    fn an_unknown_theme_is_an_error_that_names_the_themes() {
        let answer = call(&["t", "neon", "A -> B\n"], || draw(1, 4));
        assert_eq!(
            answer,
            "{\"error\":\"`neon` is not a theme. The themes are: plain, rosette, blueprint, ink.\"}"
        );
    }

    #[test]
    fn text_gives_the_text_of_the_picture_module() {
        let source = "A -> B\n";
        let answer = call(&["boxes", "100", source], || text_picture(5, 3));
        let options = terminal::Options {
            charset: Charset::Boxes,
            width: 100,
        };
        let (_, expected) = &texts(source, options).unwrap()[0];
        assert_eq!(
            answer,
            format!(
                "{{\"diagnostics\":[],\"pictures\":[{{\"label\":\"flow\",\"text\":{}}}]}}",
                json_string(expected)
            )
        );
    }

    #[test]
    fn a_text_picture_wider_than_its_limit_is_e0306_and_no_picture() {
        let answer = call(&["ascii", "3", "A -> B\n"], || text_picture(5, 1));
        assert!(answer.contains("\"code\":\"E0306\""), "{answer}");
        assert!(answer.ends_with(",\"pictures\":[]}"), "{answer}");
    }

    #[test]
    fn a_bad_charset_or_width_is_an_error() {
        let chars = call(&["dots", "100", "A -> B\n"], || text_picture(4, 3));
        assert!(chars.starts_with("{\"error\":\"`dots`"), "{chars}");
        let width = call(&["ascii", "0", "A -> B\n"], || text_picture(5, 1));
        assert!(width.starts_with("{\"error\":\"`0`"), "{width}");
    }

    #[test]
    fn describe_gives_the_object_and_the_text() {
        let answer = call(&["t", "ink", "A -> B\n"], || describe(1, 3));
        assert!(
            answer.starts_with(
                "{\"diagnostics\":[],\"pictures\":[{\"label\":\"flow\",\"description\":{\"things\":2,"
            ),
            "{answer}"
        );
        assert!(answer.contains(",\"text\":\""), "{answer}");
    }
}
