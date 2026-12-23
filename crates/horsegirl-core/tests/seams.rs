//! LENS-83, the seams lens: the example draws with no overlap, `describe`
//! reads it back, too few owners give a diagnostic that names what is
//! missing, and the reference lists the lens with its dials (ADR-279).
//!
//! `checkout.seams.json` holds the scene of the example. To accept a change,
//! run:
//!
//! ```sh
//! HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test seams
//! ```
//!
//! Read the diff before you commit it.

use std::fmt::Write as _;

use horsegirl_core::check::check;
use horsegirl_core::describe::{Seam, describe};
use horsegirl_core::diagnostic::{Confidence, Diagnostic};
use horsegirl_core::lens::{self, Channel, Field, Need, SEAMS, Solver};
use horsegirl_core::model::lower;
use horsegirl_core::overlap::overlaps;
use horsegirl_core::picture::{self, pictures};
use horsegirl_core::scene::{Role, Scene, Shape};
use horsegirl_core::suggest::{State, suggest};
use horsegirl_core::syntax::parse;
use horsegirl_core::theme::Theme;

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const SCENE: &str = include_str!("checkout.seams.json");
const REFERENCE: &str = include_str!("../../../docs/lenses.md");

/// The reference file with the line of the example of LENS-83.
fn example() -> String {
    CHECKOUT.replace("show flow", "show seams by owner")
}

/// The one picture of `source`.
fn drawn(source: &str) -> Scene {
    let theme = Theme::plain();
    let mut found = pictures(source, "seams", &theme).expect("seams is drawn");
    assert_eq!(found.len(), 1);
    found.remove(0).scene
}

/// The whole number of the fact `key` of `shape`.
fn count(shape: &Shape, key: &str) -> usize {
    let fact = shape.facts.iter().find(|fact| fact.key == key);
    fact.and_then(|fact| fact.value.parse().ok())
        .unwrap_or_else(|| panic!("{:?} has a count of {key}", shape.of))
}

/// Each box, with the number of its things.
fn boxes(scene: &Scene) -> Vec<(&str, usize)> {
    let boxes = scene.shapes.iter().filter(|s| s.role == Role::Thing);
    boxes
        .map(|s| (s.of[0].as_str(), count(s, lens::THINGS)))
        .collect()
}

/// Each line, with the number of its links.
fn lines(scene: &Scene) -> Vec<(&str, &str, usize)> {
    let lines = scene.shapes.iter().filter(|s| s.role == Role::Link);
    lines
        .map(|s| (s.of[0].as_str(), s.of[1].as_str(), count(s, lens::LINKS)))
        .collect()
}

fn shape<'a>(scene: &'a Scene, role: Role, of: &[&str]) -> &'a Shape {
    let found = scene.shapes.iter().find(|s| s.role == role && s.of == of);
    found.unwrap_or_else(|| panic!("{of:?} is drawn"))
}

fn codes(diagnostics: &[Diagnostic]) -> Vec<&str> {
    diagnostics.iter().map(|d| d.code).collect()
}

/// `source` with the edits of the fix of `diagnostic`.
fn fixed(source: &str, diagnostic: &Diagnostic) -> String {
    let fix = diagnostic.fix.as_ref().expect("a fix");
    let mut text = source.to_owned();
    for edit in fix.edits.iter().rev() {
        text.replace_range(edit.span.clone(), &edit.text);
    }
    text
}

fn seam(from: &str, to: &str, links: usize) -> Seam {
    Seam {
        from: from.to_owned(),
        to: to.to_owned(),
        links,
    }
}

// Criterion 1: the example draws with no overlap.
#[test]
fn the_example_draws_a_box_for_each_owner_with_no_overlap() {
    let source = example();
    assert!(check(&source).is_empty(), "{:?}", check(&source));
    let scene = drawn(&source);
    assert_eq!(overlaps(&scene), []);
    assert_eq!(scene.by.as_deref(), Some("owner"));
    assert_eq!(scene.thickness.as_deref(), Some(lens::LINKS));
    assert_eq!(scene.focus, None);
    // `Services` is a group with no link of its own, so it is not drawn,
    // and no box of no owner is needed.
    assert_eq!(
        boxes(&scene),
        [
            ("Apps", 2),
            ("Platform", 3),
            ("Commerce", 2),
            ("Growth", 1),
            ("External", 1)
        ]
    );
    assert!(!scene.shapes.iter().any(|s| s.role == Role::Group));
    // `Orders -> Payments` is inside Commerce, so it is no seam. The story
    // states `API gateway -> Orders`, which adds to Platform -> Commerce.
    assert_eq!(
        lines(&scene),
        [
            ("Apps", "Platform", 2),
            ("Platform", "Commerce", 2),
            ("Commerce", "Platform", 1),
            ("Commerce", "Growth", 1),
            ("Growth", "Platform", 1),
            ("Platform", "External", 1)
        ]
    );
    // The label of a line is its number of links.
    let label = shape(&scene, Role::Label, &["Apps", "Platform"]);
    assert_eq!(label.text, "2");
}

#[test]
fn a_box_is_larger_for_more_things() {
    let scene = drawn(&example());
    let area = |name: &str| {
        let r = shape(&scene, Role::Thing, &[name]).rect;
        r.width * r.height
    };
    assert!(area("Platform") > area("Apps"), "3 things against 2");
    assert!(area("Commerce") > area("Growth"), "2 things against 1");
    // A box of one thing is a plain box: as high as the box of a flow.
    let growth = shape(&scene, Role::Thing, &["Growth"]).rect;
    assert!((growth.height - lens::BOX_HEIGHT).abs() < 1e-9);
    let platform = shape(&scene, Role::Thing, &["Platform"]).rect;
    assert!((platform.height - lens::BOX_HEIGHT * 3_f64.sqrt()).abs() < 1e-9);
}

#[test]
fn a_line_is_as_thick_as_its_links_through_the_thickness_of_the_scene() {
    let theme = Theme::plain();
    let svg = &pictures(&example(), "seams", &theme).unwrap()[0].svg;
    // The lines of 2 links are the thickest, and a line of 1 link is half.
    assert_eq!(svg.matches("stroke-width=\"6\"").count(), 2, "{svg}");
    assert_eq!(svg.matches("stroke-width=\"3\"").count(), 4, "{svg}");
    let mut many = String::new();
    for n in 0..9 {
        writeln!(
            many,
            "A{n} -> B{n}\nA{n} {{ owner: X }}\nB{n} {{ owner: Y }}"
        )
        .expect("a String takes any write");
    }
    many.push_str("C -> D\nC { owner: X }\nD { owner: Z }\n");
    let picture = &pictures(&format!("{many}show seams\n"), "seams", &theme).unwrap()[0];
    assert_eq!(lines(&picture.scene), [("X", "Y", 9), ("X", "Z", 1)]);
    assert!(
        picture.svg.contains("stroke-width=\"6\""),
        "{}",
        picture.svg
    );
    assert!(
        picture.svg.contains("stroke-width=\"1\""),
        "{}",
        picture.svg
    );
    // A picture of every other lens binds no thickness and draws no line
    // wider than the style.
    for show in ["show flow", "show rings from Payments"] {
        let other = &pictures(&CHECKOUT.replace("show flow", show), "x", &theme).unwrap()[0];
        assert!(!other.svg.contains("stroke-width"), "{show}");
        assert_eq!(other.scene.thickness, None, "{show}");
    }
}

#[test]
fn the_scene_of_the_example_is_the_same_on_every_run_and_target() {
    let json = drawn(&example()).to_json();
    assert_eq!(json, drawn(&example()).to_json());
    if std::env::var_os("HORSEGIRL_BLESS").is_some() {
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/checkout.seams.json"),
            &json,
        )
        .unwrap();
        return;
    }
    assert_eq!(json, SCENE, "run with HORSEGIRL_BLESS=1 to accept");
}

/// Benchmark task 099: the team owns the ward, which holds the nurse station
/// and the monitor, and the ward has no link of its own.
const HOSPITAL: &str = "Ward { Nurse station, Bedside monitor }\nWard { owner: Nursing }\n\
                        Records { owner: IT }\n\
                        Bedside monitor -> Nurse station: alarm\n\
                        Nurse station -> Records: write\nshow seams by owner\n";

#[test]
fn a_group_with_no_link_is_not_drawn_and_its_parts_take_its_owner() {
    assert_eq!(codes(&check(HOSPITAL)), [""; 0]);
    let scene = drawn(HOSPITAL);
    assert_eq!(boxes(&scene), [("Nursing", 2), ("IT", 1)]);
    assert_eq!(lines(&scene), [("Nursing", "IT", 1)]);
}

#[test]
fn a_group_states_no_other_key_for_its_parts() {
    let source = HOSPITAL
        .replace("owner:", "team:")
        .replace("by owner", "by team");
    let found = check(&source);
    assert_eq!(codes(&found), ["E0309"]);
    assert_eq!(&source[found[0].span.clone()], "team");
    let message = &found[0].message;
    assert!(
        message.contains("state only one value of `team`, `IT`"),
        "{message}"
    );
    assert!(
        message.contains("These things state none: `Nurse station`, `Bedside monitor`."),
        "{message}"
    );
    assert!(
        message.contains("The group `Ward` states `team` and has no link of its own"),
        "{message}"
    );
    // The example copies the value of the group, which the picture lacks.
    assert!(
        message.contains("`Nurse station { team: Nursing }`"),
        "{message}"
    );
}

#[test]
fn a_group_with_a_link_of_its_own_is_a_box_of_its_owner_with_its_parts() {
    let source = HOSPITAL.replace("show seams", "Ward -> Records: audit\nshow seams");
    assert_eq!(codes(&check(&source)), [""; 0]);
    let scene = drawn(&source);
    assert_eq!(boxes(&scene), [("Nursing", 3), ("IT", 1)]);
    assert_eq!(lines(&scene), [("Nursing", "IT", 2)]);
    assert_eq!(overlaps(&scene), []);
}

#[test]
fn links_both_ways_draw_two_lines_and_a_guess_only_when_each_link_is_one() {
    let source = "A -> B\nB -> A ?\nC -> B ?\nA, C { owner: X }\nB { owner: Y }\nshow seams\n";
    let scene = drawn(source);
    assert_eq!(lines(&scene), [("X", "Y", 2), ("Y", "X", 1)]);
    assert!(!shape(&scene, Role::Link, &["X", "Y"]).guess);
    assert!(shape(&scene, Role::Link, &["Y", "X"]).guess);
    assert_eq!(overlaps(&scene), []);
}

#[test]
fn by_takes_any_key_and_a_value_named_no_owner_keeps_apart() {
    let source = "A -> B\nB -> C\nA { team: Red }\nB { team: \"no team\" }\nshow seams by team\n";
    assert_eq!(codes(&check(source)), [""; 0]);
    let scene = drawn(source);
    assert_eq!(scene.by.as_deref(), Some("team"));
    assert_eq!(
        boxes(&scene),
        [("Red", 1), ("no team", 1), ("no team stated", 1)]
    );
}

#[test]
fn a_where_clause_changes_no_owner() {
    // `where` drops the group, and its parts keep the owner that they took.
    let source = "G { A, B }\nG { owner: X }\nA, B, C, D { tier: web }\n\
                  C { owner: Y }\nD { owner: Z }\nG -> C\nA -> B\nB -> C\nC -> D\n\
                  show seams where tier is web\n";
    assert_eq!(codes(&check(source)), [""; 0]);
    let scene = drawn(source);
    assert_eq!(boxes(&scene), [("X", 2), ("Y", 1), ("Z", 1)]);
    assert_eq!(lines(&scene), [("X", "Y", 1), ("Y", "Z", 1)]);
    // Without the clause the group has a link and is in the box too.
    let all = drawn(&source.replace(" where tier is web", ""));
    assert_eq!(boxes(&all), [("X", 3), ("Y", 1), ("Z", 1)]);
}

#[test]
fn a_where_clause_that_leaves_one_owner_gets_the_error_on_the_clause() {
    let source = example().replace("by owner", "by owner where owner is Platform");
    let found = check(&source);
    assert_eq!(codes(&found), ["E0309"]);
    let error = &found[0];
    assert_eq!(&source[error.span.clone()], "where owner is Platform");
    assert!(
        error
            .message
            .contains("they state only the value `Platform` of `owner`"),
        "{}",
        error.message
    );
    assert!(
        error.message.contains(
            "Without the clause the picture has `Apps`, `Platform`, `Commerce`, `Growth`, `External`."
        ),
        "{}",
        error.message
    );
    assert!(error.fix.is_none());
}

// Criterion 2: `describe` reads the picture back as text.
#[test]
fn describe_reads_each_owner_and_each_seam_back() {
    let read = describe(&drawn(&example()));
    let seams = read.seams.as_ref().expect("a seams picture");
    assert_eq!(seams.by, "owner");
    assert_eq!(
        seams.seams,
        [
            seam("Apps", "Platform", 2),
            seam("Platform", "Commerce", 2),
            seam("Commerce", "Growth", 1),
            seam("Commerce", "Platform", 1),
            seam("Growth", "Platform", 1),
            seam("Platform", "External", 1),
        ]
    );
    let text = read.text();
    let (head, tail) = text.split_once("Drawn size: ").unwrap();
    assert_eq!(
        head,
        "Seams by owner: 5 boxes, 6 seams, 8 crossing links.\n\
         Boxes: Apps (2 things), Commerce (2 things), External (1 thing), \
         Growth (1 thing), Platform (3 things).\n\
         Seams: Apps -> Platform (2 links), Platform -> Commerce (2 links), \
         Commerce -> Growth (1 link), Commerce -> Platform (1 link), \
         Growth -> Platform (1 link), Platform -> External (1 link).\n"
    );
    assert!(
        tail.ends_with(" pixels.\n0 overlaps and 0 crossings."),
        "{text}"
    );
    let json = read.to_json();
    assert!(
        json.ends_with(
            r#","seams":{"by":"owner","owners":[{"name":"Apps","things":2},{"name":"Commerce","things":2},{"name":"External","things":1},{"name":"Growth","things":1},{"name":"Platform","things":3}],"seams":[{"from":"Apps","to":"Platform","links":2},{"from":"Platform","to":"Commerce","links":2},{"from":"Commerce","to":"Growth","links":1},{"from":"Commerce","to":"Platform","links":1},{"from":"Growth","to":"Platform","links":1},{"from":"Platform","to":"External","links":1}]}}"#
        ),
        "{json}"
    );
}

#[test]
fn a_picture_with_no_seam_says_so() {
    let source = "A -> B\nC -> D\nA, B { owner: X }\nC, D { owner: Y }\nshow seams\n";
    assert_eq!(codes(&check(source)), [""; 0]);
    let text = describe(&drawn(source)).text();
    assert!(
        text.starts_with(
            "Seams by owner: 2 boxes, 0 seams, 0 crossing links.\nBoxes: X (2 things), Y (2 things).\nSeams: none.\n"
        ),
        "{text}"
    );
}

#[test]
fn every_other_lens_reads_back_with_no_seams() {
    let read = describe(&drawn(CHECKOUT));
    assert_eq!(read.seams, None);
    assert!(!read.to_json().contains("seams"));
    assert!(!drawn(CHECKOUT).to_json().contains("\"by\""));
}

// Criterion 3: missing facts produce a diagnostic that names them.
#[test]
fn a_file_with_no_owner_names_the_things_and_the_fact_to_add() {
    let source = "Orders -> Payments\nPayments -> Bank\nshow seams by owner\n";
    let found = check(source);
    assert_eq!(codes(&found), ["E0309"]);
    let error = &found[0];
    assert_eq!(&source[error.span.clone()], "owner");
    assert!(
        error.message.contains("state no value of `owner`"),
        "{}",
        error.message
    );
    assert!(
        error
            .message
            .contains("These things state none: `Orders`, `Payments`, `Bank`."),
        "{}",
        error.message
    );
    assert!(
        error.message.contains("`Orders { owner: Team }`"),
        "{}",
        error.message
    );
    assert!(error.fix.is_none());
    // A line with no `by` points at the lens.
    let bare = "A -> B\nshow seams\n";
    let found = check(bare);
    assert_eq!(codes(&found), ["E0309"]);
    assert_eq!(&bare[found[0].span.clone()], "seams");
}

#[test]
fn one_value_on_every_thing_asks_for_a_second() {
    let source = "Orders -> Payments\nOrders { owner: Commerce }\nshow seams\n";
    let found = check(source);
    assert_eq!(codes(&found), ["E0309"]);
    let message = &found[0].message;
    assert!(
        message.contains("state only one value of `owner`, `Commerce`"),
        "{message}"
    );
    assert!(
        message.contains("a thing with none goes in the box `no owner`, which does not count"),
        "{message}"
    );
    assert!(
        message.contains("These things state none: `Payments`."),
        "{message}"
    );
    assert!(message.contains("`Payments { owner: Team }`"), "{message}");
    // Two things of one owner are still one value.
    let one = "Orders -> Payments\nOrders, Payments { owner: Commerce }\nshow seams\n";
    let found = check(one);
    assert_eq!(codes(&found), ["E0309"]);
    assert!(
        !found[0].message.contains("These things state none"),
        "{}",
        found[0].message
    );
}

#[test]
fn a_key_near_a_key_of_the_file_gets_a_suggested_fix() {
    let source = CHECKOUT.replace("show flow", "show seams by ownr");
    let found = check(&source);
    assert_eq!(codes(&found), ["E0309"]);
    let error = &found[0];
    assert_eq!(&source[error.span.clone()], "ownr");
    assert!(
        error
            .message
            .contains("The closest key of this file is `owner`."),
        "{}",
        error.message
    );
    assert_eq!(
        error.fix.as_ref().unwrap().confidence,
        Confidence::Suggested
    );
    assert_eq!(fixed(&source, error), example());
    // A key far from every key lists the keys, and gets no fix.
    let far = check(&CHECKOUT.replace("show flow", "show seams by department"));
    assert_eq!(codes(&far), ["E0309"]);
    assert!(
        far[0]
            .message
            .contains("The keys of this file are: `owner`."),
        "{}",
        far[0].message
    );
    assert!(far[0].fix.is_none());
}

#[test]
fn a_value_after_of_gets_by_and_its_key() {
    for word in ["of", "from", "by"] {
        let source = CHECKOUT.replace("show flow", &format!("show seams {word} Commerce"));
        let found = check(&source);
        assert_eq!(codes(&found), ["E0309"], "{word}");
        let error = &found[0];
        assert_eq!(&source[error.span.clone()], "Commerce");
        assert!(
            error
                .message
                .contains("`Commerce` is a value of the key `owner`"),
            "{}",
            error.message
        );
        let fix = error.fix.as_ref().unwrap();
        assert_eq!(fix.confidence, Confidence::Suggested);
        assert_eq!(fixed(&source, error), example(), "{word}");
    }
}

#[test]
fn a_thing_after_from_points_to_rings() {
    let source = CHECKOUT.replace("show flow", "show seams from Payments");
    let found = check(&source);
    assert_eq!(codes(&found), ["E0309"]);
    let error = &found[0];
    assert!(
        error
            .message
            .contains("`Payments` is a thing, and `show seams` takes a key"),
        "{}",
        error.message
    );
    assert!(
        error.message.contains("write `show rings from Payments`"),
        "{}",
        error.message
    );
    let rings = CHECKOUT.replace("show flow", "show rings from Payments");
    assert_eq!(fixed(&source, error), rings);
    assert_eq!(codes(&check(&rings)), [""; 0]);
    // The fix covers the quotes of a name in quotes, and writes the name
    // as `from` reads it.
    let quoted = CHECKOUT.replace("show flow", "show seams of \"API gateway\"");
    let found = check(&quoted);
    assert_eq!(codes(&found), ["E0309"]);
    assert_eq!(
        fixed(&quoted, &found[0]),
        CHECKOUT.replace("show flow", "show rings from API gateway")
    );
}

#[test]
fn a_fix_of_the_clause_keeps_the_clauses_before_it() {
    let base = "A -> B\nA { owner: X }\nB { owner: Y }\nA, B { tier: web }\n";
    for (line, after) in [
        (
            "show seams where tier is web from A",
            "show rings where tier is web from A",
        ),
        (
            "show seams at depth 1 from A",
            "show rings at depth 1 from A",
        ),
        (
            "show seams at depth 1 of Y",
            "show seams at depth 1 by owner",
        ),
        (
            "show seams where tier is web of Y",
            "show seams where tier is web by owner",
        ),
    ] {
        let source = format!("{base}{line}\n");
        let found = check(&source);
        let error = found.iter().find(|d| d.code == "E0309").expect(line);
        let text = fixed(&source, error);
        assert_eq!(text, format!("{base}{after}\n"), "{line}");
        assert_eq!(codes(&check(&text)), [""; 0], "{line}");
    }
    // A clause that already reads `from A` is not edited.
    let source = format!("{base}show seams at depth 1 from A\n");
    let fix = check(&source)[0].fix.clone().unwrap();
    assert_eq!(fix.description, "Replace `seams` with `rings`.");
    assert_eq!(fix.edits.len(), 1);
    let source = format!("{base}show seams at depth 1 of A\n");
    let found = check(&source);
    let fix = found[0].fix.clone().unwrap();
    assert_eq!(
        fix.description,
        "Replace `seams` with `rings`, and `of A` with `from A`."
    );
    assert_eq!(
        fixed(&source, &found[0]),
        format!("{base}show rings at depth 1 from A\n")
    );
}

#[test]
fn a_line_with_no_by_in_a_file_of_one_key_gets_by_that_key() {
    let source = "A -> B\nA { team: Red }\nB { team: Blue }\nshow seams\n";
    let found = check(source);
    assert_eq!(codes(&found), ["E0309"]);
    let error = &found[0];
    assert_eq!(&source[error.span.clone()], "seams");
    assert!(
        error.message.contains("write `show seams by team`"),
        "{}",
        error.message
    );
    let fixed = fixed(source, error);
    assert_eq!(fixed, source.replace("show seams", "show seams by team"));
    assert_eq!(codes(&check(&fixed)), [""; 0]);
    // With two keys the line gets the list of things instead.
    let two = "A -> B\nA { team: Red, tier: web }\nB { team: Blue }\nshow seams\n";
    assert!(check(two)[0].fix.is_none());
}

#[test]
fn a_link_to_a_part_is_drawn_only_across_owners_and_warned_otherwise() {
    // G and A state different owners: the seams picture draws G -> A.
    let crossing = "G { A }\nG -> A\nG { owner: X }\nA { owner: Y }\nshow seams\n";
    assert_eq!(codes(&check(crossing)), [""; 0]);
    assert_eq!(lines(&drawn(crossing)), [("X", "Y", 1)]);
    // G states no owner and A states one, so G -> A is a seam.
    let unowned = "G { A }\nG -> A\nA -> B\nA { owner: X }\nB { owner: Y }\nshow seams\n";
    assert_eq!(codes(&check(unowned)), [""; 0]);
    assert_eq!(
        lines(&drawn(unowned)),
        [("no owner", "X", 1), ("X", "Y", 1)]
    );
    // A takes the owner of G, so the link is inside one box.
    let taken = "G { A }\nG -> A\nA -> B\nG { owner: X }\nB { owner: Y }\nshow seams\n";
    assert_eq!(codes(&check(taken)), ["W0110"]);
    assert_eq!(lines(&drawn(taken)), [("X", "Y", 1)]);
    // G and A state one owner, so the link is inside one box and no picture
    // draws it.
    let inside = "G { A }\nG -> A\nA -> B\nG, A { owner: X }\nB { owner: Y }\nshow seams\n";
    assert_eq!(codes(&check(inside)), ["W0110"]);
    assert_eq!(lines(&drawn(inside)), [("X", "Y", 1)]);
}

#[test]
fn of_and_from_name_the_key_as_by_does() {
    for word in ["of", "from"] {
        let source = example().replace("seams by", &format!("seams {word}"));
        assert!(check(&source).is_empty(), "{word}");
        assert_eq!(drawn(&source).by.as_deref(), Some("owner"));
    }
}

#[test]
fn seams_does_not_draw_as_text() {
    let error =
        picture::texts(&example(), horsegirl_core::terminal::Options::default()).unwrap_err();
    assert_eq!(error.code, "E0302");
    assert!(error.message.contains("as SVG only"), "{}", error.message);
}

// Criterion 4: the lens is in the language reference with its dials.
#[test]
fn the_seams_lens_is_declared_as_dials_and_listed_in_the_reference() {
    assert_eq!(SEAMS.solver, Solver::Radial);
    assert_eq!(SEAMS.field(Channel::Thing), Some(Field::Fact("owner")));
    let dials: Vec<String> = SEAMS.dials.iter().map(ToString::to_string).collect();
    assert_eq!(
        dials,
        [
            "thing: owner",
            "size: things owned",
            "thickness: crossing links"
        ]
    );
    assert_eq!(SEAMS.needs, [Need::Owner]);
    assert_eq!(lens::find("seams"), Some(&SEAMS));
    assert!(!SEAMS.draws_cells());
    assert!(REFERENCE.contains(
        "| `seams` | Where owners depend on each other. | `thing: owner`, `size: things owned`, `thickness: crossing links` | owner | radial |"
    ));
    assert!(REFERENCE.contains(
        "## seams\n\nDials: `thing: owner`, `size: things owned`, `thickness: crossing links`."
    ));
    assert!(REFERENCE.contains("show seams by owner\n```"));
    assert!(horsegirl_core::SPEC.contains("seams by owner"));
}

#[test]
fn suggest_lists_seams_as_drawn_or_names_the_owner_it_needs() {
    let found = suggest(&lower(&parse(CHECKOUT).tree));
    let seams = found.iter().find(|s| s.lens == "seams").unwrap();
    assert_eq!(seams.state, State::Drawn);
    assert_eq!(seams.question, "Where owners depend on each other.");
    let bare = suggest(&lower(&parse("A -> B\n").tree));
    let seams = bare.iter().find(|s| s.lens == "seams").unwrap();
    assert_eq!(seams.state, State::Missing(vec![Need::Owner]));
    assert!(seams.text().contains("needs two values of `owner`"));
}

#[test]
fn a_dense_seams_picture_draws_with_no_overlap() {
    let source = "\
T0 { owner: O3 }
T1 { owner: O5 }
T4 { owner: O2 }
T5 { owner: O1 }
T7 { owner: O4 }
T8 { owner: O5 }
T9 { owner: O1 }
T11 { owner: O7 }
T9 -> T11
T0 -> T11
T6 -> T11
T2 -> T4
T8 -> T10
T11 -> T8
T10 -> T11
T9 -> T10
T9 -> T5
T7 -> T10
T9 -> T8
T6 -> T5
T5 -> T0 ?
T11 -> T6
T2 -> T11
T0 -> T11
G -> T0
T9 -> T7
show seams by owner
";
    let scene = drawn(source);
    let found: Vec<String> = overlaps(&scene)
        .iter()
        .map(|o| format!("{:?}: {}", o.kind, o.describe(&scene)))
        .collect();
    assert!(found.is_empty(), "{found:#?}");
}

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: usize) -> usize {
        usize::try_from(self.next() % limit as u64).unwrap()
    }
}

fn random_seams(random: &mut Random) -> String {
    let things = 2 + random.below(13);
    let owners = 2 + random.below(8);
    let links = 1 + random.below(30);
    let mut source = String::new();
    // Ensure at least two distinct owners so the file is a valid seams file.
    writeln!(source, "T0 {{ owner: O0 }}").unwrap();
    writeln!(source, "T1 {{ owner: O1 }}").unwrap();
    for i in 2..things {
        let pick = random.below(owners + 2);
        if pick < owners {
            writeln!(source, "T{i} {{ owner: O{pick} }}").unwrap();
        }
    }
    for _ in 0..links {
        let a = random.below(things);
        let b = random.below(things);
        let guess = if random.below(5) == 0 { " ?" } else { "" };
        writeln!(source, "T{a} -> T{b}{guess}").unwrap();
    }
    source.push_str("show seams by owner\n");
    source
}

#[test]
fn seeded_random_seams_files_draw_with_no_overlap() {
    let mut random = Random(0x0289_5eed);
    for round in 0..500 {
        let source = random_seams(&mut random);
        let scene = drawn(&source);
        let found: Vec<String> = overlaps(&scene)
            .iter()
            .map(|o| format!("{:?}: {}", o.kind, o.describe(&scene)))
            .collect();
        assert!(
            found.is_empty(),
            "round {round} had overlaps: {found:#?}\n{source}"
        );
    }
}

// The label is nearer to a box than the pad of the solver, and it lies on
// nothing. A picture with no overlap stays as it was before the solver looked
// for finer places.
#[test]
fn a_label_that_lies_on_nothing_keeps_its_place() {
    let scene = drawn(
        "\
T0 { owner: O0 }
T1 { owner: O1 }
T2 { owner: O7 }
T3 { owner: O4 }
T1 -> T2
show seams by owner
",
    );
    let label =
        (scene.shapes.iter()).find(|shape| shape.role == Role::Label && shape.of.len() == 2);
    let rect = label.expect("the seam has a label").rect;
    let centre = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    let near = |a: f64, b: f64| (a - b).abs() < 0.01;
    assert!(
        near(centre.0, 108.48) && near(centre.1, 44.49),
        "{centre:?}"
    );
}
