//! The Mermaid sequence diagrams of `corpus/sequence`, and a hand-written
//! fixture, read into a story as the Answer of SPIKE-194 maps them.

// The test reads files, and the WebAssembly runner gives a test no directory.
#![cfg(not(target_family = "wasm"))]

use std::path::{Path, PathBuf};

use horsegirl_core::check::check;
use horsegirl_core::diagnostic::LineIndex;
use horsegirl_core::mermaid::{Converted, convert};
use horsegirl_core::model::{Model, lower};
use horsegirl_core::syntax::parse;

const HERE: &str = env!("CARGO_MANIFEST_DIR");

fn corpus() -> Vec<PathBuf> {
    let dir = Path::new(HERE).join("../../corpus/sequence");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "mmd"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 16);
    files
}

fn stem(path: &Path) -> String {
    path.file_stem().unwrap().to_string_lossy().into_owned()
}

fn read(path: &Path) -> (String, Converted) {
    let source = std::fs::read_to_string(path).unwrap();
    let converted = convert(&source, &stem(path)).unwrap();
    (source, converted)
}

fn model(text: &str) -> Model {
    lower(&parse(text).tree)
}

/// The messages of a file, counted apart from the reader: each line with an
/// arrow that ends in `>`, `x` or `)`, and that is no note.
fn messages(source: &str) -> usize {
    source
        .lines()
        .filter(|line| !line.trim_start().to_ascii_lowercase().starts_with("note"))
        .filter(|line| ["->", "-x", "-)"].iter().any(|arrow| line.contains(arrow)))
        .count()
}

/// The code and the line of each warning.
fn warnings(source: &str, converted: &Converted) -> Vec<(&'static str, usize)> {
    let lines = LineIndex::new(source);
    let found = converted.diagnostics.iter();
    found
        .map(|d| (d.code, lines.position(d.span.start).line))
        .collect()
}

#[test]
fn the_first_corpus_diagram_is_its_golden_story() {
    let (source, converted) = read(&Path::new(HERE).join("../../corpus/sequence/0001.mmd"));
    let golden =
        std::fs::read_to_string(Path::new(HERE).join("tests/sequence/0001.horse")).unwrap();
    assert_eq!(converted.text, golden);
    let model = model(&converted.text);
    let [story] = model.stories.as_slice() else {
        panic!("{} stories", model.stories.len());
    };
    assert_eq!(story.name, "0001");
    assert_eq!(story.steps.len(), 22);
    assert_eq!(messages(&source), 22);
    // The steps are the messages in the order of the file.
    let labels: Vec<_> = story
        .steps
        .iter()
        .map(|step| step.label.clone().unwrap_or_default())
        .collect();
    let want: Vec<_> = source
        .lines()
        .filter_map(|line| line.split_once(": ").map(|(_, label)| label.to_owned()))
        .collect();
    assert_eq!(labels, want);
}

#[test]
fn every_corpus_diagram_is_a_story_that_checks() {
    let mut total = 0;
    for file in corpus() {
        let (source, converted) = read(&file);
        let errors: Vec<_> = check(&converted.text)
            .into_iter()
            .filter(|d| d.code.starts_with('E'))
            .collect();
        assert!(errors.is_empty(), "{file:?}: {errors:?}");
        let model = model(&converted.text);
        let [story] = model.stories.as_slice() else {
            panic!("{file:?}: {} stories", model.stories.len());
        };
        assert_eq!(story.steps.len(), messages(&source), "{file:?}");
        total += story.steps.len();
    }
    assert_eq!(total, 257);
}

#[test]
fn the_corpus_gives_a_warning_for_each_block_and_each_lost_message() {
    let (mut blocks, mut lost) = (0, 0);
    for file in corpus() {
        let (source, converted) = read(&file);
        for (code, line) in warnings(&source, &converted) {
            let text = source.lines().nth(line - 1).unwrap().trim();
            match code {
                "W0603" => {
                    let word = text.split_whitespace().next().unwrap();
                    assert!(
                        ["alt", "opt", "loop", "par"].contains(&word),
                        "{file:?}:{line}: {text}"
                    );
                    blocks += 1;
                }
                "W0601" => {
                    assert!(text.contains("-x"), "{file:?}:{line}: {text}");
                    lost += 1;
                }
                _ => panic!("{file:?}:{line}: {code} for {text}"),
            }
        }
    }
    assert_eq!((blocks, lost), (19, 17));
}

#[test]
fn a_lost_message_is_never_a_rule() {
    let mut steps = 0;
    for file in corpus() {
        let (source, converted) = read(&file);
        let lost = source.lines().filter(|line| line.contains("-x")).count();
        if lost == 0 {
            continue;
        }
        assert!(!converted.text.contains("-x"), "{file:?}");
        let model = model(&converted.text);
        assert!(model.rules.is_empty(), "{file:?}");
        steps += lost;
    }
    assert_eq!(steps, 17);
}

#[test]
fn a_box_a_title_a_create_and_an_unknown_line_convert() {
    let dir = Path::new(HERE).join("tests/sequence");
    let source = std::fs::read_to_string(dir.join("box-title-create.mmd")).unwrap();
    let converted = convert(&source, "box-title-create").unwrap();
    let golden = std::fs::read_to_string(dir.join("box-title-create.horse")).unwrap();
    assert_eq!(converted.text, golden);
    assert_eq!(warnings(&source, &converted), [("W0600", 13)]);
    let model = model(&converted.text);
    assert_eq!(model.stories[0].name, "Sign in");
    assert_eq!(model.stories[0].steps.len(), 4);
    let parent = |thing: &horsegirl_core::model::Thing| {
        thing.parent.map(|id| model.things[id].name.as_str())
    };
    let parts: Vec<_> = model
        .things
        .iter()
        .filter(|thing| parent(thing) == Some("Front end"))
        .map(|thing| thing.name.as_str())
        .collect();
    assert_eq!(parts, ["Web app", "User"]);
    assert!(model.things.iter().any(|thing| thing.name == "Store"));
    let found = check(&converted.text);
    assert!(found.is_empty(), "{found:?}");
}
