//! One picture of what changed between two versions of a file.

use horsegirl_core::data;
use horsegirl_core::describe::describe;
use horsegirl_core::diff::{Change, union};
use horsegirl_core::model::lower;
use horsegirl_core::overlap::overlaps;
use horsegirl_core::picture::{Picture, Version, diffs, pictures};
use horsegirl_core::scene::{Role, Scene, Shape};
use horsegirl_core::syntax::parse;
use horsegirl_core::theme::Theme;

fn version(source: &str) -> Version<'_> {
    Version {
        source,
        files: data::NONE,
    }
}

fn drawn(before: &str, after: &str) -> Vec<Picture> {
    diffs(version(before), version(after), "t", &Theme::plain()).unwrap()
}

fn scene(before: &str, after: &str) -> Scene {
    drawn(before, after).remove(0).scene
}

fn shape<'a>(scene: &'a Scene, role: Role, of: &[&str]) -> &'a Shape {
    let found = scene.shapes.iter().find(|s| s.role == role && s.of == of);
    found.unwrap_or_else(|| panic!("no {role:?} {of:?}"))
}

/// The names of each shape with this change, with its role.
fn with(scene: &Scene, change: Change) -> Vec<String> {
    let shapes = scene.shapes.iter().filter(|s| s.change == Some(change));
    let shapes = shapes.filter(|s| s.role != Role::Label);
    shapes
        .map(|s| format!("{} {}", s.role.as_str(), s.of.join(" -> ")))
        .collect()
}

const EXAMPLES: [&str; 3] = [
    include_str!("../../../examples/checkout.horse"),
    include_str!("edits/platform/v0.horse"),
    include_str!("edits/drizzle/v0.horse"),
];

const LENSES: &str = "show flow\nshow flow at depth 1\nshow matrix\nshow seams\n";

#[test]
fn the_diff_of_a_file_with_itself_is_the_plain_picture() {
    for source in EXAMPLES {
        for shows in ["", LENSES] {
            let source = format!("{source}\n{shows}");
            let plain = pictures(&source, "t", &Theme::plain()).unwrap();
            let same = drawn(&source, &source);
            assert_eq!(same.len(), plain.len());
            for (same, plain) in same.iter().zip(&plain) {
                assert_eq!(same.label, plain.label);
                assert_eq!(same.svg, plain.svg);
            }
        }
    }
}

#[test]
fn each_shape_that_one_version_states_is_marked() {
    let scene = scene("a -> b\nb -> c\n", "a -> b\nb -> d\n");
    assert_eq!(with(&scene, Change::Added), ["link b -> d", "thing d"]);
    assert_eq!(with(&scene, Change::Removed), ["link b -> c", "thing c"]);
    let svg = &drawn("a -> b\nb -> c\n", "a -> b\nb -> d\n")[0].svg;
    assert!(svg.contains("class=\"link added\""));
    assert!(svg.contains("class=\"link removed\""));
    assert!(svg.contains("stroke-dasharray:1 4"));
}

#[test]
fn the_read_back_lists_what_was_added_removed_and_changed() {
    let before = "a -> b: x\nb -> c\ne { owner: One }\n";
    let after = "a -> b: y\nb -> \"new: one\"\ne { owner: Two }\n";
    let read = describe(&scene(before, after));
    let text = read.text();
    let lines: Vec<&str> = text.lines().rev().take(3).collect();
    assert_eq!(
        lines,
        [
            "Changed: e, a -> b.",
            "Removed: c, b -> c.",
            "Added: \"new: one\", b -> \"new: one\".",
        ]
    );
    let json = read.to_json();
    assert!(
        json.ends_with(
            ",\"changes\":{\"added\":{\"things\":[\"new: one\"],\"links\":[{\"from\":\"b\",\
             \"to\":\"new: one\"}]},\"removed\":{\"things\":[\"c\"],\"links\":[{\"from\":\"b\",\
             \"to\":\"c\"}]},\"changed\":{\"things\":[\"e\"],\"links\":[{\"from\":\"a\",\
             \"to\":\"b\"}]},\"stories\":[]}}"
        ),
        "{json}"
    );
}

#[test]
fn a_thing_that_goes_stays_where_it_was() {
    let before = include_str!("edits/checkout/v4.horse");
    let after = include_str!("edits/checkout/v5.horse");
    let was = pictures(before, "t", &Theme::plain())
        .unwrap()
        .remove(0)
        .scene;
    let now = scene(before, after);
    let boxes = |scene: &Scene| -> Vec<(Vec<String>, String)> {
        let things = scene.shapes.iter().filter(|s| s.role == Role::Thing);
        things
            .map(|s| (s.of.clone(), format!("{:.2?}", s.rect)))
            .collect()
    };
    assert_eq!(boxes(&was), boxes(&now));
    assert!(with(&now, Change::Removed).contains(&"thing Mobile app".to_owned()));
    assert_eq!(with(&now, Change::Added), [""; 0]);
}

#[test]
fn a_change_inside_a_folded_group_is_in_the_read_back() {
    let before = "x -> a\nG { a, b }\nshow flow at depth 1\n";
    let after = "x -> a\nx -> b\nG { a, b, c }\nshow flow at depth 1\n";
    let scene = scene(before, after);
    // The line from x to G stands for a link that stays and for a new one.
    assert_eq!(with(&scene, Change::Added), [""; 0]);
    assert!(describe(&scene).text().contains("\nAdded: c, x -> b.\n"));
    // Each link that the line stands for is new.
    let new = self::scene("x\nG { a }\nshow flow at depth 1\n", before);
    assert_eq!(with(&new, Change::Added), ["link x -> G"]);
}

#[test]
fn a_group_that_goes_keeps_its_part_and_a_thing_that_moves_has_its_new_group() {
    let scene = scene("G { a, b }\nH { c }\na -> c\n", "H { a, c }\na -> c\n");
    assert_eq!(with(&scene, Change::Removed), ["group G", "thing b"]);
    let read = describe(&scene).text();
    assert!(read.ends_with("\nChanged: a."), "{read}");
    let (outer, inner) = (
        shape(&scene, Role::Group, &["H"]).rect,
        shape(&scene, Role::Thing, &["a"]).rect,
    );
    assert!(outer.x < inner.x && inner.x + inner.width < outer.x + outer.width);
}

#[test]
fn a_story_has_the_steps_of_both_versions_in_order() {
    let before = "story s {\na -> b: one\nb -> c: two\nb -> a: three\n}\nshow sequence\n";
    let after = "story s {\na -> b: one\nb -> d: new\nb -> a: three\n}\nshow sequence\n";
    let scene = scene(before, after);
    let steps: Vec<(usize, Option<Change>)> = (scene.shapes.iter())
        .filter(|s| s.role == Role::Link)
        .map(|s| (s.step.unwrap().number, s.change))
        .collect();
    assert_eq!(
        steps,
        [
            (1, None),
            (2, Some(Change::Removed)),
            (3, Some(Change::Added)),
            (4, None)
        ]
    );
    assert!(describe(&scene).text().ends_with("\nChanged stories: s."));
    // The link of a step that goes can stay in the file.
    let link = "story s {\na -> b: one\n}\nb -> c\n";
    let read = describe(&self::scene(&format!("{link}story t {{\nb -> c\n}}"), link)).text();
    assert!(
        read.ends_with("\nRemoved: nothing.\nChanged stories: t."),
        "{read}"
    );
}

#[test]
fn the_show_lines_of_the_later_version_choose_the_pictures() {
    let labels = |before: &str, after: &str| -> Vec<String> {
        let drawn = drawn(before, after).into_iter();
        drawn.map(|picture| picture.label).collect()
    };
    let (flow, matrix) = (
        "a -> b\nshow flow\n",
        "a -> b\na -> c\nshow matrix\nshow flow\n",
    );
    assert_eq!(labels(flow, matrix), ["matrix", "flow"]);
    assert_eq!(labels(matrix, flow), ["flow"]);
}

// Nothing covers anything, and each picture that has a shape for the new
// thing marks it. The seams picture has a box for its owner.
#[test]
fn every_lens_marks_a_new_thing() {
    let before = "a -> b\na { owner: One }\nb { owner: Two }\n";
    let shows = "show flow\nshow matrix\nshow seams\nshow rings from a\n";
    let after = format!("{before}b -> c: later\nc {{ owner: a }}\n{shows}");
    for picture in drawn(before, &after) {
        let name = if picture.label == "seams" { "a" } else { "c" };
        let marked: Vec<&str> = (picture.scene.shapes.iter())
            .filter(|s| s.change.is_some() && s.of.len() == 1)
            .map(|s| s.of[0].as_str())
            .collect();
        assert!(!marked.is_empty(), "{}", picture.label);
        assert!(
            marked.iter().all(|&n| n == name),
            "{}: {marked:?}",
            picture.label
        );
        assert_eq!(overlaps(&picture.scene).len(), 0, "{}", picture.label);
    }
}

#[test]
fn the_union_with_nothing_is_the_other_version() {
    let model = lower(&parse(EXAMPLES[0]).tree);
    let nothing = lower(&parse("").tree);
    let added = union(&nothing, &model);
    let names = |model: &horsegirl_core::model::Model| -> Vec<String> {
        model.things.iter().map(|t| t.name.clone()).collect()
    };
    assert_eq!(added.changes.added.things, names(&model));
    assert_eq!(added.changes.added.links.len(), model.links.len());
    let removed = union(&model, &nothing);
    assert_eq!(removed.changes.removed.things, names(&model));
    assert!(union(&model, &model).changes.is_empty());
}
