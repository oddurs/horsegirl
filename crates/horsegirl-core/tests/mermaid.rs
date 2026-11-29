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
