//! The weight lens: what is big.

use horsegirl_core::check::check;
use horsegirl_core::describe::describe;
use horsegirl_core::diagnostic::Diagnostic;
use horsegirl_core::lens::{self, WEIGHT, weight::amount};
use horsegirl_core::overlap::overlaps;
use horsegirl_core::picture::{pictures, texts};
use horsegirl_core::scene::{Role, Scene, Shape};
use horsegirl_core::theme::Theme;

/// The example of LENS-88, with facts for it.
const EXAMPLE: &str = "\
Web app { lines: 5200 }
Services {
  Orders { lines: 4100 }
  Payments { lines: 2600 }
  Notify { lines: 900 }
}
Platform {
  Postgres { lines: 1500 }
  Events { lines: 700 }
}
Web app -> Orders
show weight { area: lines }
";

fn drawn(source: &str) -> Scene {
    let mut found = pictures(source, "weight", &Theme::plain()).expect("weight is drawn");
    assert_eq!(found.len(), 1);
    found.remove(0).scene
}

fn codes(diagnostics: &[Diagnostic]) -> Vec<&str> {
    diagnostics.iter().map(|d| d.code).collect()
}

fn thing<'a>(scene: &'a Scene, name: &str) -> &'a Shape {
    scene
        .shapes
        .iter()
        .find(|s| matches!(s.role, Role::Thing | Role::Group) && s.of == [name])
        .unwrap_or_else(|| panic!("no box for {name}"))
}

fn texts_of<'a>(scene: &'a Scene, name: &str) -> Vec<&'a str> {
    scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Label && s.of == [name])
        .map(|s| s.text.as_str())
        .collect()
}

#[test]
fn the_example_draws_each_area_in_proportion_with_no_overlap() {
    assert_eq!(check(EXAMPLE), []);
    let scene = drawn(EXAMPLE);
    assert_eq!(overlaps(&scene), []);
    let per_line = |name: &str, lines: f64| {
        let rect = thing(&scene, name).rect;
        rect.width * rect.height / lines
    };
    let web = per_line("Web app", 5200.0);
    for (name, lines) in [("Orders", 4100.0), ("Notify", 900.0), ("Events", 700.0)] {
        assert!((per_line(name, lines) / web - 1.0).abs() < 1e-6, "{name}");
    }
    assert!(scene.shapes.iter().all(|s| s.role != Role::Link));
    assert_eq!(texts_of(&scene, "Orders"), ["Orders", "4100"]);
    assert_eq!(texts_of(&scene, "Services"), ["Services"]);
}

#[test]
fn describe_reads_the_boxes_back_largest_first() {
    let read = describe(&drawn(EXAMPLE));
    let text = read.text();
    let (head, _) = text.split_once("Drawn size").expect("a size line");
    assert_eq!(
        head,
        "Weight by lines: 6 things in 2 groups, total 15000.\n\
         Largest first: Services 7600 (51%), Web app 5200 (35%), Platform 2200 (15%).\n\
         In Services: Orders 4100 (27%), Payments 2600 (17%), Notify 900 (6%).\n\
         In Platform: Postgres 1500 (10%), Events 700 (5%).\n"
    );
    assert!(text.ends_with("0 overlaps and 0 crossings."), "{text}");
    let json = read.to_json();
    assert!(
        json.contains(r#""weight":{"by":"lines","total":15000,"boxes":[{"name":"Services","value":7600,"inside":null}"#),
        "{json}"
    );
}

#[test]
fn a_line_with_no_braces_reads_the_fact_size() {
    let scene = drawn("A { size: 3 }\nB { size: 1 }\nshow weight\n");
    let (a, b) = (thing(&scene, "A").rect, thing(&scene, "B").rect);
    assert!((a.width * a.height / (b.width * b.height) - 3.0).abs() < 1e-6);
    assert_eq!(check("A { size: 3 }\nshow weight\n"), []);
}

#[test]
fn a_file_with_no_number_names_the_things_and_the_key() {
    let found = check("G { A, B }\nshow weight\n");
    assert_eq!(codes(&found), ["E0301"]);
    for part in ["`size`", "`A`, `B`", "`show weight { area: lines }`"] {
        assert!(found[0].message.contains(part), "{}", found[0].message);
    }
    let other = check("A { lines: 4 }\nshow weight\n");
    assert_eq!(codes(&other), ["E0301"]);
    assert!(
        other[0]
            .message
            .contains("write `show weight { area: lines }`"),
        "{}",
        other[0].message
    );
}

#[test]
fn each_thing_that_the_picture_leaves_out_is_named() {
    let source = "A { size: 4 }\nB\nC { size: big }\nD { size: 0 }\nshow weight\n";
    let found = check(source);
    assert_eq!(codes(&found), ["W0310"]);
    for part in ["`B`", "`C` (`big` is no number)", "`D` (0 has no area)"] {
        assert!(found[0].message.contains(part), "{}", found[0].message);
    }
    let scene = drawn(source);
    let boxes = scene.shapes.iter().filter(|s| s.role == Role::Thing);
    assert_eq!(boxes.count(), 1);
}

#[test]
fn a_box_too_thin_for_its_name_keeps_its_area_and_is_named() {
    let source = "A { size: 500000 }\nB { size: 60 }\nshow weight\n";
    let found = check(source);
    assert_eq!(codes(&found), ["N0302"]);
    assert!(found[0].message.contains("`B`"), "{}", found[0].message);
    let scene = drawn(source);
    assert_eq!(texts_of(&scene, "B"), Vec::<&str>::new());
    let (a, b) = (thing(&scene, "A").rect, thing(&scene, "B").rect);
    let ratio = a.width * a.height / (b.width * b.height);
    assert!((ratio / (500_000.0 / 60.0) - 1.0).abs() < 1e-6);
    assert_eq!(overlaps(&scene), []);
    assert!(describe(&scene).text().contains("B 60 (under 1%)"));
}

#[test]
fn a_group_name_wider_than_its_box_is_left_out() {
    let source =
        "A { size: 1000 }\nA very long name of a small group { B { size: 1 } }\nshow weight\n";
    let scene = drawn(source);
    assert_eq!(overlaps(&scene), []);
    assert_eq!(
        texts_of(&scene, "A very long name of a small group"),
        Vec::<&str>::new()
    );
    assert_eq!(codes(&check(source)), ["N0302"]);
}

#[test]
fn numbers_too_far_apart_give_a_warning() {
    let source = "A { size: 10000000000000000000000000000000000 }\nB { size: 1 }\nshow weight\n";
    assert!(codes(&check(source)).contains(&"W0311"));
}

#[test]
fn a_group_states_the_sum_of_its_parts_also_when_folded() {
    let source = "G { size: 99\n A { size: 0.1 }\n B { size: 0.2 } }\nC { size: 1 }\n";
    for line in ["show weight\n", "show weight at depth 1\n"] {
        let scene = drawn(&format!("{source}{line}"));
        let read = describe(&scene).text();
        assert!(read.contains("total 1.3."), "{read}");
        assert!(read.contains("G 0.3 (23%)"), "{read}");
        assert_eq!(overlaps(&scene), []);
    }
}

#[test]
fn a_number_is_digits_with_at_most_one_point() {
    assert_eq!(amount("4100"), Some(4100.0));
    assert_eq!(amount(" 2.5 "), Some(2.5));
    for text in ["", "-1", "1e3", ".5", "5.", "1.2.3", "1,200", "inf"] {
        assert_eq!(amount(text), None, "{text}");
    }
}

#[test]
fn the_lens_is_declared_as_dials_and_draws_no_text() {
    let dials: Vec<String> = WEIGHT.dials.iter().map(ToString::to_string).collect();
    assert_eq!(dials, ["inside: group", "area: size"]);
    assert_eq!(lens::find("weight"), Some(&WEIGHT));
    let options = horsegirl_core::terminal::Options::default();
    assert_eq!(texts(EXAMPLE, options).unwrap_err().code, "E0302");
}

#[test]
fn area_binds_on_weight_only() {
    let found = check("A -> B\nshow flow { area: size }\n");
    assert_eq!(codes(&found), ["E0308"]);
}
