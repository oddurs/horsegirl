//! The golden tests: each `.horse` file in `tests/golden` against the files
//! that hold what it must give.
//!
//! A case is one `.horse` file. Beside it, `<case>.tree` holds the tree that
//! the parser reads and `<case>.diagnostics.json` holds the diagnostics. A case
//! with no error also has `<case>.svg`, its picture through the flow lens. The
//! expectations are text with one fact on each line, so a change to the parser
//! or to a diagnostic shows as a line diff in review.
//!
//! To add a case or accept a change, write the `.horse` file and run:
//!
//! ```sh
//! HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test golden
//! ```
//!
//! The command writes every expectation again and removes the expectation of
//! a case that is gone. Read the diff before you commit it.

// The WebAssembly tests get no directory to read. The syntax tests hold the
// reference file on that target.
#![cfg(not(target_family = "wasm"))]

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use horsegirl_core::describe::describe;
use horsegirl_core::lens::{self, FLOW};
use horsegirl_core::model::lower;
use horsegirl_core::scene::Rect;
use horsegirl_core::svg;
use horsegirl_core::syntax::{Diagnostic, parse};
use horsegirl_core::text::Style;

const CASES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden");
const BLESS: &str = "HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test golden";

/// The extensions of the expectations, in the order that a case writes them.
const OUTPUTS: [&str; 3] = ["tree", "diagnostics.json", "svg"];

/// The size of the type in a golden picture.
const STYLE: Style = Style { size: 14.0 };

/// Each expectation of `source`, with the extension of its file. `title` names
/// the picture. A source with an error gives no picture, because the model of
/// a broken file is a guess.
fn outputs(source: &str, title: &str) -> Vec<(&'static str, String)> {
    let parse = parse(source);
    assert_eq!(parse.tree.to_string(), source, "the tree lost a byte");
    let mut found = vec![
        (OUTPUTS[0], format!("{:?}", parse.tree)),
        (OUTPUTS[1], diagnostics_json(source, &parse.diagnostics)),
    ];
    if !parse.diagnostics.iter().any(|d| d.code.starts_with('E')) {
        let scene = lens::draw(&lower(&parse.tree), &FLOW, None, STYLE);
        found.push((OUTPUTS[2], svg::draw(&scene, title)));
    }
    found
}

/// The diagnostics as JSON, one field on each line.
///
/// Each diagnostic gives its position as a line and a column as well as a byte
/// span, and quotes the text that it is about, so a reviewer reads the diff
/// without counting bytes.
fn diagnostics_json(source: &str, diagnostics: &[Diagnostic]) -> String {
    if diagnostics.is_empty() {
        return "[]\n".to_owned();
    }
    let objects: Vec<String> = diagnostics
        .iter()
        .map(|d| {
            let (line, column) = position(source, d.span.start);
            let fix = match &d.fix {
                None => "null".to_owned(),
                Some(fix) => {
                    let edits: Vec<String> = fix
                        .edits
                        .iter()
                        .map(|edit| {
                            format!(
                                "{{\n          \"span\": [{}, {}],\n          \"text\": {}\n        }}",
                                edit.span.start,
                                edit.span.end,
                                string(&edit.text),
                            )
                        })
                        .collect();
                    let edits = if edits.is_empty() {
                        "[]".to_owned()
                    } else {
                        format!("[\n        {}\n      ]", edits.join(",\n        "))
                    };
                    format!(
                        "{{\n      \"confidence\": {},\n      \"description\": {},\n      \"edits\": {edits}\n    }}",
                        string(fix.confidence.word()),
                        string(&fix.description),
                    )
                }
            };
            [
                format!("\"code\": {}", string(d.code)),
                format!("\"line\": {line}"),
                format!("\"column\": {column}"),
                format!("\"span\": [{}, {}]", d.span.start, d.span.end),
                format!("\"text\": {}", string(&source[d.span.clone()])),
                format!("\"message\": {}", string(&d.message)),
                format!("\"fix\": {fix}"),
            ]
            .join(",\n    ")
        })
        .map(|fields| format!("  {{\n    {fields}\n  }}"))
        .collect();
    format!("[\n{}\n]\n", objects.join(",\n"))
}

/// The line and the column of a byte offset, both from 1. A column counts
/// characters, not bytes.
fn position(source: &str, offset: usize) -> (usize, usize) {
    let before = &source[..offset];
    let line = before.matches('\n').count() + 1;
    let start = before.rfind('\n').map_or(0, |i| i + 1);
    (line, before[start..].chars().count() + 1)
}

/// A JSON string.
fn string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => {
                write!(out, "\\u{:04x}", u32::from(c)).expect("a String takes any write");
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The path of the expectation of `case` with `extension`.
fn expectation(case: &Path, extension: &str) -> PathBuf {
    case.with_extension(extension)
}

/// The first line where `expected` and `actual` differ, as a short report.
fn first_difference(expected: &str, actual: &str) -> String {
    let mut expected_lines = expected.lines();
    let mut actual_lines = actual.lines();
    for number in 1.. {
        match (expected_lines.next(), actual_lines.next()) {
            (Some(e), Some(a)) if e == a => {}
            (None, None) => break,
            (e, a) => {
                return format!(
                    "line {number}\n    expected: {}\n    actual:   {}",
                    e.unwrap_or("(end of file)"),
                    a.unwrap_or("(end of file)"),
                );
            }
        }
    }
    "the line endings differ".to_owned()
}

#[test]
fn every_case_gives_its_expected_tree_diagnostics_and_picture() {
    let bless = std::env::var_os("HORSEGIRL_BLESS").is_some_and(|v| v == "1");
    let mut files: Vec<PathBuf> = fs::read_dir(CASES)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort();

    let cases: Vec<&PathBuf> = files
        .iter()
        .filter(|path| path.extension().is_some_and(|e| e == "horse"))
        .collect();
    assert!(!cases.is_empty(), "no case in {CASES}");

    let mut failures = Vec::new();
    let mut expected_files = BTreeSet::new();
    for case in &cases {
        let source = fs::read_to_string(case).unwrap();
        let title = case.file_stem().unwrap().to_string_lossy();
        for (extension, actual) in outputs(&source, &title) {
            let path = expectation(case, extension);
            expected_files.insert(path.clone());
            if bless {
                fs::write(&path, &actual).unwrap();
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy();
            match fs::read_to_string(&path) {
                Ok(expected) if expected == actual => {}
                Ok(expected) => failures.push(format!(
                    "{name} changed at {}",
                    first_difference(&expected, &actual)
                )),
                Err(_) => failures.push(format!("{name} is missing")),
            }
        }
    }

    // An expectation with no case is left over from a case that was removed or
    // renamed. It would otherwise sit in the tree and mislead a reader.
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy();
        let is_expectation = OUTPUTS.iter().any(|e| name.ends_with(&format!(".{e}")));
        if is_expectation && !expected_files.contains(path) {
            if bless {
                fs::remove_file(path).unwrap();
            } else {
                failures.push(format!("{name} has no case"));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "{} golden expectation(s) differ:\n  {}\n\nIf the change is intended, run:\n  {BLESS}\nand read the diff before you commit it.",
        failures.len(),
        failures.join("\n  "),
    );
}

/// The text of each fenced `horsegirl` block of a Markdown page.
fn examples(page: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut open: Option<String> = None;
    for line in page.lines() {
        match (&mut open, line) {
            (None, "```horsegirl") => open = Some(String::new()),
            (Some(_), "```") => found.extend(open.take()),
            (Some(block), line) => {
                block.push_str(line);
                block.push('\n');
            }
            (None, _) => {}
        }
    }
    found
}

/// The source of every golden case.
fn case_sources() -> Vec<String> {
    let mut sources: Vec<String> = fs::read_dir(CASES)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "horse"))
        .map(|path| fs::read_to_string(path).unwrap())
        .collect();
    sources.sort();
    sources
}

#[test]
fn every_example_in_the_guides_is_a_golden_case() {
    let cases = case_sources();
    for page in ["quickstart.md", "reference.md"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs")
            .join(page);
        let found = examples(&fs::read_to_string(&path).unwrap());
        assert!(!found.is_empty(), "docs/{page} holds no horsegirl example");
        for example in found {
            assert!(
                cases.contains(&example),
                "docs/{page} holds an example that is no golden case. Add it to \
                 crates/horsegirl-core/tests/golden as a .horse file:\n{example}"
            );
        }
    }
}

#[test]
fn the_reference_names_every_diagnostic_code() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference.md");
    let page = fs::read_to_string(path).unwrap();
    for entry in horsegirl_core::codes::CATALOGUE {
        assert!(
            page.contains(&format!("| `{}` |", entry.code)),
            "docs/reference.md has no row for {}",
            entry.code
        );
    }
}

#[test]
fn an_example_is_the_text_of_its_fenced_block() {
    let page =
        "text\n```horsegirl\nA -> B\nshow flow\n```\n```text\nx\n```\n```horsegirl\nC\n```\n";
    assert_eq!(examples(page), ["A -> B\nshow flow\n", "C\n"]);
}

#[test]
fn a_json_string_escapes_quotes_backslashes_and_control_characters() {
    assert_eq!(
        string("a \"b\" \\ c\n\t\u{1}é"),
        r#""a \"b\" \\ c\n\t\u0001é""#
    );
}

#[test]
fn a_column_counts_characters_from_the_start_of_its_line() {
    assert_eq!(position("ab\néé x", 0), (1, 1));
    assert_eq!(position("ab\néé x", 3), (2, 1));
    assert_eq!(position("ab\néé x", 8), (2, 4));
}

#[test]
fn the_first_difference_names_the_line_and_both_texts() {
    let report = first_difference("a\nb\n", "a\nc\nd\n");
    assert_eq!(report, "line 2\n    expected: b\n    actual:   c");
    let report = first_difference("a\n", "a\nb\n");
    assert!(report.contains("(end of file)"), "{report}");
}

/// XML character data as text: the reverse of the escape of the SVG backend.
fn unescape(data: &str) -> String {
    let entities = [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&apos;", "'"),
    ];
    let mut text = data.to_owned();
    for (entity, c) in entities {
        text = text.replace(entity, c);
    }
    text.replace("&amp;", "&")
}

#[test]
fn the_desc_of_each_golden_picture_is_the_read_back_of_its_source() {
    let mut read = 0;
    for entry in fs::read_dir(CASES).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "svg") {
            continue;
        }
        let svg = fs::read_to_string(&path).unwrap();
        let start = svg.find("<desc>").expect("the picture has a desc") + 6;
        let end = svg.find("</desc>").expect("the desc ends");
        let source = fs::read_to_string(path.with_extension("horse")).unwrap();
        let scene = lens::draw(&lower(&parse(&source).tree), &FLOW, None, STYLE);
        let name = path.display();
        assert_eq!(
            unescape(&svg[start..end]),
            describe(&scene).text(),
            "{name}"
        );
        read += 1;
    }
    assert!(read > 0, "no golden picture");
}

#[test]
fn unescape_reverses_each_entity_once() {
    assert_eq!(unescape("a&lt;b&amp;lt;&quot;&apos;&gt;"), "a<b&lt;\"'>");
}

/// The view box of an SVG document as `(x, y, width, height)`.
fn view_box(svg: &str) -> [f64; 4] {
    let at = svg.find("viewBox=\"").expect("the document has a view box") + 9;
    let end = at + svg[at..].find('"').unwrap();
    let mut numbers = svg[at..end].split(' ').map(|n| n.parse::<f64>().unwrap());
    std::array::from_fn(|_| numbers.next().unwrap())
}

#[test]
fn every_golden_picture_keeps_the_margin_clear_inside_its_view_box() {
    use horsegirl_core::scene::{HEAD_LENGTH, Role};
    use horsegirl_core::theme::MARGIN;

    // The SVG writes each number with two decimals, so the view box can lose
    // half of 0.01 against the shapes.
    const ROUNDING: f64 = 0.01;
    let mut drawn = 0;
    for entry in fs::read_dir(CASES).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "horse") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        let parse = parse(&source);
        if parse.diagnostics.iter().any(|d| d.code.starts_with('E')) {
            continue;
        }
        let scene = lens::draw(&lower(&parse.tree), &FLOW, None, STYLE);
        let [x, y, w, h] = view_box(&svg::draw(&scene, "case"));
        for shape in &scene.shapes {
            // A head is as wide as it is long, so the end of a link claims
            // half a head length on each side, whatever the direction.
            let mut reach = vec![shape.rect];
            if shape.role == Role::Link {
                reach.extend(shape.points.iter().last().map(|p| Rect {
                    x: p.x - HEAD_LENGTH / 2.0,
                    y: p.y - HEAD_LENGTH / 2.0,
                    width: HEAD_LENGTH,
                    height: HEAD_LENGTH,
                }));
            }
            for r in reach {
                let name = format!("{} {:?} {:?}", path.display(), shape.role, shape.of);
                assert!(r.x - x >= MARGIN - ROUNDING, "{name}: left");
                assert!(r.y - y >= MARGIN - ROUNDING, "{name}: top");
                assert!(
                    x + w - (r.x + r.width) >= MARGIN - ROUNDING,
                    "{name}: right"
                );
                assert!(
                    y + h - (r.y + r.height) >= MARGIN - ROUNDING,
                    "{name}: bottom"
                );
            }
        }
        drawn += 1;
    }
    assert!(drawn > 0, "no golden case draws");
}
