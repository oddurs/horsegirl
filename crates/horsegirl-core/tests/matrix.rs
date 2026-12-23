//! LENS-82, the matrix lens: the example draws with no overlap, `describe`
//! reads it back, missing facts produce a diagnostic that names them, and the
//! reference lists the lens with its dials.

use horsegirl_core::check::check;
use horsegirl_core::describe::describe;
use horsegirl_core::diagnostic::Diagnostic;
use horsegirl_core::lens::{self, Channel, Field, MATRIX, Need, Solver};
use horsegirl_core::model::lower;
use horsegirl_core::overlap::overlaps;
use horsegirl_core::picture::{self, pictures};
use horsegirl_core::scene::{Role, Scene};
use horsegirl_core::suggest::{State, suggest};
use horsegirl_core::syntax::parse;
use horsegirl_core::theme::Theme;

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const SCENE: &str = include_str!("checkout.grid.json");
const REFERENCE: &str = include_str!("../../../docs/lenses.md");

/// The reference file with the line of the example of LENS-82.
fn example() -> String {
    CHECKOUT.replace("show flow", "show matrix")
}

/// The one picture of `source`.
fn drawn(source: &str) -> Scene {
    let theme = Theme::plain();
    let mut found = pictures(source, "matrix", &theme).expect("matrix is drawn");
    assert_eq!(found.len(), 1);
    found.remove(0).scene
}

fn codes(diagnostics: &[Diagnostic]) -> Vec<&str> {
    diagnostics.iter().map(|d| d.code).collect()
}

// Criterion 1: the example draws with no overlap.
#[test]
fn the_example_draws_with_no_overlap_and_matches_the_grid_golden() {
    let source = example();
    assert_eq!(codes(&check(&source)), Vec::<&str>::new());

    let scene = drawn(&source);
    assert_eq!(overlaps(&scene), []);
    assert_eq!(scene.to_json(), SCENE);

    let marks: Vec<&[String]> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Mark)
        .map(|s| s.of.as_slice())
        .collect();
    assert_eq!(marks.len(), 9);
}

/// The centre of the first shape of `role` with these names.
fn centre(scene: &Scene, role: Role, of: &[&str]) -> (f64, f64) {
    let shape = scene.shapes.iter().find(|s| s.role == role && s.of == of);
    let r = shape
        .unwrap_or_else(|| panic!("no {role:?} of {of:?}"))
        .rect;
    (r.x + r.width / 2.0, r.y + r.height / 2.0)
}

// Criterion 1 of 0263. The first label of a name is that of its column, and
// the mark of a link shows the height of its row.
#[test]
fn each_rule_has_a_cross_in_the_cell_of_its_pair() {
    let scene = drawn(&example());
    let rules: Vec<&[String]> = (scene.shapes.iter())
        .filter(|s| s.role == Role::Rule)
        .map(|s| s.of.as_slice())
        .collect();
    assert_eq!(rules, [["Web app", "Postgres"], ["Mobile app", "Postgres"]]);
    assert_eq!(overlaps(&scene), []);
    let (column, _) = centre(&scene, Role::Label, &["Postgres"]);
    for from in ["Web app", "Mobile app"] {
        let (_, row) = centre(&scene, Role::Mark, &[from, "API gateway"]);
        let (x, y) = centre(&scene, Role::Rule, &[from, "Postgres"]);
        assert!(
            (x - column).abs() < 0.01 && (y - row).abs() < 0.01,
            "{from}"
        );
    }
}

// Criterion 2 of 0263: the class and its rule in the style both differ.
#[test]
fn a_guess_looks_different_from_a_firm_mark() {
    let theme = Theme::plain();
    let svg = |source: &str| pictures(source, "m", &theme).unwrap().remove(0).svg;
    let both = svg("A -> B\nB -> C ?\nA -x C\nC -x A ?\nshow matrix\n");
    let count = |text: &str| both.matches(text).count();
    assert_eq!(count("<rect class=\"mark\""), 1);
    assert_eq!(count("<rect class=\"mark guess\""), 1);
    assert_eq!(count("<path class=\"rule\""), 1);
    assert_eq!(count("<path class=\"rule guess\""), 1);
    assert_eq!(count(".horsegirl .mark.guess{fill:none;stroke:"), 1);
    assert_eq!(count(".horsegirl .rule.guess{stroke-dasharray:6 5}"), 1);
    let firm = svg("A -> B\nA -x C\nB -> C\nshow matrix\n");
    assert!(!firm.contains("guess"), "{firm}");
}

// `check` gives E0500 for this file, and a caller can place it all the same.
#[test]
fn a_link_that_breaks_a_rule_has_the_cell_alone() {
    let model = lower(&parse("A -> B\nA -x B\nB -x A\n").tree);
    let style = horsegirl_core::text::Style { size: 14.0 };
    let placement = horsegirl_core::layout::grid::place(&model, style);
    let scene = horsegirl_core::scene::build(&model, &placement, style);
    assert_eq!(overlaps(&scene), []);
    let rules = scene.shapes.iter().filter(|s| s.role == Role::Rule);
    assert_eq!(rules.map(|s| s.of.join(" ")).collect::<Vec<_>>(), ["B A"]);
}

// The model keeps a rule for each reason. The pair has one cell all the same.
#[test]
fn two_rules_of_one_pair_have_one_cross_that_one_firm_rule_makes_firm() {
    for (first, second, guess) in [
        ("", "", false),
        (" ?", "", false),
        ("", " ?", false),
        (" ?", " ?", true),
    ] {
        let scene = drawn(&format!(
            "A -> B\nA -x C: no{first}\nA -x C: later{second}\nshow matrix\n"
        ));
        assert_eq!(overlaps(&scene), []);
        let rules = describe(&scene).matrix.expect("a matrix read-back").rules;
        let cells: Vec<_> = rules
            .iter()
            .map(|r| (&r.from[..], &r.to[..], r.guess))
            .collect();
        assert_eq!(cells, [("A", "C", guess)], "{first:?} {second:?}");
    }
}

#[test]
fn a_where_clause_leaves_out_a_rule_to_a_thing_it_does_not_select() {
    let facts = "A { owner: X }\nB { owner: X }\nC { owner: Y }\n";
    let source = format!("A -> B\nB -x A\nA -x C\n{facts}show matrix where owner is X\n");
    let read = describe(&drawn(&source))
        .matrix
        .expect("a matrix read-back");
    let rules: Vec<_> = read
        .rules
        .iter()
        .map(|r| (&r.from[..], &r.to[..]))
        .collect();
    assert_eq!(rules, [("B", "A")]);
}

#[test]
fn a_where_clause_filters_the_rows_columns_and_marks() {
    let source = "A -> B\nB -> C\nA { owner: X }\nB { owner: X }\nC { owner: Y }\nshow matrix where owner is X\n";
    assert_eq!(codes(&check(source)), Vec::<&str>::new());

    let scene = drawn(source);
    assert_eq!(overlaps(&scene), []);
    let read = describe(&scene);
    let matrix = read.matrix.as_ref().expect("a matrix read-back");
    assert_eq!(matrix.order, ["A", "B"]);
    assert_eq!(matrix.marks.len(), 1);
    assert_eq!(matrix.marks[0].from, "A");
    assert_eq!(matrix.marks[0].to, "B");
}

#[test]
fn a_group_to_part_link_draws_with_no_w0110_warning() {
    let source = "G { A }\nG -> A\nshow matrix\n";
    assert_eq!(codes(&check(source)), Vec::<&str>::new());

    let scene = drawn(source);
    assert_eq!(overlaps(&scene), []);
    let read = describe(&scene);
    let matrix = read.matrix.as_ref().expect("a matrix read-back");
    assert_eq!(matrix.order, ["G", "A"]);
    assert_eq!(matrix.marks.len(), 1);
    assert_eq!(matrix.marks[0].from, "G");
    assert_eq!(matrix.marks[0].to, "A");
}

#[test]
fn draw_to_text_gives_e0302_for_matrix() {
    let error = picture::texts(
        "A -> B\nshow matrix\n",
        horsegirl_core::terminal::Options::default(),
    )
    .unwrap_err();
    assert_eq!(error.code, "E0302");
    assert!(error.message.contains("`show matrix`"), "{}", error.message);
}

// Criterion 2: `describe` reads the picture back as text.
#[test]
fn describe_reads_the_matrix_back_as_text_and_json() {
    let scene = drawn(&example());
    let read = describe(&scene);

    assert_eq!(read.things, 10);
    assert_eq!(read.groups, 0);
    assert_eq!(read.links, 9);
    assert_eq!(read.overlaps, 0);
    assert_eq!(read.crossings, 0);
    assert_eq!(read.busiest, Some(("API gateway".to_owned(), 4)));
    assert_eq!(read.handoffs.len(), 8);

    let text = read.text();
    let expected = "\
Matrix: 10 things, 9 marks and 2 rules.
Order: Web app, Mobile app, API gateway, Payments, Postgres, Services, Orders, Notify, Events, Email provider.
Marks: Web app -> API gateway, Mobile app -> API gateway, API gateway -> Payments, API gateway -> Orders, Orders -> Payments, Orders -> Postgres, Payments -> Notify, Notify -> Events, Events -> Email provider.
Rules: Web app -x Postgres, Mobile app -x Postgres.
Drawn size: 1276.23 by 387.64 pixels.
0 overlaps and 0 crossings.";
    assert_eq!(text, expected);

    let json = read.to_json();
    assert!(
        json.contains(
            r#""matrix":{"order":["Web app","Mobile app","API gateway","Payments","Postgres","Services","Orders","Notify","Events","Email provider"],"marks":[{"from":"Web app","to":"API gateway","guess":false}"#
        ),
        "{json}"
    );
    assert!(
        json.contains(
            r#""rules":[{"from":"Web app","to":"Postgres","guess":false},{"from":"Mobile app","to":"Postgres","guess":false}]"#
        ),
        "{json}"
    );
}

#[test]
fn describe_ends_a_guess_in_a_question_mark() {
    let read = describe(&drawn("A -> B\nB -> C ?\nC -x A ?\nshow matrix\n"));
    let text = read.text();
    assert!(
        text.starts_with("Matrix: 3 things, 2 marks and 1 rule.\n"),
        "{text}"
    );
    assert!(
        text.contains("Marks: A -> B, B -> C ?.\nRules: C -x A ?.\n"),
        "{text}"
    );
    assert!(
        read.to_json()
            .contains(r#"{"from":"B","to":"C","guess":true}"#)
    );
    // A rule is no link.
    assert_eq!(read.links, 2);
}

#[test]
fn describe_quotes_special_names_in_matrix_text() {
    let source = "\"Hub, main\" -> \"API: v2\"\nshow matrix\n";
    let read = describe(&drawn(source));
    let text = read.text();
    assert!(
        text.contains("Order: \"Hub, main\", \"API: v2\".\n"),
        "{text}"
    );
    assert!(
        text.contains("Marks: \"Hub, main\" -> \"API: v2\".\n"),
        "{text}"
    );
}

// Criterion 3: missing facts produce a diagnostic that names them.
#[test]
fn a_file_with_no_link_gives_e0301_that_names_the_missing_link() {
    let source = "Web app\nshow matrix\n";
    let found = check(source);
    let e0301 = found
        .iter()
        .find(|d| d.code == "E0301")
        .expect("E0301 for missing links");
    assert!(
        e0301.message.contains("`show matrix`")
            && e0301.message.contains("no link")
            && e0301.message.contains("`->`"),
        "{}",
        e0301.message
    );
}

#[test]
fn suggest_reports_matrix_as_missing_links_or_drawn() {
    let empty = lower(&parse("Web app\n").tree);
    let item = suggest(&empty)
        .into_iter()
        .find(|s| s.lens == "matrix")
        .expect("matrix is on the card");
    assert_eq!(item.state, State::Missing(vec![Need::Links]));

    let linked = lower(&parse("Web app -> API gateway\n").tree);
    let item = suggest(&linked)
        .into_iter()
        .find(|s| s.lens == "matrix")
        .expect("matrix is on the card");
    assert_eq!(item.state, State::Drawn);
}

// Criterion 4: the lens is in the language reference with its dials.
#[test]
fn the_matrix_lens_is_declared_as_dials_and_listed_in_the_reference() {
    assert_eq!(lens::find("matrix"), Some(&MATRIX));
    assert_eq!(MATRIX.solver, Solver::Grid);
    assert_eq!(MATRIX.needs, &[Need::Links]);
    assert_eq!(MATRIX.field(Channel::X), Some(Field::To));
    assert_eq!(MATRIX.field(Channel::Y), Some(Field::From));
    assert_eq!(MATRIX.field(Channel::Mark), Some(Field::Link));
    assert_eq!(MATRIX.unshown(), None);
    assert!(!MATRIX.draws_cells());

    let table = lens::reference_markdown();
    assert!(
        table.contains(
            "| `matrix` | Every link, with no line to cross. | `x: to`, `y: from`, `mark: link` | links | grid |"
        ),
        "{table}"
    );
    assert!(REFERENCE.contains(&table));
    assert!(REFERENCE.contains("## matrix\n"));
}
