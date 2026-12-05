//! LENS-81, the rings lens: the example draws with no overlap, `describe`
//! reads it back, a missing or unknown focus gives a diagnostic that names
//! it, and the reference lists the lens with its dials (ADR-271).
//!
//! `checkout.rings.json` holds the scene of the example. To accept a change,
//! run:
//!
//! ```sh
//! HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test rings
//! ```
//!
//! Read the diff before you commit it.

use horsegirl_core::check::check;
use horsegirl_core::describe::describe;
use horsegirl_core::diagnostic::{Confidence, Diagnostic};
use horsegirl_core::lens::{self, Channel, Field, Need, RINGS, Solver};
use horsegirl_core::model::lower;
use horsegirl_core::overlap::overlaps;
use horsegirl_core::picture::{self, pictures};
use horsegirl_core::scene::{Point, Rect, Role, Scene};
use horsegirl_core::suggest::{State, suggest};
use horsegirl_core::syntax::parse;
use horsegirl_core::theme::Theme;

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const SCENE: &str = include_str!("checkout.rings.json");
const REFERENCE: &str = include_str!("../../../docs/lenses.md");

/// The reference file with the line of the example of LENS-81.
fn example() -> String {
    CHECKOUT.replace("show flow", "show rings from Payments")
}

/// The one picture of `source`.
fn drawn(source: &str) -> Scene {
    let theme = Theme::plain();
    let mut found = pictures(source, "rings", &theme).expect("rings is drawn");
    assert_eq!(found.len(), 1);
    found.remove(0).scene
}

fn things(scene: &Scene) -> Vec<&str> {
    let boxes = scene.shapes.iter().filter(|s| s.role == Role::Thing);
    boxes.map(|s| s.of[0].as_str()).collect()
}

fn centre_of(scene: &Scene, name: &str) -> Point {
    let shape = scene
        .shapes
        .iter()
        .find(|s| s.role == Role::Thing && s.of == [name]);
    let r: Rect = shape.unwrap_or_else(|| panic!("{name} is drawn")).rect;
    Point {
        x: r.x + r.width / 2.0,
        y: r.y + r.height / 2.0,
    }
}

fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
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

// Criterion 1: the example draws with no overlap.
#[test]
fn the_example_draws_around_payments_with_no_overlap() {
    let source = example();
    assert!(check(&source).is_empty(), "{:?}", check(&source));
    let scene = drawn(&source);
    assert_eq!(overlaps(&scene), []);
    assert_eq!(scene.focus.as_deref(), Some("Payments"));
    assert_eq!(scene.colour.as_deref(), Some("owner"));
    // Services has no link of its own, so no path reaches it.
    assert_eq!(
        things(&scene),
        [
            "Web app",
            "Mobile app",
            "API gateway",
            "Payments",
            "Postgres",
            "Orders",
            "Notify",
            "Events",
            "Email provider"
        ]
    );
    assert!(!scene.shapes.iter().any(|s| s.role == Role::Group));
    assert_eq!(
        scene.shapes.iter().filter(|s| s.role == Role::Link).count(),
        9
    );
    // Each ring is further out than the ring inside it.
    let centre = centre_of(&scene, "Payments");
    let radius = |name: &str| distance(centre_of(&scene, name), centre);
    assert!(radius("Payments") < 1e-9);
    let rings = [
        &["API gateway", "Orders", "Notify"][..],
        &["Web app", "Mobile app", "Postgres", "Events"][..],
        &["Email provider"][..],
    ];
    for pair in rings.windows(2) {
        for inner in pair[0] {
            for outer in pair[1] {
                assert!(radius(inner) < radius(outer), "{inner} and {outer}");
            }
        }
    }
    for ring in rings {
        for name in ring {
            assert!((radius(name) - radius(ring[0])).abs() < 1e-6, "{name}");
        }
    }
}

#[test]
fn the_scene_of_the_example_is_the_same_on_every_run_and_target() {
    let json = drawn(&example()).to_json();
    assert_eq!(json, drawn(&example()).to_json());
    if std::env::var_os("HORSEGIRL_BLESS").is_some() {
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/checkout.rings.json"),
            &json,
        )
        .unwrap();
        return;
    }
    assert_eq!(json, SCENE, "run with HORSEGIRL_BLESS=1 to accept");
}

#[test]
fn a_hop_counts_a_link_in_either_direction_and_an_unreached_thing_is_not_drawn() {
    let source = "A -> B\nC -> B\nD -> E\nA -x D\nshow rings from B\n";
    let scene = drawn(source);
    assert_eq!(things(&scene), ["A", "B", "C"]);
    let read = describe(&scene);
    let rings = read.rings.expect("a rings picture");
    assert_eq!(rings.focus, "B");
    assert_eq!(rings.hops, [vec!["B"], vec!["A", "C"]]);
}

#[test]
fn a_group_is_a_box_and_a_link_to_its_part_is_drawn_with_no_warning() {
    let source = "G { A }\nG -> A\nA -> B\nshow rings from B\n";
    assert_eq!(codes(&check(source)), [""; 0]);
    let scene = drawn(source);
    assert_eq!(things(&scene), ["G", "A", "B"]);
    assert_eq!(overlaps(&scene), []);
    // A flow leaves that link out, and says so.
    assert_eq!(
        codes(&check(&source.replace("rings from B", "flow"))),
        ["W0110"]
    );
}

// Criterion 2: `describe` reads the picture back as text.
#[test]
fn describe_reads_the_rings_back_from_the_focus_out() {
    let read = describe(&drawn(&example()));
    let text = read.text();
    let (head, tail) = text.split_once("Drawn size: ").unwrap();
    assert_eq!(
        head,
        "Rings from Payments: 9 things within 3 hops, 9 links.\n\
         1 hop: API gateway, Notify, Orders.\n\
         2 hops: Events, Mobile app, Postgres, Web app.\n\
         3 hops: Email provider.\n\
         8 handoffs: Web app -> API gateway (Apps to Platform), \
         Mobile app -> API gateway (Apps to Platform), \
         API gateway -> Payments (Platform to Commerce), \
         API gateway -> Orders (Platform to Commerce), \
         Orders -> Postgres (Commerce to Platform), \
         Payments -> Notify (Commerce to Growth), \
         Notify -> Events (Growth to Platform), \
         Events -> Email provider (Platform to External).\n"
    );
    assert!(
        tail.ends_with(" pixels.\n0 overlaps and 0 crossings."),
        "{text}"
    );
    assert!(
        read.to_json().ends_with(
            r#","rings":{"focus":"Payments","hops":[["Payments"],["API gateway","Notify","Orders"],["Events","Mobile app","Postgres","Web app"],["Email provider"]]}}"#
        ),
        "{}",
        read.to_json()
    );
}

#[test]
fn a_focus_with_no_link_reads_back_as_one_thing_within_no_hop() {
    let source = "A -> B\nC\nshow rings from C\n";
    let text = describe(&drawn(source)).text();
    assert!(
        text.starts_with("Rings from C: 1 thing within 0 hops, 0 links.\n0 handoffs.\n"),
        "{text}"
    );
}

#[test]
fn every_other_lens_reads_back_with_no_rings() {
    let read = describe(&drawn(CHECKOUT));
    assert_eq!(read.rings, None);
    assert!(!read.to_json().contains("rings"));
}

// Criterion 3: missing facts produce a diagnostic that names them.
#[test]
fn a_line_with_no_from_gets_a_fix_that_names_the_busiest_thing() {
    let source = CHECKOUT.replace("show flow", "show rings");
    let found = check(&source);
    assert_eq!(codes(&found), ["E0307"]);
    let error = &found[0];
    assert_eq!(&source[error.span.clone()], "rings");
    assert!(error.message.contains("names none"), "{}", error.message);
    assert!(
        error.message.contains("`show rings from API gateway`"),
        "{}",
        error.message
    );
    let fix = error.fix.as_ref().unwrap();
    assert_eq!(fix.confidence, Confidence::Suggested);
    let after = fixed(&source, error);
    assert!(after.ends_with("show rings from API gateway\n"), "{after}");
    assert_eq!(codes(&check(&after)), [""; 0]);
}

#[test]
fn an_unknown_focus_names_the_closest_thing() {
    let source = CHECKOUT.replace("show flow", "show rings from Paymnts");
    let found = check(&source);
    assert_eq!(codes(&found), ["E0307"]);
    let error = &found[0];
    assert_eq!(&source[error.span.clone()], "Paymnts");
    assert!(
        error.message.contains("`Paymnts` is no thing of this file"),
        "{}",
        error.message
    );
    assert!(
        error.message.contains("The closest thing is `Payments`."),
        "{}",
        error.message
    );
    assert_eq!(
        error.fix.as_ref().unwrap().confidence,
        Confidence::Suggested
    );
    assert_eq!(fixed(&source, error), example());
}

#[test]
fn a_focus_that_where_leaves_out_says_so() {
    let source = CHECKOUT.replace(
        "show flow",
        "show rings from Payments where owner is Platform",
    );
    let found = check(&source);
    assert_eq!(codes(&found), ["E0307"]);
    let message = &found[0].message;
    assert!(
        message.contains("`Payments` does not state `owner: Platform`"),
        "{message}"
    );
    // No thing of Platform is within two edits of `Payments`, so the
    // message lists them and gives no fix.
    assert!(
        message.contains("The things of the picture are: `API gateway`, `Postgres`, `Events`."),
        "{message}"
    );
    assert!(found[0].fix.is_none());
}

#[test]
fn a_focus_far_from_every_thing_lists_the_things_and_gets_no_fix() {
    let source = "Orders -> Payments
show rings from Bank
";
    let found = check(source);
    assert_eq!(codes(&found), ["E0307"]);
    assert!(
        found[0]
            .message
            .contains("The things of the picture are: `Orders`, `Payments`. Write one of them"),
        "{}",
        found[0].message
    );
    assert!(found[0].fix.is_none());
    // Two edits away is still near.
    let near = check(
        "Orders -> Payments
show rings from Paymts
",
    );
    assert!(near[0].message.contains("The closest thing is `Payments`."));
}

#[test]
fn a_link_to_a_part_that_no_picture_draws_keeps_its_warning() {
    // The rings around B reach G and its part A; the story draws C -> D.
    // The link from H to its part E is in neither picture.
    let source = "G { A }\nG -> A\nA -> B\nH { E }\nH -> E\nC -> D\nstory s {\n  C -> D\n}\n\
                  show sequence of s\nshow rings from B\n";
    let found = check(source);
    assert_eq!(codes(&found), ["W0110"]);
    assert!(
        found[0].message.contains("`H -> E`"),
        "{}",
        found[0].message
    );
}

#[test]
fn a_file_with_no_thing_says_to_add_one() {
    for source in ["show rings\n", "show rings from X\n"] {
        let found = check(source);
        assert_eq!(codes(&found), ["E0307"], "{source}");
        assert!(
            found[0].message.contains("has no thing"),
            "{}",
            found[0].message
        );
        assert!(found[0].fix.is_none());
    }
    assert_eq!(RINGS.missing(&lower(&parse("").tree), None), [Need::Focus]);
}

#[test]
fn of_and_by_name_the_focus_as_from_does() {
    for word in ["of", "by"] {
        let source = example().replace("rings from", &format!("rings {word}"));
        assert!(check(&source).is_empty(), "{word}");
        assert_eq!(drawn(&source).focus.as_deref(), Some("Payments"));
    }
}

#[test]
fn rings_does_not_draw_as_text() {
    let error =
        picture::texts(&example(), horsegirl_core::terminal::Options::default()).unwrap_err();
    assert_eq!(error.code, "E0302");
    assert!(error.message.contains("as SVG only"), "{}", error.message);
}

// Criterion 4: the lens is in the language reference with its dials.
#[test]
fn the_rings_lens_is_declared_as_dials_and_listed_in_the_reference() {
    assert_eq!(RINGS.solver, Solver::Radial);
    assert_eq!(RINGS.field(Channel::Radius), Some(Field::Hops));
    let dials: Vec<String> = RINGS.dials.iter().map(ToString::to_string).collect();
    assert_eq!(dials, ["radius: hops from focus", "colour: owner"]);
    assert_eq!(RINGS.needs, [Need::Focus]);
    assert_eq!(lens::find("rings"), Some(&RINGS));
    assert!(!RINGS.draws_cells());
    assert!(REFERENCE.contains(
        "| `rings` | How far a failure spreads from one thing. | `radius: hops from focus`, `colour: owner` | focus | radial |"
    ));
    assert!(REFERENCE.contains("## rings\n\nDials: `radius: hops from focus`, `colour: owner`."));
    assert!(REFERENCE.contains("show rings from Payments\n```"));
    assert!(horsegirl_core::SPEC.contains("rings from T"));
}

#[test]
fn suggest_lists_rings_as_drawn() {
    let found = suggest(&lower(&parse(CHECKOUT).tree));
    let rings = found.iter().find(|s| s.lens == "rings").unwrap();
    assert_eq!(rings.state, State::Drawn);
    assert_eq!(rings.question, "How far a failure spreads from one thing.");
}
