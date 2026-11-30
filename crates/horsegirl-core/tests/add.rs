//! `add`: a fact is appended, a duplicate is skipped, and a conflict is
//! refused.

use horsegirl_core::add::add;

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");

#[test]
fn every_byte_before_the_new_lines_is_the_old_file() {
    // Files that are far from canonical: odd spacing, a comment, CRLF, no
    // final line break. None of them may change before the new lines.
    let files = [
        CHECKOUT,
        "A->B   \n\n\n# note\nC  ,D -> E",
        "A -> B\r\nB -> C\r\n",
        "",
        "A -> B\n",
    ];
    let facts = [
        "Z -> Y",
        "A   ->B  :  hello",
        "Q { owner: Me }",
        "M -> N -> O",
        "Group {\nP\nR\n}",
    ];
    for file in files {
        for fact in facts {
            let added = add(file, fact).expect("the fact is added");
            let (first, _) = added.added.first().expect("a line is added");
            assert!(added.text.starts_with(file), "{file:?} + {fact:?}");
            let tail = &added.text[file.len()..];
            assert_eq!(
                tail.trim_start_matches('\n').lines().count(),
                added.added.len(),
                "{file:?} + {fact:?}"
            );
            assert_eq!(added.text.lines().count() - added.added.len() + 1, *first);
        }
    }
}

#[test]
fn a_link_that_is_there_is_skipped_and_its_line_is_named() {
    let added = add(CHECKOUT, "Orders -> Postgres").expect("a duplicate is not an error");
    assert_eq!(added.text, CHECKOUT);
    assert_eq!(added.added.len(), 0);
    let line = CHECKOUT
        .lines()
        .position(|line| line.contains("Orders -> Postgres"))
        .expect("the example states the link")
        + 1;
    assert_eq!(
        added.present,
        vec![("Orders -> Postgres".to_owned(), Some(line))]
    );
}

#[test]
fn a_chain_is_fixed_into_one_link_per_line() {
    let added = add("X -> Y\n", "A -> B -> C").expect("the chain is added");
    assert_eq!(added.text, "X -> Y\nA -> B\nB -> C\n");
    assert_eq!(
        added.added,
        vec![(2, "A -> B".to_owned()), (3, "B -> C".to_owned())]
    );
}

#[test]
fn a_chain_with_one_link_there_adds_only_the_other() {
    let added = add("A -> B\n", "A -> B -> C").expect("the chain is added");
    assert_eq!(added.text, "A -> B\nB -> C\n");
    assert_eq!(added.present.len(), 1);
}

#[test]
fn a_new_label_is_a_new_fact() {
    let added = add("A -> B: one\n", "A -> B: two").expect("the label is added");
    assert_eq!(added.text, "A -> B: one\nA -> B: two\n");
    let same = add("A -> B: one\n", "A -> B: one").expect("a duplicate is skipped");
    assert_eq!(same.added.len(), 0);
}

#[test]
fn the_same_key_with_the_same_value_is_skipped() {
    let added = add(CHECKOUT, "API gateway { owner: Platform }").expect("a duplicate");
    assert_eq!(added.text, CHECKOUT);
    assert_eq!(added.present.len(), 1);
}

#[test]
fn a_key_with_another_value_is_refused() {
    let refusal = add(CHECKOUT, "API gateway { owner: X }").expect_err("a conflict");
    assert!(refusal.message.contains("owner: Platform"), "{refusal:?}");
    assert!(refusal.message.contains("owner: X"), "{refusal:?}");
}

#[test]
fn a_conflict_in_a_later_statement_adds_nothing() {
    // The caller writes nothing on an error, so the first statement is not
    // half of a result.
    assert!(add("A { k: 1 }\n", "B -> C -> D\nA { k: 2 }").is_err());
}

#[test]
fn a_file_with_an_error_is_refused() {
    let refusal = add("A -> -> B\n", "C -> D").expect_err("the file has an error");
    assert_eq!(refusal.diagnostics[0].code, "E0006");
}

#[test]
fn a_fact_with_an_error_is_refused() {
    let refusal = add("A -> B\n", "C -> -> D").expect_err("the fact has an error");
    assert_eq!(refusal.diagnostics[0].code, "E0006");
}

#[test]
fn a_fact_that_gives_the_file_an_error_is_refused() {
    // One edit from a name that the file writes twice.
    let file = "Orders -> Payments\nWeb -> Payments\n";
    let refusal = add(file, "Orders -> Paymnts").expect_err("a typo");
    assert_eq!(refusal.diagnostics[0].code, "E0412");
}

#[test]
fn a_fact_that_states_nothing_is_refused() {
    assert!(add("A -> B\n", "   ").is_err());
    assert!(add("A -> B\n", "# only a comment").is_err());
}

#[test]
fn a_story_over_links_the_file_has_is_appended() {
    let file = "Web -> API\nAPI -> DB\nshow flow\n";
    let story = "story Checkout {\nWeb -> API\nAPI -> DB\n}";
    let added = add(file, story).expect("a new story");
    assert_eq!(added.present.len(), 0);
    assert!(added.text.starts_with(file));
    assert!(added.text.contains("story Checkout {"));
    // The same story again is skipped, and its line is named.
    let again = add(&added.text, story).expect("same story");
    assert_eq!(again.text, added.text);
    assert_eq!(again.present[0].1, Some(4));
}

#[test]
fn a_story_name_with_other_steps_is_refused() {
    let file = "A -> B\nstory S {\nA -> B\n}\n";
    assert!(add(file, "story S {\nB -> A\n}").is_err());
}

#[test]
fn a_quoted_story_name_in_the_file_matches_the_canonical_one() {
    let file = "A -> B\nstory \"Check out\" {\nA -> B\n}\n";
    let again = add(file, "story Check out {\nA -> B\n}").expect("same story");
    assert_eq!(again.text, file);
    assert_eq!(again.present.len(), 1);
}

#[test]
fn a_story_with_a_comment_and_tight_spacing_in_the_file_matches() {
    let file = "Web -> API\nAPI -> DB\nstory S {\n  # why\n  Web->API\n  API->DB\n  # last\n}\n";
    let again = add(file, "story S {\nWeb -> API\nAPI -> DB\n}").expect("same story");
    assert_eq!(again.text, file);
    assert_eq!(again.present.len(), 1);
    assert_eq!(again.present[0].1, Some(3));
}

#[test]
fn a_piped_mermaid_label_is_refused_with_its_canonical_form() {
    let refusal = add("A -> B\n", "A -->|q| C").expect_err("a suggested fix");
    assert!(refusal.message.contains("A -> C: q"), "{refusal:?}");
    assert_eq!(refusal.diagnostics[0].code, "N0101");
}

#[test]
fn a_dashed_mermaid_label_is_refused_with_its_canonical_form() {
    let refusal = add("A -> B\n", "D -- p --> E").expect_err("a suggested fix");
    assert!(refusal.message.contains("D -> E: p"), "{refusal:?}");
    assert_eq!(refusal.diagnostics[0].code, "N0101");
}
