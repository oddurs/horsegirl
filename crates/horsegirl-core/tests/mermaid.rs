//! A horsegirl file written as Mermaid and read back is the same file.

// The test reads files, and the WebAssembly runner gives a test no directory.
#![cfg(not(target_family = "wasm"))]

use std::path::Path;

use horsegirl_core::format::format;
use horsegirl_core::mermaid::{blocks, convert};

/// For each flowchart F of the corpus: `fmt(convert(draw --to mermaid H))`
/// equals `fmt(H)`, where H is F in horsegirl. The corpus has no rule and no
/// fact, so no construct is left out, and a warning fails the test.
#[test]
fn every_corpus_flowchart_comes_back_through_mermaid() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/flowcharts");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "mmd"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 239);
    let mut differ = Vec::new();
    for file in &files {
        let mermaid = std::fs::read_to_string(file).unwrap();
        let horse = convert(&mermaid, "S").unwrap().text;
        let written = blocks(&horse).unwrap();
        assert!(
            written.diagnostics.is_empty(),
            "{file:?}: {:?}",
            written.diagnostics
        );
        let [block] = written.blocks.as_slice() else {
            panic!("{file:?}: {} blocks", written.blocks.len());
        };
        let back = convert(&block.text, "S").unwrap();
        assert!(
            back.diagnostics.is_empty(),
            "{file:?}: {:?}",
            back.diagnostics
        );
        if format(&back.text) != format(&horse) {
            differ.push(file.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    assert!(differ.is_empty(), "{} differ: {differ:?}", differ.len());
}

/// The `participant` lines of a Mermaid sequence stand in the order of the
/// columns of the picture, which the read-back lists left to right.
#[test]
fn the_participants_of_a_sequence_stand_in_the_order_of_its_columns() {
    use horsegirl_core::describe::describe;
    use horsegirl_core::lens::{self, SEQUENCE};
    use horsegirl_core::model::lower;
    use horsegirl_core::syntax::parse;
    use horsegirl_core::text::Style;

    let fixtures = [
        (
            include_str!("../../../examples/checkout.horse")
                .replace("show flow", "show sequence of checkout"),
            "checkout",
        ),
        (
            format!(
                "{}show sequence of sign in\n",
                include_str!("stories/sign-in.horse")
            ),
            "sign in",
        ),
    ];
    for (source, story) in fixtures {
        let model = lower(&parse(&source).tree);
        let scene = lens::draw(
            &lens::shown(&model, model.shows.first()),
            &SEQUENCE,
            None,
            Style { size: 14.0 },
        );
        let text = describe(&scene).text();
        let columns = text
            .lines()
            .find_map(|line| line.strip_prefix("Columns: "))
            .unwrap_or_else(|| panic!("{story}: no columns line in {text}"))
            .trim_end_matches('.')
            .to_owned();
        let written = blocks(&source).unwrap();
        let [block] = written.blocks.as_slice() else {
            panic!("{story}: {} blocks", written.blocks.len());
        };
        let participants: Vec<&str> = block
            .text
            .lines()
            .filter_map(|line| line.trim().strip_prefix("participant "))
            .filter_map(|rest| rest.split_once(" as ").map(|(_, name)| name))
            .collect();
        assert_eq!(participants.join(", "), columns, "{story}");
    }
}

/// `from` and `by` name the story as `of` does, and the Mermaid block is the
/// same. The check and the SVG backend take any word, so this backend does too.
#[test]
fn a_sequence_names_its_story_after_any_keyword() {
    let story = include_str!("stories/sign-in.horse");
    let block = |keyword: &str| {
        let source = format!("{story}show sequence {keyword} sign in\n");
        let written = blocks(&source).unwrap();
        assert!(
            written.diagnostics.iter().all(|d| d.code != "E0601"),
            "{keyword}: {:?}",
            written.diagnostics
        );
        let [block] = written.blocks.as_slice() else {
            panic!("{keyword}: {} blocks", written.blocks.len());
        };
        block.text.clone()
    };
    let of = block("of");
    assert_eq!(block("from"), of);
    assert_eq!(block("by"), of);
}
