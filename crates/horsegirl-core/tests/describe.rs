//! The read-back of a scene: what an agent learns of a picture it cannot see.

use horsegirl_core::describe::{Handoff, describe};
use horsegirl_core::lens::{self, FLOW};
use horsegirl_core::model::{Fact, lower};
use horsegirl_core::overlap::crossings;
use horsegirl_core::scene::{Point, Rect, Role, Scene, Shape};
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;

const STYLE: Style = Style { size: 14.0 };

fn shape(role: Role, of: &[&str], rect: (f64, f64, f64, f64), points: &[(f64, f64)]) -> Shape {
    Shape {
        role,
        of: of.iter().map(|&name| name.to_owned()).collect(),
        rect: Rect {
            x: rect.0,
            y: rect.1,
            width: rect.2,
            height: rect.3,
        },
        points: points.iter().map(|&(x, y)| Point { x, y }).collect(),
        text: String::new(),
        facts: Vec::new(),
        step: None,
    }
}

fn scene(shapes: Vec<Shape>) -> Scene {
    Scene {
        width: 200.0,
        height: 100.0,
        font_size: 14.0,
        colour: None,
        shapes,
    }
}

fn draw(source: &str) -> Scene {
    lens::draw(&lower(&parse(source).tree), &FLOW, None, STYLE)
}

#[test]
fn two_boxes_that_overlap_read_back_as_one_overlap() {
    let a = shape(Role::Thing, &["a"], (0.0, 0.0, 60.0, 36.0), &[]);
    let b = shape(Role::Thing, &["b"], (50.0, 30.0, 60.0, 36.0), &[]);
    let text = describe(&scene(vec![a, b])).text();
    assert!(text.ends_with("\n1 overlap and 0 crossings."), "{text}");
    assert!(
        text.starts_with("2 things, 0 groups and 0 links.\n"),
        "{text}"
    );
}

#[test]
fn two_links_that_cross_read_back_as_one_crossing() {
    let across = shape(
        Role::Link,
        &["a", "b"],
        (0.0, 0.0, 0.0, 0.0),
        &[(0.0, 50.0), (100.0, 50.0)],
    );
    let down = shape(
        Role::Link,
        &["c", "d"],
        (0.0, 0.0, 0.0, 0.0),
        &[(50.0, 0.0), (50.0, 100.0)],
    );
    // Two links that meet at an end, or share the line that leaves a thing,
    // do not cross.
    let on = shape(
        Role::Link,
        &["a", "f"],
        (0.0, 0.0, 0.0, 0.0),
        &[(0.0, 50.0), (30.0, 50.0)],
    );
    let to = shape(
        Role::Link,
        &["g", "h"],
        (0.0, 0.0, 0.0, 0.0),
        &[(50.0, 100.0), (80.0, 100.0)],
    );
    let scene = scene(vec![across, down, on, to]);
    assert_eq!(crossings(&scene), 1);
    assert!(
        describe(&scene)
            .text()
            .ends_with("0 overlaps and 1 crossing.")
    );
}

#[test]
fn the_reference_file_reads_back_its_path_its_busiest_thing_and_its_handoffs() {
    let found = describe(&draw(include_str!("../../../examples/checkout.horse")));
    assert_eq!((found.things, found.groups, found.links), (9, 1, 9));
    assert_eq!(
        found.deepest,
        [
            "Mobile app",
            "API gateway",
            "Orders",
            "Payments",
            "Notify",
            "Events",
            "Email provider"
        ]
    );
    assert_eq!(found.busiest, Some(("API gateway".to_owned(), 4)));
    let first = Handoff {
        from: "Web app".to_owned(),
        to: "API gateway".to_owned(),
        from_owner: "Apps".to_owned(),
        to_owner: "Platform".to_owned(),
    };
    assert_eq!(found.handoffs.first(), Some(&first));
    assert_eq!((found.overlaps, found.crossings), (0, 0));
}

#[test]
fn a_link_between_two_things_of_one_owner_is_no_handoff() {
    let found = describe(&draw("A -> B\nB -> C\nA, B { owner: X }\nC { owner: Y }\n"));
    let pairs: Vec<(&str, &str)> = found
        .handoffs
        .iter()
        .map(|h| (h.from.as_str(), h.to.as_str()))
        .collect();
    assert_eq!(pairs, [("B", "C")]);
}

#[test]
fn a_thing_with_no_owner_hands_nothing_off() {
    let mut scene = draw("A -> B\n");
    let owned = scene
        .shapes
        .iter_mut()
        .find(|s| s.role == Role::Thing)
        .unwrap();
    owned.facts.push(Fact {
        key: "owner".to_owned(),
        value: "X".to_owned(),
    });
    assert_eq!(describe(&scene).handoffs, []);
}

#[test]
fn a_picture_with_no_link_reads_back_with_no_path() {
    let text = describe(&draw("A\n")).text();
    assert_eq!(
        text,
        "1 thing, 0 groups and 0 links.\nDeepest path: none.\nBusiest thing: none.\n\
         0 handoffs.\nDrawn size: 37.34 by 36 pixels.\n0 overlaps and 0 crossings."
    );
}

#[test]
fn the_json_names_each_field_once_on_one_line() {
    let json = describe(&draw("A -> B: go\n")).to_json();
    assert_eq!(
        json,
        "{\"things\":2,\"groups\":0,\"links\":1,\"deepest_path\":[\"A\",\"B\"],\
         \"busiest\":{\"name\":\"A\",\"links\":1},\"handoffs\":[],\"width\":138.68,\
         \"height\":36,\"overlaps\":0,\"crossings\":0}"
    );
}

#[test]
fn a_link_that_closes_a_loop_through_a_group_is_no_part_of_the_deepest_path() {
    // The layout turns `C -> G`, since `A` in `G` leads to `C`, so the picture
    // has two columns and no chain of three links.
    let found = describe(&draw("G { A, B }\nA -> C\nC -> G\nG -> D\nshow flow\n"));
    assert_eq!(found.deepest, ["A", "C"]);
}
