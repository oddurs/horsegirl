//! Verify: each citation against the file it names, read through a host that
//! the tests play. The host here reads from a list, so the tests need no disk.

use horsegirl_core::diagnostic::{Confidence, Diagnostic};
use horsegirl_core::model::{Evidence, lower};
use horsegirl_core::syntax::parse;
use horsegirl_core::verify::{Found, verify};

const REPO: &str = "\
use crate::db;

pub fn save(order: &Order) {
    postgres.insert(order);
}
";

/// The diagnostics of `source` against a repository that holds `files`, and
/// every path that verify asked the host for.
fn run(source: &str, files: &[(&str, &str)]) -> (Vec<Diagnostic>, Vec<String>) {
    let mut asked = Vec::new();
    let diagnostics = verify(source, |path| {
        asked.push(path.to_owned());
        files.iter().find(|(name, _)| *name == path).map_or_else(
            || Found::Missing("no file is there".to_owned()),
            |(_, text)| Found::Text((*text).to_owned()),
        )
    });
    (diagnostics, asked)
}

fn codes(diagnostics: &[Diagnostic]) -> Vec<&str> {
    diagnostics.iter().map(|d| d.code).collect()
}

#[test]
fn a_citation_whose_line_names_an_end_holds() {
    let (found, _) = run(
        "Orders -> Postgres: save  @ src/repo.rs:4\n",
        &[("src/repo.rs", REPO)],
    );
    assert_eq!(found, []);
}

#[test]
fn a_moved_file_gives_e0700_with_the_old_path() {
    let source = "Orders -> Postgres: save  @ src/repo.rs:4\n";
    let (found, asked) = run(source, &[("src/store/repo.rs", REPO)]);
    assert_eq!(codes(&found), ["E0700"]);
    assert_eq!(asked, ["src/repo.rs"]);
    assert!(
        found[0].message.contains("`src/repo.rs`"),
        "{}",
        found[0].message
    );
    assert_eq!(&source[found[0].span.clone()], "@ src/repo.rs:4");
    assert_eq!(found[0].fix, None);
}

#[test]
fn a_path_outside_the_root_is_never_read() {
    let source = "\
A -> B  @ /etc/passwd:1
A -> C  @ ../secrets.txt:1
A -> D  @ src/../../secrets.txt:1
A -> E  @ C:\\secrets.txt:1
A -> F  @ src\\..\\..\\secrets.txt:1
";
    let (found, asked) = run(source, &[]);
    assert_eq!(codes(&found), ["E0701"; 5]);
    assert_eq!(asked, Vec::<String>::new());
}

#[test]
fn a_path_that_the_host_finds_outside_gives_e0701() {
    let found = verify("A -> B  @ src/link.rs:1\n", |_| Found::Outside);
    assert_eq!(codes(&found), ["E0701"]);
}

#[test]
fn a_line_that_names_neither_end_gives_e0703() {
    let source = "Orders -> Cache  @ src/repo.rs:1\n";
    let (found, _) = run(source, &[("src/repo.rs", REPO)]);
    assert_eq!(codes(&found), ["E0703"]);
    let message = &found[0].message;
    assert!(message.contains("Line 1 of `src/repo.rs`"), "{message}");
    assert!(message.contains("`Orders -> Cache`"), "{message}");
}

#[test]
fn a_name_matches_with_case_and_punctuation_left_out() {
    let text = "let web_app = WebApp::new();\nconst API_GATEWAY = 1;\n";
    let source = "Web app -> Store  @ a.rs:1\nCLI -> API gateway  @ a.rs:2\n";
    let (found, _) = run(source, &[("a.rs", text)]);
    assert_eq!(found, []);
}

#[test]
fn a_line_past_the_end_or_line_0_gives_e0702() {
    let source = "Orders -> Postgres  @ src/repo.rs:40\nOrders -> Bank  @ src/repo.rs:0\n";
    let (found, asked) = run(source, &[("src/repo.rs", REPO)]);
    assert_eq!(codes(&found), ["E0702", "E0702"]);
    assert!(
        found[0].message.contains("has 5 lines"),
        "{}",
        found[0].message
    );
    // Each path is read once.
    assert_eq!(asked, ["src/repo.rs"]);
}

#[test]
fn the_suggested_fix_cites_the_nearest_line_that_names_both_ends() {
    let text = "Orders and Postgres\nx\nx\nx\nx\nx\nx\nx\nOrders to Postgres\nx\n";
    let source = "Orders -> Postgres  @ a.rs:7\n";
    let (found, _) = run(source, &[("a.rs", text)]);
    assert_eq!(codes(&found), ["E0703"]);
    let fix = found[0].fix.as_ref().expect("a line names both ends");
    assert_eq!(fix.confidence, Confidence::Suggested);
    assert_eq!(fix.apply(source), "Orders -> Postgres  @ a.rs:9\n");
}

#[test]
fn a_rule_is_verified_as_a_link_is() {
    let source = "Web app -x Postgres: never  @ a.rs:1\n";
    let (found, _) = run(source, &[("a.rs", "nothing here\n")]);
    assert_eq!(codes(&found), ["E0703"]);
    assert!(found[0].message.contains("`Web app -x Postgres`"));
}

#[test]
fn one_gone_file_on_a_fanned_line_is_one_error() {
    let (found, _) = run("A, B -> C  @ gone.rs:1\n", &[]);
    assert_eq!(codes(&found), ["E0700"]);
}

#[test]
fn a_file_without_citations_reads_nothing() {
    let (found, asked) = run(include_str!("../../../examples/checkout.horse"), &[]);
    assert_eq!((found, asked), (vec![], Vec::<String>::new()));
}

#[test]
fn the_model_holds_each_citation_of_a_link_once() {
    let source = "A -> B  @ a.rs:3\nA -> B  @ a.rs:3\nA -> B ?  @ \"b c.rs\":12\nA -x C @ d.rs:1\n";
    let model = lower(&parse(source).tree);
    let cited: Vec<(&str, usize)> = model.links[0]
        .evidence
        .iter()
        .map(|e: &Evidence| (e.path.as_str(), e.line))
        .collect();
    assert_eq!(cited, [("a.rs", 3), ("b c.rs", 12)]);
    assert_eq!(&source[model.links[0].evidence[0].span.clone()], "@ a.rs:3");
    assert_eq!(model.rules[0].evidence[0].path, "d.rs");
}

#[test]
fn a_number_too_large_to_hold_is_printed_as_written() {
    // 2^64 and more: past usize on every target, so a 32-bit and a 64-bit
    // build give the same bytes.
    let source = "Orders -> Postgres  @ src/repo.rs:99999999999999999999999\n";
    let (found, _) = run(source, &[("src/repo.rs", REPO)]);
    assert_eq!(codes(&found), ["E0702"]);
    assert!(
        found[0].message.starts_with(
            "`@ src/repo.rs:99999999999999999999999` cites line 99999999999999999999999,"
        ),
        "{}",
        found[0].message
    );
    // Between 2^32 and 2^64: the number holds on a 64-bit target only.
    let source = "Orders -> Postgres  @ src/repo.rs:4294967296\n";
    let (found, _) = run(source, &[("src/repo.rs", REPO)]);
    assert!(
        found[0].message.contains("cites line 4294967296,"),
        "{}",
        found[0].message
    );
}

#[test]
fn a_line_past_the_end_gets_a_fix_to_the_line_that_names_both_ends() {
    let source = "Orders -> Postgres  @ src/repo.rs:40\n";
    let (found, _) = run(source, &[("src/repo.rs", "x\nOrders into Postgres\nx\n")]);
    assert_eq!(codes(&found), ["E0702"]);
    let fix = found[0].fix.as_ref().expect("line 2 names both ends");
    assert_eq!(fix.confidence, Confidence::Suggested);
    assert_eq!(fix.apply(source), "Orders -> Postgres  @ src/repo.rs:2\n");
}

#[test]
fn of_two_lines_at_one_distance_the_fix_cites_the_earlier() {
    let text = "x\nOrders, Postgres\nx\nx\nOrders, Postgres\n";
    let source = "Orders -> Postgres  @ a.rs:3\n";
    let (found, _) = run(source, &[("a.rs", text)]);
    let fix = found[0].fix.as_ref().expect("two lines name both ends");
    assert_eq!(fix.apply(source), "Orders -> Postgres  @ a.rs:2\n");
}

#[test]
fn one_line_past_the_end_on_a_fanned_line_is_one_error() {
    let source = "Web, Mobile -> Orders  @ a.rs:99\n";
    let (found, _) = run(source, &[("a.rs", "web orders\nmobile orders\n")]);
    assert_eq!(codes(&found), ["E0702"]);
    // `Web -> Orders` wants line 1 and `Mobile -> Orders` wants line 2, so
    // the one error offers no fix.
    assert_eq!(found[0].fix, None);
    let (found, _) = run(source, &[("a.rs", "web, mobile and orders\n")]);
    assert_eq!(codes(&found), ["E0702"]);
    assert!(found[0].fix.is_some());
}
