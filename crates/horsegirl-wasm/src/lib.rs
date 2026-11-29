//! The horsegirl core as a WebAssembly module for `wasm32-unknown-unknown`.
//!
//! The interface is small and hand-written, so the package needs no binding
//! generator. The module owns two buffers. A call goes in three steps:
//!
//! 1. `input(len)` sizes the input buffer to `len` bytes and returns its
//!    address. The caller writes UTF-8 there.
//! 2. A command (`check`, `fix`, `draw`, `describe`) reads the input buffer,
//!    writes one JSON value to the output buffer and returns its length.
//! 3. `output()` returns the address of the output buffer.
//!
//! `draw` and `describe` read three strings from the input buffer, one after
//! the other: the title, the theme name and the source. Their arguments are
//! the lengths of the first two.
//!
//! The module imports nothing: no clock, no file and no host function. So the
//! same source gives the same bytes in a browser, in Node and natively.

use std::cell::RefCell;

use horsegirl_core::check::{check as check_source, fix_all};
use horsegirl_core::describe::describe as describe_scene;
use horsegirl_core::diagnostic::{Diagnostic, LineIndex, Severity, json_string};
use horsegirl_core::picture::{Picture, pictures};
use horsegirl_core::theme::{self, Theme};

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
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
        diagnostics(source, &check_source(source))
    })
}

/// Writes `{"text", "applied", "diagnostics"}`: the source with every safe fix
/// applied, the count of fixes, and the diagnostics that are left.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn fix() -> usize {
    respond(|input| {
        let fixed = fix_all(text(input));
        let left = check_source(&fixed.text);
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
    respond(|input| {
        drawn(input, title_len, theme_len, |picture| {
            format!(
                "{{\"label\":{},\"svg\":{}}}",
                json_string(&picture.label),
                json_string(&picture.svg)
            )
        })
    })
}

/// Writes `{"diagnostics", "pictures"}`, each picture
/// `{"label", "description", "text"}`: the read-back as an object and as the
/// text that `horsegirl describe` prints.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn describe(title_len: usize, theme_len: usize) -> usize {
    respond(|input| {
        drawn(input, title_len, theme_len, |picture| {
            let read = describe_scene(&picture.scene);
            format!(
                "{{\"label\":{},\"description\":{},\"text\":{}}}",
                json_string(&picture.label),
                read.to_json(),
                json_string(&read.text())
            )
        })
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
    picture: impl Fn(&Picture) -> String,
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
    let mut found = check_source(source);
    let clean = !found.iter().any(|d| d.severity() == Severity::Error);
    let drawn = if clean {
        match pictures(source, title, &theme) {
            Ok(drawn) => drawn.iter().map(&picture).collect(),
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
    fn a_lens_with_no_solver_is_a_diagnostic() {
        let answer = call(&["t", "plain", "A -> B\nshow matrix\n"], || draw(1, 5));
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
