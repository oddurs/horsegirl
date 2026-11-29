//! The questions a file answers: paths along its links and the owners along
//! its stories.

use horsegirl_core::model::lower;
use horsegirl_core::query::{LIMIT, Question, answer, parse};
use horsegirl_core::syntax;

fn ask(source: &str, question: &str) -> Result<String, String> {
    let model = lower(&syntax::parse(source).tree);
    answer(&model, &parse(question).expect("the question is a form"))
}

fn owned(text: &str) -> String {
    text.to_owned()
}

#[test]
fn each_form_reads_its_names() {
    assert_eq!(
        parse("paths Web   app to Postgres"),
        Ok(Question::Paths(owned("Web app"), owned("Postgres")))
    );
    assert_eq!(
        parse(r#"paths "Path to prod" to "Web  app""#),
        Ok(Question::Paths(owned("Path to prod"), owned("Web  app")))
    );
    assert_eq!(parse("reaches X"), Ok(Question::Reaches(owned("X"))));
    assert_eq!(parse(" from  X "), Ok(Question::From(owned("X"))));
    assert_eq!(
        parse("owners of sign up"),
        Ok(Question::Owners(owned("sign up")))
    );
}

#[test]
fn a_text_that_is_no_form_is_a_mistake_that_lists_the_forms() {
    for question in [
        "",
        "foo",
        "paths A",
        "paths to B",
        "paths A to",
        "reaches",
        "owners checkout",
        "reaches \"A",
        "reaches \"A\" B",
        "Reaches A",
    ] {
        let mistake = parse(question).expect_err(question);
        assert!(
            mistake.contains(horsegirl_core::query::FORMS),
            "{question}: {mistake}"
        );
    }
}

#[test]
fn a_path_follows_links_and_never_a_rule() {
    let source = "A -> B\nB -> C\nA -x C\nA -> D\n";
    assert_eq!(ask(source, "paths A to C"), Ok(owned("A -> B -> C")));
    assert_eq!(ask(source, "reaches C"), Ok(owned("A -> B -> C")));
    assert_eq!(ask(source, "from A"), Ok(owned("A -> B -> C\nA -> D")));
}

#[test]
fn paths_lists_every_path_in_the_order_the_links_are_stated() {
    let source = "A -> B, C\nB -> D\nC -> D\nD -> E\n";
    assert_eq!(
        ask(source, "paths A to D"),
        Ok(owned("A -> B -> D\nA -> C -> D"))
    );
    assert_eq!(
        ask(source, "paths B to A"),
        Ok(owned("No path leads from B to A."))
    );
}

#[test]
fn a_path_holds_no_thing_twice_and_a_loop_ends_it() {
    // B and C form a loop that D enters, and nothing but the loop reaches B.
    let source = "B -> C\nC -> B\nD -> C\nC -> E\n";
    assert_eq!(
        ask(source, "reaches E"),
        Ok(owned("B -> C -> E\nD -> C -> E"))
    );
    assert_eq!(ask(source, "from B"), Ok(owned("B -> C -> E")));
    assert_eq!(ask("A -> A\n", "from A"), Ok(owned("A links to nothing.")));
}

#[test]
fn an_end_with_no_link_says_so() {
    assert_eq!(
        ask("A -> B\n", "reaches A"),
        Ok(owned("No link reaches A."))
    );
    assert_eq!(ask("A -> B\n", "from B"), Ok(owned("B links to nothing.")));
}

#[test]
fn a_name_that_needs_quotes_has_them_in_the_answer() {
    let source = "\"Hub, main\" -> B\n";
    assert_eq!(ask(source, "reaches B"), Ok(owned("\"Hub, main\" -> B")));
    assert_eq!(
        ask(source, "from \"Hub, main\""),
        Ok(owned("\"Hub, main\" -> B"))
    );
}

#[test]
fn an_unknown_name_names_the_closest_thing_or_the_things() {
    let source = "Payments -> Bank\n";
    assert_eq!(
        ask(source, "from Paymnts"),
        Err(owned("No thing is named Paymnts. Did you mean Payments?"))
    );
    assert_eq!(
        ask(source, "from Ledger"),
        Err(owned(
            "No thing is named Ledger. The file has: Payments, Bank."
        ))
    );
    assert_eq!(
        ask(source, "owners of checkout"),
        Err(owned("No story is named checkout. The file has none."))
    );
}

#[test]
fn an_answer_stops_at_the_limit_and_says_so() {
    // Each of eight layers doubles the paths: 2^8 = 256 paths from S to T.
    let layers: Vec<String> = (0..8)
        .map(|layer| {
            let from = if layer == 0 {
                owned("S")
            } else {
                format!("M{layer}")
            };
            let to = format!("M{}", layer + 1);
            format!("{from} -> {to}a, {to}b\n{to}a, {to}b -> {to}\n")
        })
        .collect();
    let source = layers.concat() + "M8 -> T\n";
    let lines = ask(&source, "paths S to T").expect("S and T are things");
    let lines: Vec<&str> = lines.lines().collect();
    assert_eq!(lines.len(), LIMIT + 1);
    assert_eq!(
        lines[LIMIT],
        "The answer stops here, after 100 paths. Ask from a thing nearer to T for fewer."
    );
}

/// Links between every pair of ten things, so a search that tries every
/// path from one of them takes about a million steps.
fn complete() -> String {
    let links = (0..10).flat_map(|from| {
        (0..10)
            .filter(move |&to| to != from)
            .map(move |to| format!("N{from} -> N{to}\n"))
    });
    links.collect()
}

#[test]
fn paths_to_a_thing_that_no_link_from_a_reaches_says_so_at_once() {
    let source = complete() + "Z -> N0\n";
    assert_eq!(
        ask(&source, "paths N0 to Z"),
        Ok(owned("No path leads from N0 to Z."))
    );
    assert_eq!(
        ask(&source, "paths N0 to N0"),
        Ok(owned("No path leads from N0 to N0."))
    );
}

#[test]
fn a_search_of_too_many_paths_stops_and_says_so() {
    // Every thing of the complete graph leads back to S, but no path from S
    // reaches T through them, because S is on it already.
    let source = format!("S -> T\nS -> N0\n{}N9 -> S\n", complete());
    assert_eq!(
        ask(&source, "paths S to T"),
        Ok(owned(
            "S -> T\nThe answer stops here, after 1 path. Ask from a thing nearer to T for fewer."
        ))
    );
}

#[test]
fn owners_lists_each_owner_in_step_order_and_the_unowned_last() {
    let source = "\
story sign up {
  User -> Form: fill
  Form -> Auth: check
  Auth -> Store: save
  Form -> Mail: send
}
Form, Store { owner: Web }
Auth { owner: Security }
";
    assert_eq!(
        ask(source, "owners of sign up"),
        Ok(owned(
            "Web: Form, Store\nSecurity: Auth\nNo owner: User, Mail"
        ))
    );
    assert_eq!(
        ask("story empty {\n}\n", "owners of empty"),
        Ok(owned("The story empty has no steps."))
    );
}
