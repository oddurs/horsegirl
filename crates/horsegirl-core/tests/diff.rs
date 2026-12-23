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
    // Each arrow head has the change of its link, and no other the accent.
    let heads = |class: &str| svg.matches(&format!("class=\"head {class}\"")).count();
    assert_eq!(["same", "added", "removed"].map(heads), [1, 1, 1]);
    assert!(svg.contains("-added)\"") && svg.contains("-removed)\""));
    let ink = |rules: Vec<(usize, &str)>| rules.iter().any(|(_, s)| s.contains("--hg-ink"));
    assert!(ink(rules(svg, ".head.same")));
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

/// The rules of the style of `svg` that end a selector with `class`, each
/// with the number of classes in the selector.
fn rules<'a>(svg: &'a str, class: &str) -> Vec<(usize, &'a str)> {
    let css = svg.split("<style>").nth(1).unwrap();
    let css = css.split("</style>").next().unwrap();
    css.lines()
        .filter_map(|line| line.trim_end_matches('}').split_once('{'))
        .flat_map(|(selectors, style)| selectors.split(',').map(move |s| (s, style)))
        .filter(|(selector, _)| selector.ends_with(class))
        .map(|(selector, style)| (selector.matches('.').count(), style))
        .collect()
}

// A browser takes the rule with the most classes, whatever their order.
#[test]
fn a_removed_guess_or_reply_is_dotted() {
    let story = |more: &str| format!("story s {{\na -> b: ask\n{more}}}\nshow sequence\n");
    let guess = drawn("a -> b\nb -> c ?\n", "a -> b\n").remove(0).svg;
    let reply = drawn(&story("b -> a: answer\n"), &story("")).remove(0).svg;
    for (svg, look) in [(guess, ".link.guess"), (reply, ".link.reply")] {
        let class = look[1..].replace('.', " ");
        assert!(svg.contains(&format!("class=\"{class} removed\"")));
        let dots = rules(&svg, ".link.removed");
        let (strength, _) = dots.iter().find(|(_, s)| s.contains("1 4")).unwrap();
        let dashes = rules(&svg, look);
        assert_ne!(dashes.len(), 0, "{look}");
        assert!(dashes.iter().all(|(other, _)| other < strength), "{look}");
    }
}

#[test]
fn an_added_link_keeps_the_width_of_its_number() {
    let before = "a { owner: One }\nb { owner: Two }\nc { owner: One }\n";
    let after = format!("{before}a -> b\nc -> b\nshow seams\n");
    let svg = drawn(before, &after).remove(0).svg;
    assert!(svg.contains("stroke-width=\"6\""), "{svg}");
    let widths = |class: &str| {
        let rules = rules(&svg, class);
        rules
            .iter()
            .filter(|(_, s)| s.contains("stroke-width"))
            .count()
    };
    assert_eq!([widths(".link.added"), widths(".thing.added")], [0, 1]);
}

#[test]
fn another_order_of_facts_labels_or_lines_changes_nothing() {
    let before = "A -> B: x\nA -> B: y\nA { owner: X, tier: 1 }\n";
    let after = "A { tier: 1, owner: X }\nA -> B: y\nA -> B: x\n";
    let plain = pictures(after, "t", &Theme::plain()).unwrap().remove(0);
    assert_eq!(drawn(before, after)[0].svg, plain.svg);
}

fn plain(source: &str) -> Scene {
    pictures(source, "t", &Theme::plain())
        .unwrap()
        .remove(0)
        .scene
}

/// The names of the boxes of things.
fn boxes(scene: &Scene) -> Vec<&str> {
    let things = scene.shapes.iter().filter(|s| s.role == Role::Thing);
    things.map(|s| s.of[0].as_str()).collect()
}

// The new link makes the fresh picture another one.
#[test]
fn most_things_stay_where_the_earlier_picture_has_them() {
    let before = include_str!("edits/checkout/v2.horse");
    let after = include_str!("edits/checkout/v3.horse");
    let (was, now, fresh) = (plain(before), scene(before, after), plain(after));
    let names = boxes(&was);
    let stay = |scene: &Scene| {
        let same = |name: &&&str| {
            let at = |scene| shape(scene, Role::Thing, &[**name]).rect;
            let (a, b) = (at(&was), at(scene));
            (a.x - b.x).abs() + (a.y - b.y).abs() < 0.01
        };
        names.iter().filter(same).count()
    };
    println!("{} and {} of {}", stay(&now), stay(&fresh), names.len());
    assert!(stay(&now) * 2 > names.len(), "{}", stay(&now));
    assert!(stay(&fresh) * 2 < names.len(), "{}", stay(&fresh));
}

// The picture of v3 folds the group `actions` to keep the budget. The new
// thing is in `integration-tests`, which a fresh picture of v4 folds.
#[test]
fn a_fold_of_the_earlier_picture_stays_and_hides_no_change() {
    let before = include_str!("edits/drizzle/v3.horse");
    let after = include_str!("edits/drizzle/v4.horse");
    let (was, now) = (plain(before), scene(before, after));
    assert!(
        with(&now, Change::Added)
            .iter()
            .any(|s| s.starts_with("thing "))
    );
    let (was, now) = (boxes(&was), boxes(&now));
    let gone: Vec<&&str> = was.iter().filter(|name| !now.contains(name)).collect();
    assert_eq!(gone, [&""; 0]);
    assert_eq!(now.len(), was.len() + 1);
}

// The budget folds the group of 70 things, and the change is inside it.
#[test]
fn a_folded_group_with_a_change_inside_opens() {
    let parts: Vec<String> = (0..70).map(|n| format!("p{n}")).collect();
    let before = format!("x -> p0\nG {{ {} }}\n", parts.join(", "));
    let after = format!("{before}p1 -> p2\n");
    assert_eq!(boxes(&plain(&before)).len(), 2);
    assert_eq!(
        with(&scene(&before, &after), Change::Added),
        ["link p1 -> p2"]
    );
}

#[test]
fn a_mark_reads_only_what_the_show_line_selects() {
    let before = "G { owner: X }\nG { a }\nz { owner: X }\na -> z\n";
    let after = format!("{before}G -> z\nshow flow where owner is X\n");
    assert_eq!(with(&scene(before, &after), Change::Added), ["link G -> z"]);
}

#[test]
fn a_new_loop_on_a_folded_group_is_marked() {
    let before = "G { a, b }\na -> b\nx -> a\n";
    let after = format!("{before}G -> G\nshow rings from x\n");
    let scene = scene(before, &after);
    let found = scene
        .shapes
        .iter()
        .any(|s| s.role == Role::Link && s.of == ["G", "G"]);
    let expected: &[&str] = if found { &["link G -> G"] } else { &[] };
    assert_eq!(with(&scene, Change::Added), expected);
    let after = after.replace("rings from x", "flow at depth 1");
    assert_eq!(
        with(&self::scene(before, &after), Change::Added),
        ["link G -> G"]
    );
}

#[test]
fn a_lane_with_the_name_of_a_new_thing_is_not_marked() {
    let story = |more: &str| {
        let steps = format!("story s {{\na -> b: go\n{more}}}\nshow lanes of s\n");
        format!("b {{ owner: c }}\na {{ owner: d }}\n{steps}")
    };
    // The new thing can also have its own name as its owner.
    for facts in ["", "c { owner: c }\n"] {
        let after = format!("{facts}{}", story("b -> c: new\n"));
        let scene = scene(&story(""), &after);
        let labels = scene.shapes.iter().filter(|s| s.role == Role::Label);
        let marks: Vec<Option<Change>> =
            labels.filter(|s| s.text == "c").map(|s| s.change).collect();
        // The lane, then the box of the thing.
        assert_eq!(marks, [None, Some(Change::Added)], "{facts}");
    }
}

// The merged model has no rule unless it takes them from the later file.
#[test]
fn a_matrix_of_a_diff_has_the_rules_of_the_later_file() {
    let before = "a -> b\nc -x d\nshow matrix\n";
    let after = "a -> b\na -x c\nc -x d\nd -> e\nshow matrix\n";
    let crosses: Vec<String> = (scene(before, after).shapes.iter())
        .filter(|s| s.role == Role::Rule)
        .map(|s| s.of.join(" "))
        .collect();
    assert_eq!(crosses, ["a c", "c d"]);
}

#[test]
fn a_change_below_the_depth_is_in_the_read_back() {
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

#[test]
fn a_weight_picture_marks_the_boxes_that_one_version_states() {
    let before = "a { size: 2 }\nb { size: 1 }\nc { size: 1 }\nshow weight\n";
    let after = "a { size: 4 }\nb { size: 1 }\nd { size: 1 }\nshow weight\n";
    let pictures = drawn(before, after);
    let scene = &pictures[0].scene;
    assert_eq!(with(scene, Change::Added), ["thing d"]);
    assert_eq!(with(scene, Change::Removed), ["thing c"]);
    assert_eq!(overlaps(scene), []);
    assert!(
        pictures[0].svg.contains("thing removed size-1"),
        "{}",
        pictures[0].svg
    );
    let text = describe(scene).text();
    assert!(text.contains("total 7 with what was removed."), "{text}");
    assert!(text.contains("c 1 (14%, removed)"), "{text}");
    assert!(
        text.contains("Added: d.\nRemoved: c.\nChanged: a."),
        "{text}"
    );
}

#[test]
fn a_folded_group_of_a_weight_diff_sums_what_it_holds_now() {
    let before = "G {\n  a { size: 2 }\n  b { size: 5 }\n}\nshow weight at depth 1\n";
    let after = "G {\n  a { size: 2 }\n}\nz { size: 1 }\nshow weight at depth 1\n";
    let scene = scene(before, after);
    let text = describe(&scene).text();
    assert!(text.contains("G 2 ("), "{text}");
}

/// The number of each box of the one weight picture, by name.
fn weights(before: &str, after: &str) -> Vec<(String, String)> {
    let read = describe(&scene(before, after)).weight.expect("a weight");
    let mut boxes: Vec<(String, String)> = (read.boxes.into_iter())
        .map(|read| (read.name, read.value))
        .collect();
    boxes.sort();
    boxes
}

fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter()
        .map(|&(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

#[test]
fn a_removed_group_stays_as_a_removed_box_when_folded() {
    let before = "G {\n  a { size: 2 }\n}\nz { size: 1 }\nshow weight at depth 1\n";
    let after = "z { size: 1 }\nshow weight at depth 1\n";
    assert_eq!(weights(before, after), pairs(&[("G", "2"), ("z", "1")]));
    assert_eq!(with(&scene(before, after), Change::Removed), ["thing G"]);
}

#[test]
fn a_group_that_is_a_thing_now_shows_its_later_number() {
    let before = "G {\n  a { size: 5 }\n}\nz { size: 1 }\n";
    let after = "G { size: 3 }\nz { size: 1 }\n";
    for show in ["show weight\n", "show weight at depth 1\n"] {
        let found = weights(&format!("{before}{show}"), &format!("{after}{show}"));
        assert_eq!(found, pairs(&[("G", "3"), ("z", "1")]), "{show}");
    }
    // A `where` clause that keeps the group, with its removed part or not.
    for part in ["a { size: 5, owner: x }", "a { size: 5 }"] {
        let show = "show weight where owner is x\n";
        let before = format!("G {{ owner: x\n  {part}\n}}\n{show}");
        let after = format!("G {{ owner: x, size: 3 }}\n{show}");
        assert_eq!(weights(&before, &after), pairs(&[("G", "3")]), "{part}");
    }
}

/// BUG-293: `H` becomes a group, and the new bend of the link that passes it
/// took the mean place of its neighbours, on the far side of the group from
/// the start of the link.
#[test]
fn a_link_of_a_kept_picture_passes_no_new_group() {
    let before =
        "H -> a\nK { c, c }\nH { owner: Two }\nc -> K: l0\nc { tier: t1 }\n\"x & <y>\" -> c\n";
    let after = "H { e, a }\na -> K\nshow flow at depth 2\n";
    assert_eq!(overlaps(&scene(before, after)), []);
}
