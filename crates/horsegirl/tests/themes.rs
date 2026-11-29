//! A theme changes colours and the font, never the scene: each corpus
//! diagram has one scene and one set of shapes under every theme.

use std::fs;
use std::path::{Path, PathBuf};

use horsegirl_core::lens;
use horsegirl_core::model::lower;
use horsegirl_core::svg;
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;
use horsegirl_core::theme::{MARGIN, NAMES, Theme};

/// The style of `horsegirl draw`.
const STYLE: Style = Style { size: 14.0 };

/// The `.horse` files of the converted corpus and the reference file, in the
/// same order on every machine.
fn corpus() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut paths: Vec<PathBuf> = fs::read_dir(root.join("corpus/horse"))
        .expect("the corpus is in the repository")
        .map(|entry| entry.expect("the entry reads").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "horse"))
        .collect();
    paths.sort();
    paths.push(root.join("examples/checkout.horse"));
    paths
}

/// The SVG with its `style` element taken out: every shape and its place.
/// The marker id holds a hash of the style, so it is set to one name.
fn shapes(svg: &str) -> String {
    let id = svg
        .split_once("<marker id=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .expect("the picture has a marker")
        .0;
    let svg = svg.replace(id, "hg-head");
    let start = svg.find("<style>").expect("the picture has a style");
    let end = svg.find("</style>").expect("the style ends") + "</style>".len();
    format!("{}{}", &svg[..start], &svg[end..])
}

#[test]
fn each_corpus_diagram_has_one_scene_under_every_theme() {
    let paths = corpus();
    assert!(paths.len() > 200, "the corpus holds {} files", paths.len());
    for path in &paths {
        let source = fs::read_to_string(path).expect("the file reads");
        let model = lower(&parse(&source).tree);
        let scene = lens::draw(&model, &lens::FLOW, None, STYLE);
        let json = scene.to_json();
        let plain = svg::draw_with(&scene, "c", &Theme::plain(), MARGIN);
        for name in NAMES {
            let theme = Theme::named(name).expect("a shipped theme");
            // The scene takes no theme, so the one drawn for this theme is
            // the one drawn for plain; the SVG is where a theme could leak.
            let again = lens::draw(&model, &lens::FLOW, None, STYLE);
            assert_eq!(again.to_json(), json, "{}: {name}", path.display());
            let drawn = svg::draw_with(&again, "c", &theme, MARGIN);
            assert_eq!(shapes(&drawn), shapes(&plain), "{}: {name}", path.display());
        }
    }
}

#[test]
fn the_themes_differ_in_their_style() {
    let plain = Theme::plain();
    for name in &NAMES[1..] {
        assert_ne!(Theme::named(name).as_ref(), Some(&plain), "{name}");
    }
}
