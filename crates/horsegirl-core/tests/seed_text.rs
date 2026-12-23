//! The seed that an SVG picture holds: it reads back as it was written, a
//! picture drawn from its own seed does not change, and a damaged seed cannot
//! change anything but where the layout starts.

#![cfg(not(target_family = "wasm"))]

use horsegirl_core::data;
use horsegirl_core::lens::{self, NamedSeed, SeedUnit};
use horsegirl_core::picture::{Picture, Wanted, pictures, pictures_seeded};
use horsegirl_core::theme::Theme;

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");

/// The pictures of `source`, each from the seed that `svg` holds, and the notes
/// of the reads.
fn seeded(source: &str, svg: &str) -> (Vec<Picture>, Vec<String>) {
    let mut notes = Vec::new();
    let drawn = pictures_seeded(
        source,
        "t",
        &Theme::plain(),
        data::NONE,
        |wanted: &Wanted| {
            let (seed, note) = NamedSeed::read(svg, wanted.lens, SeedUnit::Px, wanted.things);
            notes.extend(note);
            seed
        },
    );
    (drawn.expect("the file draws"), notes)
}

fn first(source: &str) -> String {
    pictures(source, "t", &Theme::plain()).expect("the file draws")[0]
        .svg
        .clone()
}

/// A picture of one `show` line reads its own seed in full and stays as it is.
fn stays(name: &str, source: &str) {
    let Ok(drawn) = pictures(source, "t", &Theme::plain()) else {
        return;
    };
    for picture in &drawn {
        if !picture.svg.contains("<metadata id=\"horsegirl-seed\">") {
            continue;
        }
        let mut notes = Vec::new();
        let again = pictures_seeded(
            source,
            "t",
            &Theme::plain(),
            data::NONE,
            |wanted: &Wanted| {
                if wanted.label != picture.label {
                    return None;
                }
                let (seed, note) =
                    NamedSeed::read(&picture.svg, wanted.lens, SeedUnit::Px, wanted.things);
                assert!(seed.is_some(), "{name}");
                notes.extend(note);
                seed
            },
        )
        .expect("the file draws");
        assert_eq!(notes, Vec::<String>::new(), "{name}");
        let same = again.iter().find(|p| p.label == picture.label).unwrap();
        assert_eq!(same.svg, picture.svg, "{name} {}", picture.label);
    }
}

#[test]
fn a_picture_drawn_from_its_own_seed_gives_the_same_bytes() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let mut paths = Vec::new();
    for dir in ["corpus/horse", "examples"] {
        for entry in std::fs::read_dir(format!("{root}/{dir}")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "horse") {
                paths.push(path);
            }
        }
    }
    paths.sort();
    assert!(paths.len() > 200);
    for path in paths {
        let source = std::fs::read_to_string(&path).unwrap();
        stays(&path.display().to_string(), &source);
    }
}

#[test]
fn a_name_with_the_marks_of_the_format_reads_back() {
    let source = concat!(
        "\"a -> b\" -> \"x & <y>\"\n",
        "\"x & <y>\" -> \"p, q\"\n",
        "\"p, q\" -> \"c: d\": label\n",
        "\"c: d\" -> \"&lt;\"\n",
        "\"a -> b\" -> \"x & <y>\": twice\n",
        "Box { \"c: d\", \"two  spaces\" }\n",
        "\"two  spaces\" -> node 1 2\n",
    );
    let svg = first(source);
    let things = 9;
    let (seed, note) = NamedSeed::read(&svg, lens::FLOW.name, SeedUnit::Px, things);
    assert_eq!(note, None);
    let seed = seed.unwrap();
    let names: Vec<&str> = seed.nodes.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "&lt;",
            "a -> b",
            "c: d",
            "node 1 2",
            "p, q",
            "two  spaces",
            "x & <y>"
        ]
    );
    assert!(seed.groups.contains_key("Box"));
    assert_eq!(seed.links.len(), 5);
    stays("marks", source);
}

/// `svg` with `from` as `to` in its seed.
fn damaged(svg: &str, from: &str, to: &str) -> String {
    assert!(svg.contains(from), "{from} is in the picture");
    svg.replacen(from, to, 1)
}

/// The first `node` line of the seed of `svg`.
fn node_line(svg: &str) -> &str {
    svg.lines().find(|line| line.starts_with("node ")).unwrap()
}

#[test]
fn a_seed_that_cannot_be_used_gives_the_unseeded_picture_and_says_why() {
    let plain = first(CHECKOUT);
    let header = "horsegirl-seed 1 flow px";
    for (svg, why) in [
        (
            damaged(&plain, header, "horsegirl-seed 1 rings px"),
            "`show rings`",
        ),
        (
            damaged(&plain, header, "horsegirl-seed 1 flow cells"),
            "in `cells`",
        ),
        (
            damaged(&plain, header, "horsegirl-seed 2 flow px"),
            "format `2`",
        ),
        (damaged(&plain, header, "hello"), "no header"),
        (
            damaged(&plain, "id=\"horsegirl-seed\"", "id=\"x\""),
            "holds no seed",
        ),
        ("<svg></svg>\n".to_owned(), "holds no seed"),
    ] {
        let (drawn, notes) = seeded(CHECKOUT, &svg);
        assert_eq!(drawn[0].svg, plain, "{why}");
        assert_eq!(notes.len(), 1, "{why}");
        assert!(notes[0].contains(why), "{}: {why}", notes[0]);
    }
}

#[test]
fn an_entry_that_fails_is_dropped_and_the_note_names_the_reason() {
    let plain = first(CHECKOUT);
    let line = node_line(&plain);
    let [_, rank, centre, name] = line.splitn(4, ' ').collect::<Vec<_>>()[..] else {
        panic!("{line}");
    };
    let all = NamedSeed::read(&plain, "flow", SeedUnit::Px, 10).0.unwrap();
    for (changed, why) in [
        (format!("node {rank} NaN {name}"), "not finite"),
        (format!("node {rank} 1e8 {name}"), "not finite"),
        (format!("node {rank} 4px {name}"), "not a number"),
        (format!("node 10 {centre} {name}"), "the rank `10`"),
        ("node".to_owned(), "cannot be read"),
    ] {
        let svg = damaged(&plain, line, &changed);
        let (seed, note) = NamedSeed::read(&svg, "flow", SeedUnit::Px, 10);
        assert_eq!(seed.unwrap().nodes.len(), all.nodes.len() - 1, "{why}");
        let note = note.unwrap();
        assert!(note.starts_with("1 entry"), "{note}");
        assert!(note.contains(why), "{note}: {why}");
    }
}

/// A seed with any numbers that pass the checks only moves where the solver
/// starts, so it must never stop a draw.
#[test]
fn a_seed_with_wrong_places_still_draws() {
    let sources = [
        CHECKOUT.to_owned(),
        "A -> B\nB -> C\nC -> A\nG { B, H { C } }\nA -> G\nG -> D\nshow flow at depth 1\n"
            .to_owned(),
    ];
    let mut state = 0x9e37_79b9_u64;
    let mut next = move |below: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % below
    };
    for source in &sources {
        let plain = first(source);
        let (_, rest) = plain
            .split_once("<metadata id=\"horsegirl-seed\">\n")
            .unwrap();
        let (body, _) = rest.split_once("</metadata>").unwrap();
        for round in 0..200 {
            let mut edited = String::new();
            for line in body.lines() {
                let fields: Vec<String> = line
                    .split(' ')
                    .enumerate()
                    .map(|(i, field)| {
                        let numeric = field.parse::<f64>().is_ok() && i > 0;
                        if !numeric || next(3) != 0 || line.starts_with("horsegirl") {
                            field.to_owned()
                        } else {
                            match next(4) {
                                0 => "0".to_owned(),
                                1 => "-10000000".to_owned(),
                                2 => "10000000".to_owned(),
                                _ => next(9).to_string(),
                            }
                        }
                    })
                    .collect();
                if next(10) != 0 || line.starts_with("horsegirl") {
                    edited.push_str(&fields.join(" "));
                    edited.push('\n');
                }
            }
            let svg = format!("<metadata id=\"horsegirl-seed\">\n{edited}</metadata>");
            let (drawn, _) = seeded(source, &svg);
            assert!(drawn[0].svg.ends_with("</svg>\n"), "{round}");
        }
    }
}

/// A seed is a file that anything can write, so a note repeats little of it,
/// and nothing that a terminal or a reader would act on.
#[test]
fn a_note_cuts_and_escapes_what_it_repeats() {
    let plain = first(CHECKOUT);
    let header = "horsegirl-seed 1 flow px";
    let line = node_line(&plain);
    let long = "9".repeat(1_000_000);
    let hostile = "\u{1b}[2J\u{7}\u{202e}";
    for token in [long.as_str(), hostile] {
        for (from, to) in [
            (header, format!("horsegirl-seed {token} flow px")),
            (header, format!("horsegirl-seed 1 {token} px")),
            (header, format!("horsegirl-seed 1 flow {token}")),
            (line, format!("node 0 {token}x name")),
            (line, format!("node 0 1{token} name")),
            (line, format!("node {token} 0 name")),
        ] {
            let svg = damaged(&plain, from, &to);
            let (_, note) = NamedSeed::read(&svg, "flow", SeedUnit::Px, 10);
            let note = note.expect("a note");
            assert!(note.len() < 200, "{} bytes: {from}", note.len());
            assert!(
                note.chars().all(|c| c.is_ascii() && !c.is_ascii_control()),
                "{note:?}"
            );
        }
    }
}

/// The names of the nodes and of the ends of the links that the seed of
/// `source` gives back.
fn names(source: &str) -> Vec<String> {
    let svg = first(source);
    let (seed, note) = NamedSeed::read(&svg, "flow", SeedUnit::Px, 100);
    assert_eq!(note, None);
    let seed = seed.expect("a seed");
    let mut names: Vec<String> = seed.nodes.into_keys().collect();
    for key in seed.links.keys() {
        for end in [&key.from, &key.to] {
            assert!(
                names.contains(end) || seed.groups.contains_key(end),
                "`{end}` of a link is no name: {names:?}"
            );
        }
    }
    names.sort();
    names
}

#[test]
fn a_name_that_holds_a_double_quote_reads_back() {
    let source = "H { d, b }\nq\\\"r -> K\nK { c, e }\nsay \"hi\" x -> q\\\"r\n";
    let found = names(source);
    assert!(found.contains(&"q\\\"r".to_owned()), "{found:?}");
    stays("quote", source);
}

#[test]
fn a_name_that_holds_a_control_character_reads_back() {
    let source = "a\u{1}b -> \"c\u{2}, d\"\n\"c\u{2}, d\" -> e\\f\n";
    let found = names(source);
    assert_eq!(found, ["a\u{1}b", "c\u{2}, d", "e\\f"]);
    stays("control", source);
}

/// The cap on a seed file is some millions of bytes, so a name must be read in
/// one pass: a search to the end from each backslash takes minutes.
#[test]
fn a_long_run_of_backslashes_in_a_name_reads_in_one_pass() {
    let plain = first(CHECKOUT);
    let line = node_line(&plain);
    for run in ["\\", "\\z"] {
        let name = run.repeat(2_000_000);
        let svg = damaged(&plain, line, &format!("node 0 0 {name}"));
        let started = std::time::Instant::now();
        let (seed, _) = NamedSeed::read(&svg, "flow", SeedUnit::Px, 10);
        assert!(started.elapsed().as_secs() < 30, "{:?}", started.elapsed());
        let read = name.replace("\\\\", "\\");
        assert!(seed.expect("a seed").nodes.contains_key(&read));
    }
}

/// The text form has no entry for the order of a storyline, so a block in its
/// picture would hold nothing.
#[test]
fn a_storyline_picture_holds_no_seed() {
    let svg = first("story s {\n  A -> B\n  B -> C\n}\nshow storyline\n");
    assert!(!svg.contains("horsegirl-seed"), "{svg}");
}
