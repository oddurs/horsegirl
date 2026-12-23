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
    for part in ["`size`", "`A`, `B`", "`A { size: 10 }`"] {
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
fn numbers_too_far_apart_give_a_warning_with_advice_that_works() {
    let numbers = "A { size: 1000000000000000 }\nB { size: 0.0000000000000001 }\n";
    let found = check(&format!("{numbers}show weight\n"));
    let far = found.iter().find(|d| d.code == "W0311").expect("W0311");
    assert!(far.message.contains("`scale: large`"), "{}", far.message);
    let split = format!(
        "{numbers}A {{ scale: large }}\nB {{ scale: small }}\n\
         show weight where scale is large\nshow weight where scale is small\n"
    );
    assert_eq!(check(&split), []);
}

#[test]
fn the_advice_for_a_small_box_names_it_on_a_second_line() {
    let numbers = "A { size: 500000 }\nB { size: 60 }\n";
    let found = check(&format!("{numbers}show weight\n"));
    assert!(
        found[0]
            .message
            .contains("`show weight where scale is small`"),
        "{}",
        found[0].message
    );
    let source = format!("{numbers}B {{ scale: small }}\nshow weight where scale is small\n");
    assert_eq!(check(&source), []);
    assert_eq!(texts_of(&drawn(&source), "B"), ["B", "60"]);
}

/// The group that holds each box comes from the model. The box of a thing
/// with a tiny number beside a huge group lies on the border of that group.
#[test]
fn a_box_is_inside_the_group_that_the_file_puts_it_in() {
    let source = "G {\n  x { size: 100000000000 }\n}\ny { size: 1 }\nshow weight\n";
    let read = describe(&drawn(source));
    let weight = read.weight.expect("a weight read-back");
    let inside = |name: &str| {
        let found = weight.boxes.iter().find(|b| b.name == name);
        found.expect("a box").inside.clone()
    };
    assert_eq!(inside("y"), None);
    assert_eq!(inside("x"), Some("G".to_owned()));
}

#[test]
fn a_number_too_large_to_add_is_reported_and_the_total_stays_finite() {
    let huge = format!("1{}", "0".repeat(308));
    let source =
        format!("A {{ size: {huge} }}\nB {{ size: {huge} }}\nC {{ size: 1 }}\nshow weight\n");
    let found = check(&source);
    assert_eq!(codes(&found), ["W0310"]);
    assert!(found[0].message.contains("`A`"), "{}", found[0].message);
    let json = describe(&drawn(&source)).to_json();
    assert!(json.contains(r#""total":1,"#), "{json}");
}

#[test]
fn the_keys_that_e0301_suggests_work() {
    let source = "\
G {
  A { \"lines of code\": 5 }
  B { zero: 0 }
}
G { files: 9 }
show weight
";
    let found = check(source);
    let error = found.iter().find(|d| d.code == "E0301").expect("E0301");
    let line = "show weight { area: \"lines of code\" }";
    assert!(error.message.contains(line), "{}", error.message);
    for key in ["files", "zero }"] {
        assert!(!error.message.contains(key), "{}", error.message);
    }
    let fixed = source.replace("show weight\n", &format!("{line}\n"));
    assert!(!codes(&check(&fixed)).contains(&"E0301"));
    assert_eq!(texts_of(&drawn(&fixed), "A"), ["A", "5"]);
    // The example of the braces names a thing that can hold a number.
    let bare = check("G {\n  A\n}\nshow weight\n");
    assert!(
        bare[0].message.contains("`A { size: 10 }`"),
        "{}",
        bare[0].message
    );
}

#[test]
fn a_group_whose_parts_a_where_clause_drops_states_no_number() {
    let source = "\
G { owner: x
  size: 100
}
G {
  A { size: 1, owner: y }
}
B { size: 1, owner: x }
show weight where owner is x
";
    let scene = drawn(source);
    let read = describe(&scene).text();
    assert!(read.contains("total 1."), "{read}");
    assert_eq!(check(source), []);
    let only = source.replace("B { size: 1, owner: x }", "B { size: 1 }");
    let found = check(&only);
    assert_eq!(codes(&found), ["E0301"], "{found:?}");
}

#[test]
fn the_advice_for_a_thing_with_0_or_a_text_is_to_replace_it() {
    let found = check("A { size: 4 }\nB { size: 0 }\nshow weight\n");
    let message = &found[0].message;
    assert!(message.contains("no number above 0"), "{message}");
    assert!(message.contains("change that value"), "{message}");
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

#[test]
fn e0301_says_to_change_a_value_that_a_second_fact_cannot_replace() {
    let huge = format!("A {{ size: 1{} }}\n", "0".repeat(20));
    for source in ["A { size: 0 }\n", huge.as_str()] {
        let found = check(&format!("{source}show weight\n"));
        let message = &found[0].message;
        assert!(message.contains("change that value"), "{message}");
        assert!(!message.contains("10 }"), "{message}");
        assert!(!message.contains("area: lines"), "{message}");
    }
    let none = check("A\nshow weight\n");
    assert!(
        !none[0].message.contains("area: lines"),
        "{}",
        none[0].message
    );
}

#[test]
fn the_advice_keeps_the_depth_and_works_for_a_folded_group() {
    let source = "\
A { size: 500000 }
G {
  B { size: 60 }
}
show weight at depth 1
";
    let found = check(source);
    assert_eq!(codes(&found), ["N0302"]);
    let message = &found[0].message;
    assert!(message.contains("each thing inside"), "{message}");
    assert!(
        message.contains("`show weight at depth 1 where scale is small`"),
        "{message}"
    );
    let followed = "\
A { size: 500000 }
G { scale: small
  B { size: 60, scale: small }
}
show weight at depth 1 where scale is small
";
    assert_eq!(check(followed), []);
    assert_eq!(texts_of(&drawn(followed), "G"), ["G", "60"]);
}
