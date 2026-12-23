//! The checks that read the model: typos, things with no link, broken rules,
//! guesses and unknown lenses.
//!
//! Each case states the file, the codes it gives and, where a check carries a
//! fix, the file after the fix.

use std::fmt::Write as _;

use horsegirl_core::check::{LENSES, check, fix_all, of_model};
use horsegirl_core::diagnostic::{Confidence, Diagnostic};
use horsegirl_core::model::lower;
use horsegirl_core::syntax::parse;

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");

fn codes(diagnostics: &[Diagnostic]) -> Vec<&'static str> {
    diagnostics.iter().map(|d| d.code).collect()
}

/// The one diagnostic with `code`, with the text that its span covers.
fn only<'a>(
    source: &'a str,
    diagnostics: &'a [Diagnostic],
    code: &str,
) -> (&'a Diagnostic, &'a str) {
    let found: Vec<&Diagnostic> = diagnostics.iter().filter(|d| d.code == code).collect();
    assert_eq!(found.len(), 1, "one {code} expected: {diagnostics:#?}");
    (found[0], &source[found[0].span.clone()])
}

#[test]
fn the_reference_file_gives_no_diagnostic_from_the_checks() {
    let model = lower(&parse(CHECKOUT).tree);
    assert_eq!(of_model(CHECKOUT, &model), []);
    // W0010 said that stories arrive in v0.2. They have, so it is gone.
    assert_eq!(codes(&check(CHECKOUT)), [""; 0]);
}

#[test]
fn a_name_one_edit_from_a_known_name_is_a_typo_with_a_suggested_fix() {
    let source = "Web app -> Payments\nPayments -> Bank\nOrders -> Paymnts\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["E0412"]);
    let (typo, spanned) = only(source, &diagnostics, "E0412");
    assert_eq!(spanned, "Paymnts");
    assert!(typo.message.contains("`Payments`"), "{}", typo.message);
    let fix = typo.fix.as_ref().expect("a typo carries a fix");
    assert_eq!(fix.confidence, Confidence::Suggested);
    assert_eq!(fix.edits.len(), 1);
    assert_eq!(fix.edits[0].text, "Payments");
    assert_eq!(fix_all(source).text, source);
    assert_eq!(
        fix.apply(source),
        "Web app -> Payments\nPayments -> Bank\nOrders -> Payments\n"
    );
    assert_eq!(check(&fix.apply(source)), []);
}

#[test]
fn two_letters_swapped_are_one_edit() {
    let source = "A -> Payments\nPayments -> B\nC -> Paymetns\n";
    let diagnostics = check(source);
    let (typo, spanned) = only(source, &diagnostics, "E0412");
    assert_eq!(spanned, "Paymetns");
    assert_eq!(typo.fix.as_ref().unwrap().edits[0].text, "Payments");
}

#[test]
fn the_fix_writes_the_name_as_the_file_writes_it() {
    // The known name holds a colon, so a bare replacement would not parse.
    let source = "\"API: users\" -> A\nB -> \"API: users\"\nC -> \"API: userz\"\n";
    let diagnostics = check(source);
    let (typo, spanned) = only(source, &diagnostics, "E0412");
    assert_eq!(spanned, "\"API: userz\"");
    let fixed = typo.fix.as_ref().unwrap().apply(source);
    assert_eq!(
        fixed,
        "\"API: users\" -> A\nB -> \"API: users\"\nC -> \"API: users\"\n"
    );
    assert_eq!(check(&fixed), []);
}

#[test]
fn two_names_each_written_once_are_not_a_typo() {
    // With no name written more often, the check cannot tell which is right.
    let source = "A -> Payments\nB -> Paymnts\n";
    assert_eq!(codes(&check(source)), [""; 0]);
}

#[test]
fn a_name_one_edit_from_two_known_names_has_no_fix() {
    // `Cart` and `Card` are each written twice, so neither is more likely.
    let source = "A -> Cart\nCart -> B\nC -> Card\nCard -> D\nE -> Carl\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["E0412"]);
    let (typo, spanned) = only(source, &diagnostics, "E0412");
    assert_eq!(spanned, "Carl");
    assert!(typo.message.contains("`Cart`"), "{}", typo.message);
    assert!(typo.message.contains("`Card`"), "{}", typo.message);
    assert_eq!(typo.fix, None);
}

#[test]
fn a_name_one_edit_from_two_known_names_has_no_fix_when_one_is_written_more() {
    // How often a name is written is weak evidence, so it does not choose.
    let source = "A -> Cart\nCart -> B\nCart -> F\nC -> Card\nCard -> D\nE -> Carl\n";
    let diagnostics = check(source);
    let (typo, _) = only(source, &diagnostics, "E0412");
    assert_eq!(typo.fix, None);
}

#[test]
fn sibling_names_are_not_typos() {
    for source in [
        "Service A -> Gateway\nGateway -> Service A\nService B -> Gateway\n",
        "Deploy EC2 #1 -> Log\nLog -> Deploy EC2 #1\nDeploy EC2 #2 -> Log\n",
        "1 -> 2\n2 -> 1\n3 -> 1\n",
    ] {
        assert_eq!(codes(&check(source)), [""; 0], "{source}");
    }
}

#[test]
fn version_names_are_not_typos() {
    let source = "New API -> Billing v2\nOld API -> Billing v1\nBilling v2 -> Ledger\n";
    assert_eq!(codes(&check(source)), [""; 0]);
}

#[test]
fn names_that_differ_only_in_a_digit_are_not_typos() {
    // BUG-249: `fix` merged `Block0` and `Block1` into `Block2`, and the
    // picture lost blocks and gained loops.
    let source = "Block0 -> Gate\nBlock1 -> Block2\nBlock2 -> Block3\nGate -> Block2\n";
    assert_eq!(codes(&check(source)), [""; 0]);
    assert_eq!(fix_all(source).text, source);
    // From corpus/flowcharts/0012: the digit is inside the name.
    let source = "BB0_state -> Gate1_state\nBB1_state -> BB2_state\nBB2_state -> BB3_state\n";
    assert_eq!(fix_all(source).text, source);
    // A digit added or dropped is a sequence too.
    let source = "Step1 -> Step12\nStep12 -> Done\n";
    assert_eq!(fix_all(source).text, source);
}

#[test]
fn a_misspelt_letter_beside_a_digit_is_still_a_typo() {
    let source = "Block2 -> Gate\nGate -> Block2\nC -> Blok2\n";
    assert_eq!(codes(&check(source)), ["E0412"]);
}

#[test]
fn names_that_differ_only_in_a_digit_of_any_script_are_not_typos() {
    // Arabic-Indic and Devanagari digits number a series as ASCII digits do.
    for (two, one) in [
        ("Block\u{662}", "Block\u{663}"),
        ("Block\u{968}", "Block\u{969}"),
    ] {
        let source = format!("Charlie -> {two}\n{two} -> Charlie\nCharlie -> {one}\n");
        let codes: Vec<_> = check(&source).into_iter().map(|d| d.code).collect();
        assert!(!codes.contains(&"E0412"), "{source:?}: {codes:?}");
        assert_eq!(fix_all(&source).text, source, "{source:?}");
    }
}

#[test]
fn a_digit_typed_for_a_letter_is_still_a_typo() {
    // `Bl0ck` has a zero where `Block` has the letter o: the edit changes a
    // letter, not only digits, so the name is a typo.
    let codes: Vec<_> = check("Block -> Gate\nGate -> Block\nC -> Bl0ck\n")
        .into_iter()
        .map(|d| d.code)
        .collect();
    assert_eq!(codes, ["E0412"]);
}

#[test]
fn a_plural_beside_its_singular_is_not_a_typo() {
    // The corpus writes `Agents` beside two nodes called `Agent`: a group and
    // its members, which the author meant as two things.
    let source = "Agent -> Tool\nTool -> Agent\nAgents -> Tool\n";
    assert_eq!(codes(&check(source)), [""; 0]);
    let source = "Agents -> Tool\nTool -> Agents\nAgent -> Tool\n";
    assert_eq!(codes(&check(source)), [""; 0]);
}

#[test]
fn a_dropped_final_s_after_an_s_is_still_a_typo() {
    for (long, short) in [("Address", "Addres"), ("Process", "Proces")] {
        let source = format!("{long} -> X\nX -> {long}\nY -> {short}\n");
        assert_eq!(codes(&check(&source)), ["E0412"], "{short} beside {long}");
    }
}

#[test]
fn a_misspelt_name_is_still_a_typo() {
    let source = "A -> Billing\nBilling -> B\nC -> Biling\n";
    assert_eq!(codes(&check(source)), ["E0412"]);
}

#[test]
fn the_sibling_pairs_of_the_corpus_are_not_typos() {
    // From corpus/flowcharts 0143, 0191 and 0198, written as horsegirl.
    for source in [
        "CI -> Deploy EC2 #1\nDeploy EC2 #1 -> Done\nCI -> Deploy EC2 #2\n",
        "Service A -> Sidecar Proxy\nSidecar Proxy -> Service B\nSidecar Proxy -> Service A\n",
        "Request A -> Event loop\nEvent loop -> Request B\nRequest B -> Request C\nRequest C -> Request D\nRequest D -> Request E\nRequest B -> Event loop\n",
    ] {
        assert_eq!(codes(&check(source)), [""; 0], "{source}");
    }
}

// ADR-253: each pair is two things that E0412 reads as a typo. A safe fix
// merged each into one thing. The first five pairs are from corpus/flowcharts
// 0025, 0095, 0133, 0174 and 0201; the rest are from the review of #179.
#[test]
fn fix_merges_no_two_things_that_are_one_edit_apart() {
    for (rare, known) in [
        ("AI", "API"),
        ("APP", "API"),
        ("H_R", "H_W"),
        ("EXS", "ES"),
        ("sec", "svc"),
        ("Phase III", "Phase II"),
        ("PhaseII", "PhaseI"),
        ("ServiceB", "ServiceA"),
        ("步骤二", "步骤一"),
    ] {
        let source = format!("UI -> {known}\n{known} -> Core\nUI -> {rare}\n");
        assert_eq!(codes(&check(&source)), ["E0412"], "{rare} beside {known}");
        assert_eq!(fix_all(&source).text, source, "{rare} beside {known}");
    }
}

#[test]
fn a_name_two_edits_away_is_not_a_typo() {
    let source = "A -> Payments\nPayments -> B\nC -> Paymts\n";
    assert_eq!(codes(&check(source)), [""; 0]);
}

#[test]
fn a_thing_with_no_link_is_a_warning() {
    let source = "A -> B\nLonely\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["W0107"]);
    let (orphan, spanned) = only(source, &diagnostics, "W0107");
    assert_eq!(spanned, "Lonely");
    assert_eq!(orphan.fix, None);
}

#[test]
fn a_group_needs_no_link_of_its_own_and_its_parts_do() {
    let source = "Services { Orders, Spare }\nOrders -> Postgres\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["W0107"]);
    assert_eq!(only(source, &diagnostics, "W0107").1, "Spare");
}

#[test]
fn a_thing_in_a_linked_group_is_not_alone_at_any_depth() {
    for source in [
        "API gateway -> Services\nServices { Orders, Payments }\n",
        "Edge -> Cloud\nCloud { Services { Orders, Payments } }\n",
        "Services { Orders, Payments }\nWeb app -x Services: never directly\n",
    ] {
        assert_eq!(codes(&check(source)), [""; 0], "{source}");
    }
}

#[test]
fn a_link_that_w0110_reports_does_not_reach_the_parts_of_its_group() {
    let source = "Services -> Orders\nServices { Orders, Spare }\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["W0110", "W0107"]);
    assert_eq!(only(source, &diagnostics, "W0107").1, "Spare");

    let source = "Services -> Services\nServices { Orders, Spare }\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["W0110", "W0107", "W0107"]);
}

#[test]
fn a_thing_that_a_rule_names_is_not_alone() {
    let source = "Web app -> API\nWeb app -x Postgres: never directly\n";
    assert_eq!(codes(&check(source)), [""; 0]);
}

#[test]
fn a_typo_with_no_link_is_reported_once_as_a_typo() {
    let source = "A -> Payments\nPayments -> B\nPaymnts { owner: Commerce }\n";
    assert_eq!(codes(&check(source)), ["E0412"]);
}

#[test]
fn a_link_that_breaks_a_rule_is_an_error() {
    let source = "Web app -x Postgres: never directly\nWeb app -> Postgres: read\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["E0500"]);
    let (broken, spanned) = only(source, &diagnostics, "E0500");
    assert_eq!(spanned, "Web app -> Postgres: read");
    assert!(broken.message.contains("line 1"), "{}", broken.message);
    assert!(
        broken.message.contains("never directly"),
        "{}",
        broken.message
    );
    assert_eq!(broken.fix, None);
}

#[test]
fn a_fan_out_breaks_a_rule_once_for_each_pair_it_states() {
    let source = "Web app, Mobile app -x Postgres\nWeb app, Mobile app -> Postgres\n";
    assert_eq!(codes(&check(source)), ["E0500", "E0500"]);
}

#[test]
fn a_rule_in_the_other_direction_is_not_broken() {
    let source = "A -x B\nB -> A\n";
    assert_eq!(codes(&check(source)), [""; 0]);
}

#[test]
fn a_guess_is_a_note() {
    let source = "A -> B: maybe ?\nC -x D ?\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["N0200", "N0200"]);
    assert_eq!(&source[diagnostics[0].span.clone()], "A -> B: maybe ?");
    assert_eq!(&source[diagnostics[1].span.clone()], "C -x D ?");
    assert!(diagnostics.iter().all(|d| d.fix.is_none()));
}

#[test]
fn a_firm_statement_of_a_link_is_not_a_guess() {
    let source = "A -> B ?\nA -> B\n";
    assert_eq!(codes(&check(source)), [""; 0]);
}

// BUG-161: `Archive?` read as a firm link to a thing named `Archive?`.
#[test]
fn a_question_mark_against_the_last_name_gets_a_fix_that_makes_a_guess() {
    let source = "Scheduler -> Report job\nReport job -> Archive?\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["W0111"]);
    let (warning, spanned) = only(source, &diagnostics, "W0111");
    assert_eq!(spanned, "Archive?");
    assert!(
        warning.message.contains("`Archive ?`"),
        "{}",
        warning.message
    );
    assert!(
        warning.message.contains("`\"Archive?\"`"),
        "{}",
        warning.message
    );
    let fix = warning.fix.as_ref().expect("W0111 carries a fix");
    assert_eq!(fix.confidence, Confidence::Suggested);
    // BUG-196: `fix` must not turn a firm link into a guess.
    assert_eq!(fix_all(source).text, source);
    let fixed = fix.apply(source);
    assert_eq!(fixed, "Scheduler -> Report job\nReport job -> Archive ?\n");
    assert_eq!(codes(&check(&fixed)), ["N0200"]);
    let model = lower(&parse(&fixed).tree);
    assert!(model.links[1].guess);
    assert_eq!(model.things[model.links[1].to].name, "Archive");
}

#[test]
fn a_glued_question_mark_on_a_rule_a_list_or_a_citation_line_gets_a_suggested_fix() {
    let cases = [
        ("A -x B?\n", "A -x B ?\n"),
        ("A -> B, Web app?\n", "A -> B, Web app ?\n"),
        ("A -> B? @ src/a.rs:3\n", "A -> B ? @ src/a.rs:3\n"),
        ("G {\n  A -> B?\n}\n", "G {\n  A -> B ?\n}\n"),
    ];
    for (source, expected) in cases {
        let diagnostics = check(source);
        assert!(codes(&diagnostics).contains(&"W0111"), "{source:?}");
        let (warning, _) = only(source, &diagnostics, "W0111");
        let fix = warning.fix.as_ref().expect("W0111 carries a fix");
        assert_eq!(fix.confidence, Confidence::Suggested, "{source:?}");
        assert_eq!(fix.apply(source), expected, "{source:?}");
        assert_eq!(fix_all(source).text, source, "{source:?}");
    }
    // A trailing `;` has its own safe fix, which keeps the name. The line is
    // then the line above, and the glued `?` still waits for a choice.
    assert_eq!(fix_all("A -> B?;\n").text, "A -> B?\n");
}

#[test]
fn a_name_that_ends_in_a_question_mark_in_quotes_stays_a_name() {
    let source = "A -> \"Archive?\"\n";
    assert_eq!(codes(&check(source)), [""; 0]);
    assert_eq!(fix_all(source).text, source);
    let model = lower(&parse(source).tree);
    assert!(!model.links[0].guess);
    assert_eq!(model.things[model.links[0].to].name, "Archive?");
}

// BUG-161, review: the fix made a firm link to a name that the file writes
// with its `?` elsewhere into a guess to a new thing.
#[test]
fn a_name_that_the_file_writes_with_its_question_mark_elsewhere_gives_no_warning() {
    for source in [
        "Start -> Ok?\nOk? -> Yes\nOk? -> No\n",
        "A -> \"B?\"\nC -> B?\n",
        "C -> B?\nA -> \"B?\"\n",
        "Ok?\nStart -> Ok?\n",
        "G { Ok? }\nStart -> Ok?\n",
    ] {
        assert!(
            !codes(&check(source)).contains(&"W0111"),
            "{source:?}: {:#?}",
            check(source)
        );
        assert_eq!(fix_all(source).text, source, "{source:?}");
    }
}

#[test]
fn a_name_glued_to_its_question_mark_on_two_links_still_gets_the_warning() {
    let source = "A -> Archive?\nB -> Archive?\n";
    assert_eq!(codes(&check(source)), ["W0111", "W0111"]);
    assert_eq!(fix_all(source).text, source);
}

/// What the model says, with no byte positions: a fix may move the text.
#[cfg(not(target_family = "wasm"))]
fn meaning(source: &str) -> String {
    let model = lower(&parse(source).tree);
    let things: Vec<_> = model
        .things
        .iter()
        .map(|t| (&t.name, t.parent, &t.facts))
        .collect();
    let links: Vec<_> = model
        .links
        .iter()
        .map(|l| (l.from, l.to, &l.labels, l.guess))
        .collect();
    let rules: Vec<_> = model
        .rules
        .iter()
        .map(|r| (r.from, r.to, &r.reason, r.guess))
        .collect();
    let stories: Vec<_> = model
        .stories
        .iter()
        .map(|s| {
            (
                &s.name,
                s.steps
                    .iter()
                    .map(|x| (x.link, &x.label))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    let shows: Vec<_> = model
        .shows
        .iter()
        .map(|s| (&s.lens, &s.arg, s.depth, &s.select))
        .collect();
    format!("{things:?}\n{links:?}\n{rules:?}\n{stories:?}\n{shows:?}")
}

#[cfg(not(target_family = "wasm"))]
fn same_model_after_fix(name: &str, source: &str) {
    assert_eq!(
        meaning(source),
        meaning(&fix_all(source).text),
        "a safe fix changed the model of {name}"
    );
}

/// Each fact of the model, with things written by name: the fix of an error
/// adds a line, so the ids of the things after it move.
#[cfg(not(target_family = "wasm"))]
fn facts_by_name(source: &str) -> std::collections::BTreeSet<String> {
    let model = lower(&parse(source).tree);
    let name = |id: usize| model.things[id].name.as_str();
    let link = |id: usize| {
        let l = &model.links[id];
        format!("{:?}", (name(l.from), name(l.to), &l.labels, l.guess))
    };
    let mut facts = std::collections::BTreeSet::new();
    for t in &model.things {
        facts.insert(format!(
            "thing {:?}",
            (&t.name, t.parent.map(name), &t.facts)
        ));
    }
    for id in 0..model.links.len() {
        facts.insert(format!("link {}", link(id)));
    }
    for r in &model.rules {
        facts.insert(format!(
            "rule {:?}",
            (name(r.from), name(r.to), &r.reason, r.guess)
        ));
    }
    for s in &model.stories {
        let steps: Vec<_> = s.steps.iter().map(|x| (link(x.link), &x.label)).collect();
        facts.insert(format!("story {:?}", (&s.name, steps)));
    }
    for s in &model.shows {
        facts.insert(format!("show {:?}", (&s.lens, &s.arg, s.depth, &s.select)));
    }
    facts
}

/// A line with an error states nothing, and its fix states the line. So the
/// fix of a file with an error keeps every fact of the model and adds the
/// facts of the fixed lines. A thing named after a Mermaid label is no fact
/// that a fix may add.
#[cfg(not(target_family = "wasm"))]
fn kept_model_after_fix(name: &str, source: &str) {
    let before = facts_by_name(source);
    let after = facts_by_name(&fix_all(source).text);
    let lost: Vec<_> = before.difference(&after).collect();
    assert!(
        lost.is_empty(),
        "a safe fix lost facts of {name}: {lost:#?}"
    );
    let labelled: Vec<_> = after
        .difference(&before)
        .filter(|fact| {
            fact.starts_with("thing")
                && ["|", "--", "==", "-."]
                    .iter()
                    .any(|mark| fact.contains(mark))
        })
        .collect();
    assert!(
        labelled.is_empty(),
        "a safe fix named a thing after a label in {name}: {labelled:#?}"
    );
}

// BUG-196: a safe fix must never change what a line means. ADR-253 made the
// E0412 typo fix suggested, so this test holds every fix that `fix` applies:
// with the typo fix safe, a fix lost facts in 7 flowcharts, such as `APP`
// merged into `API` in 0095 and `EXS` into `ES` in 0174. The N0101 fix for a Mermaid
// label in pipes or after `--` moves text out of a name, so it is only
// suggested and `fix` leaves the line as it is.
#[cfg(not(target_family = "wasm"))]
#[test]
fn the_safe_fixes_leave_the_model_of_every_corpus_file_and_fixture_as_it_was() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus/horse");
    let mut paths: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 239);
    for path in paths {
        let source = std::fs::read_to_string(&path).unwrap();
        same_model_after_fix(&path.display().to_string(), &source);
    }
    let flowcharts = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus/flowcharts");
    let mut paths: Vec<_> = std::fs::read_dir(flowcharts)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 239);
    let mut errors = 0;
    for path in paths {
        let source = std::fs::read_to_string(&path).unwrap();
        if check(&source).iter().any(|d| d.code.starts_with('E')) {
            errors += 1;
            kept_model_after_fix(&path.display().to_string(), &source);
        } else {
            same_model_after_fix(&path.display().to_string(), &source);
        }
    }
    // The rule for a file with an error has files to hold it to.
    assert!(errors > 0);
    for source in [
        "A -- p --> B\n",
        "A -->|q| C\n",
        "A == p ==> B\n",
        CHECKOUT,
        "A -> Archive?\n",
        "A -x B?\n",
        "A -> B, Web app?\n",
        "A -> B? @ src/a.rs:3\n",
        "G {\n  A -> B?\n}\n",
        "graph TD\nA -> B\n",
        "\"Web app\" --> \"API gateway\" : HTTPS;\n",
        "A -> \"Archive?\"\n",
    ] {
        same_model_after_fix(source, source);
    }
}

#[test]
fn a_question_mark_that_does_not_end_a_link_gives_no_warning() {
    for source in [
        "Valid? -> Yes\n",
        "A -> B: ready?\n",
        "A -> B ?\n",
        "A -> B? ?\n",
        "Ready?\nA -> Ready?, B -> C\n",
        "A { note: why? }\nA -> B\n",
        "G { A, B? }\nA -> B\n",
        "A -> ?\n",
    ] {
        assert!(
            !codes(&check(source)).contains(&"W0111"),
            "{source:?}: {:#?}",
            check(source)
        );
    }
}

#[test]
fn an_unknown_lens_is_an_error_that_lists_the_lenses() {
    let source = "A -> B\nshow bubbles\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["E0300"]);
    let (unknown, spanned) = only(source, &diagnostics, "E0300");
    assert_eq!(spanned, "bubbles");
    for lens in LENSES {
        assert!(unknown.message.contains(lens), "{}", unknown.message);
    }
    assert_eq!(unknown.fix, None);
}

#[test]
fn a_lens_one_edit_from_a_known_lens_gets_a_safe_fix() {
    let source = "A -> B\nshow flwo\n";
    let diagnostics = check(source);
    let (unknown, _) = only(source, &diagnostics, "E0300");
    let fix = unknown.fix.as_ref().expect("a near lens carries a fix");
    assert_eq!(fix.confidence, Confidence::Safe);
    assert_eq!(fix.apply(source), "A -> B\nshow flow\n");
}

#[test]
fn the_comment_form_is_on_the_language_card_and_reads_as_written() {
    // ADR-130: an agent that reads only the card must know that a line
    // which starts with `#` is a comment, or a name such as `#1 priority`
    // disappears without a diagnostic.
    let stated: Vec<&str> = horsegirl_core::SPEC
        .lines()
        .filter(|line| line.contains('#') && line.contains("comment"))
        .collect();
    assert_eq!(stated.len(), 1, "one card line states the comment form");

    let source = "# a remark -> not a link\n  # an indented remark\nA -> B\n";
    assert_eq!(codes(&check(source)), [""; 0]);
    let model = lower(&parse(source).tree);
    assert!(model.find("A").is_some() && model.find("B").is_some());
    assert!(model.find("a remark").is_none() && model.find("not a link").is_none());
}

#[test]
fn every_lens_is_on_the_language_card() {
    // ADR-272 and ADR-296 keep the card within its word budget: `suggest` and
    // `docs/lenses.md` name the lenses that it leaves out.
    for lens in LENSES
        .iter()
        .filter(|&&lens| lens != "weight" && lens != "storyline")
    {
        assert!(
            horsegirl_core::SPEC.contains(lens),
            "{lens} is not on the card"
        );
    }
    // A lens that draws a story names it with `of`, and rings names its
    // focus with `from`.
    for lens in LENSES {
        let of = match *lens {
            "sequence" | "lanes" | "storyline" => " of s",
            "rings" => " from A",
            "weight" => " { area: size }",
            _ => "",
        };
        let source = format!(
            "A {{ owner: X }}\nB {{ owner: Y }}\nA {{ size: 1 }}\nB {{ size: 1 }}\nstory s {{\n  A -> B\n}}\nshow {lens}{of}\n"
        );
        assert_eq!(codes(&check(&source)), [""; 0], "{lens}");
    }
}

#[test]
fn parse_and_check_diagnostics_come_sorted_by_place() {
    let source = "show bubbles\nA -> B -> C\nLonely\n";
    assert_eq!(codes(&check(source)), ["E0300", "E0010", "W0107"]);
}

#[test]
fn two_runs_give_the_same_diagnostics() {
    let source = "A -> Payments\nPayments -> B\nC -> Paymnts\nLonely\nD -> E ?\nshow flwo\n";
    assert_eq!(check(source), check(source));
}

#[test]
fn a_path_read_as_a_group_gets_a_warning_with_the_quote_fix() {
    let source = "Web app -> GET /users/{id}\nGET /users/{id}\n";
    let diagnostics = check(source);
    let found: Vec<&Diagnostic> = diagnostics.iter().filter(|d| d.code == "W0108").collect();
    assert_eq!(found.len(), 1, "{diagnostics:#?}");
    // Only the line that stands alone is a group to the parser.
    assert_eq!(&source[found[0].span.clone()], "GET /users/{id}");
    assert_eq!(found[0].span.start, source.rfind("GET").unwrap());
    let fix = found[0].fix.as_ref().expect("a path carries a fix");
    assert_eq!(fix.confidence, Confidence::Suggested);
    assert_eq!(fix.edits[0].text, "\"GET /users/{id}\"");
    assert_eq!(
        fix.apply(source),
        "Web app -> GET /users/{id}\n\"GET /users/{id}\"\n"
    );
    assert!(!codes(&check(&fix.apply(source))).contains(&"W0108"));
}

#[test]
fn a_group_with_a_name_that_does_not_end_in_a_slash_gives_no_path_warning() {
    for source in [
        "Services { Orders }\n",
        "Services/ { Orders, Payments }\n",
        "Services/ { owner: Commerce }\n",
        "Services/ { Orders -> Payments }\n",
        "Services/ {\n  Orders\n}\n",
        "\"GET /users/{id}\"\n",
    ] {
        assert!(
            !codes(&check(source)).contains(&"W0108"),
            "{source:?}: {:#?}",
            check(source)
        );
    }
}

/// The E0420 errors of a file, each with the text that its span covers.
fn misplaced(source: &str) -> Vec<(Diagnostic, &str)> {
    check(source)
        .into_iter()
        .filter(|d| d.code == "E0420")
        .map(|d| {
            let spanned = &source[d.span.clone()];
            (d, spanned)
        })
        .collect()
}

#[test]
fn a_thing_in_a_second_group_is_an_error_that_names_the_first() {
    let source = "G { A }\nH { A }\nA -> B\n";
    let found = misplaced(source);
    assert_eq!(found.len(), 1, "{found:#?}");
    let (error, spanned) = &found[0];
    assert_eq!(spanned, &"A");
    assert_eq!(error.span.start, "G { A }\nH { ".len());
    assert!(error.message.contains("`G`"), "{}", error.message);
    // Removing the only part would turn `H` from a group into a thing.
    assert_eq!(error.fix, None);
}

#[test]
fn a_group_placed_inside_itself_is_an_error() {
    let source = "A { B }\nB { A }\nA -> C\n";
    let found = misplaced(source);
    assert_eq!(found.len(), 1, "{found:#?}");
    let (error, spanned) = &found[0];
    assert_eq!(spanned, &"A");
    assert_eq!(error.span.start, "A { B }\nB { ".len());
    assert!(error.message.contains("hold itself"), "{}", error.message);

    let found = misplaced("A { A }\nA -> B\n");
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].0.message.contains("hold itself"),
        "{}",
        found[0].0.message
    );
}

#[test]
fn a_part_in_the_braces_after_several_names_is_an_error() {
    let source = "A, B { C }\nC -> D\n";
    let found = misplaced(source);
    assert_eq!(found.len(), 1, "{found:#?}");
    let (error, spanned) = &found[0];
    assert_eq!(spanned, &"C");
    assert!(
        error.message.contains("a part belongs to one group"),
        "{}",
        error.message
    );
    assert!(error.message.contains("`A` and `B`"), "{}", error.message);
    assert_eq!(error.fix, None);
}

#[test]
fn the_reference_file_and_sound_groups_give_no_misplaced_part() {
    assert_eq!(misplaced(CHECKOUT), []);
    for source in [
        // The same group again, and a group that holds the thing deeper.
        "G { A }\nG { A, B }\nA -> B\n",
        "G { H { A } }\nG { A -> B }\n",
        // The holder enters the group on a later line.
        "H { A }\nG { A }\nG { H }\nA -> B\n",
        // A thing first named outside braces, then placed.
        "A -> B\nG { A }\n",
        // Facts after several names place nothing.
        "A, B { owner: X }\nA -> B\n",
        // A story places nothing.
        "G { A }\nstory S {\n  A -> B\n}\n",
    ] {
        assert_eq!(misplaced(source), [], "{source:?}");
    }
}

#[test]
fn a_held_name_among_others_gets_a_suggested_fix_that_removes_it() {
    let source = "G { A }\nH { A, B }\nA -> B\n";
    let found = misplaced(source);
    assert_eq!(found.len(), 1, "{found:#?}");
    let fix = found[0].0.fix.as_ref().expect("the name can be removed");
    assert_eq!(fix.confidence, Confidence::Suggested);
    assert_eq!(fix.apply(source), "G { A }\nH { B }\nA -> B\n");
    assert_eq!(misplaced(&fix.apply(source)), []);

    let source = "G { A }\nH { B, A }\nA -> B\n";
    let fix = misplaced(source)[0]
        .0
        .fix
        .clone()
        .expect("the last name too");
    assert_eq!(fix.apply(source), "G { A }\nH { B }\nA -> B\n");
}

#[test]
fn two_held_names_side_by_side_get_fixes_that_do_not_overlap() {
    let source = "G { A, B }\nH { A, B, C }\nA -> B\nB -> C\n";
    let found = misplaced(source);
    assert_eq!(found.len(), 2, "{found:#?}");
    let fixes: Vec<_> = found.iter().filter_map(|(e, _)| e.fix.as_ref()).collect();
    assert_eq!(fixes.len(), 2, "{found:#?}");
    assert!(fixes[0].span().end <= fixes[1].span().start, "{fixes:#?}");
}

/// Only the writer knows whether a second mention in braces means the same
/// thing, so `fix` never removes one. A safe fix here once removed the second
/// `Server` with no word left, and once left a name written once that E0412
/// then rewrote, so two things became one.
#[test]
fn fix_leaves_a_thing_in_two_groups_for_the_writer() {
    for source in [
        "Server -> sync application\nServer -> async application\n\
         WSGI { Server, sync application }\n\
         ASGI { Server, async application }\n",
        "G { Cart }\nH { Cart, B }\nCarts -> B\nCarts -> G\n",
    ] {
        assert_eq!(misplaced(source).len(), 1, "{source:?}");
        let fixed = fix_all(source);
        assert_eq!(fixed.text, source);
        assert_eq!(fixed.applied, 0);
        assert_eq!(misplaced(&fixed.text).len(), 1, "{source:?}");
    }
}

#[test]
fn a_part_after_several_names_names_the_group_that_holds_it() {
    let message = |source: &str| {
        let found = misplaced(source);
        assert_eq!(found.len(), 1, "{source:?}: {found:#?}");
        found[0].0.message.clone()
    };
    // Earlier braces hold `C`, so these braces leave it in `G`.
    let held = message("G { C }\nA, B { C }\nC -> D\n");
    assert!(held.contains("so `C` is in `G`."), "{held}");
    assert!(!held.contains("`A` only"), "{held}");
    // `A` cannot be inside itself, so no group holds it.
    let nowhere = message("A, B { A }\nA -> D\n");
    assert!(nowhere.contains("so `A` is in no group."), "{nowhere}");
    // The first group holds a new part.
    let first = message("A, B { C }\nC -> D\n");
    assert!(first.contains("so `C` is in `A` only."), "{first}");
}

#[test]
fn a_held_name_in_a_link_inside_braces_has_no_fix() {
    let source = "G { A }\nH { A -> B }\n";
    let found = misplaced(source);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(found[0].0.fix, None);
}

#[test]
fn a_label_that_holds_a_second_link_gets_a_warning_that_splits_it() {
    let source = "A -> B: pay -> C: ship\n";
    let diagnostics = check(source);
    let found: Vec<&Diagnostic> = diagnostics.iter().filter(|d| d.code == "W0109").collect();
    assert_eq!(found.len(), 1, "{diagnostics:#?}");
    assert_eq!(&source[found[0].span.clone()], "-> C: ship");
    let fix = found[0].fix.as_ref().expect("the warning carries a fix");
    assert_eq!(fix.confidence, Confidence::Suggested);
    let repaired = fix.apply(source);
    assert_eq!(repaired, "A -> B: pay\nB -> C: ship\n");
    assert_eq!(codes(&check(&repaired)), Vec::<&str>::new());
    // The second link keeps the indent of the first.
    let nested = "G {\n  A -> B: pay -> C: ship\n}\n";
    let fix = check(nested)
        .into_iter()
        .find(|d| d.code == "W0109")
        .and_then(|d| d.fix)
        .expect("the nested warning carries a fix");
    assert_eq!(fix.apply(nested), "G {\n  A -> B: pay\n  B -> C: ship\n}\n");
}

#[test]
fn a_split_warning_for_a_marked_link_gives_no_fix() {
    for source in [
        "A -> B: pay -> C: ship ?\n",
        "A -> B: pay -> C: ship @ docs/a.md:3\n",
    ] {
        let diagnostics = check(source);
        let found: Vec<&Diagnostic> = diagnostics.iter().filter(|d| d.code == "W0109").collect();
        assert_eq!(found.len(), 1, "{source:?}: {diagnostics:#?}");
        assert_eq!(found[0].fix, None, "{source:?}");
    }
}

#[test]
fn a_label_with_an_arrow_and_no_colon_after_it_gives_no_warning() {
    for source in [
        "A -> B: calls -> returns\n",
        "A -> B: \"pay -> C: ship\"\n",
        "A -> B: \"x\" -> C\n",
        "A -> B: pay: ship\n",
    ] {
        assert!(
            !codes(&check(source)).contains(&"W0109"),
            "{source:?}: {:#?}",
            check(source)
        );
    }
}

#[test]
fn a_link_between_a_group_and_what_it_holds_is_a_warning() {
    let source = "Services {\n  Orders\n  Inner {\n    Payments\n  }\n}\n\
                  Orders -> Services\nServices -> Payments\nServices -> Services\n\
                  Web -> Services\nOrders -> Payments\nInner -> Orders\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["W0110", "W0110", "W0110"]);
    let spans: Vec<&str> = diagnostics
        .iter()
        .map(|d| &source[d.span.clone()])
        .collect();
    assert_eq!(
        spans,
        [
            "Orders -> Services",
            "Services -> Payments",
            "Services -> Services"
        ]
    );
    assert_eq!(
        diagnostics[0].message,
        "`Orders -> Services` links the group `Services` to `Orders`, which it holds, so the picture leaves the link out. Link a thing outside `Services` to `Services`, or link two things inside it."
    );
    assert_eq!(diagnostics[0].fix, None);
    assert!(
        diagnostics[2]
            .message
            .contains("the group `Services` to itself")
    );
}

/// The line after the suggested N0101 fix that moves a Mermaid label, and then
/// the safe fixes. `fix_all` alone leaves such a line as written.
fn with_moved_label(source: &str) -> String {
    let diagnostics = check(source);
    let note = diagnostics
        .iter()
        .find(|d| {
            d.code == "N0101"
                && d.fix
                    .as_ref()
                    .is_some_and(|f| f.confidence == Confidence::Suggested)
        })
        .unwrap_or_else(|| panic!("no suggested N0101 for {source:?}"));
    fix_all(&note.fix.as_ref().unwrap().apply(source)).text
}

#[test]
fn a_mermaid_label_becomes_the_label_of_the_link() {
    for (habit, canonical) in [
        ("A -->|yes| B\n", "A -> B: yes\n"),
        ("A -->|yes|B\n", "A -> B: yes\n"),
        ("A --> |yes| B\n", "A -> B: yes\n"),
        ("A -- yes --> B\n", "A -> B: yes\n"),
        ("A -- two words --> B;\n", "A -> B: two words\n"),
        ("A -->|\"yes\"| B\n", "A -> B: yes\n"),
        ("A -->|a; b| B\n", "A -> B: \"a; b\"\n"),
    ] {
        // BUG-228: the safe fixes keep the model, so they leave the line.
        assert_eq!(fix_all(habit).text, habit, "{habit:?}");
        let fixed = with_moved_label(habit);
        assert_eq!(fixed, canonical, "{habit:?}");
        assert!(check(&fixed).is_empty(), "{habit:?}");
        let model = lower(&parse(&fixed).tree);
        let names: Vec<&str> = model.things.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["A", "B"], "{habit:?}");
    }
    // The guess mark and the citation stay after the label.
    let fixed = with_moved_label("A -->|yes| B ? @ src/a.ts:1\n");
    assert_eq!(fixed, "A -> B: yes ? @ src/a.ts:1\n");
}

#[test]
fn a_mermaid_label_with_a_brace_gets_a_suggestion_and_no_safe_fix() {
    let source = "A -->|uses {x}| B\n";
    let diagnostics = check(source);
    let (error, _) = only(source, &diagnostics, "E0004");
    let fix = error.fix.as_ref().expect("the error suggests a fix");
    assert_eq!(fix.confidence, Confidence::Suggested);
    assert_eq!(fix.apply(source), "A -->B: \"uses {x}\"\n");
    assert_eq!(fix_all(source).text, source);
}

#[test]
fn a_mermaid_label_with_a_brace_and_more_targets_gets_no_fix() {
    // A fix would put the label after `B` and drop `C`.
    let source = "A -->|uses {x}| B, C\n";
    let diagnostics = check(source);
    let (error, _) = only(source, &diagnostics, "E0004");
    assert!(error.fix.is_none());
    assert_eq!(fix_all(source).text, source);
}

#[test]
fn a_mermaid_label_that_cannot_be_written_is_left_alone() {
    // Each line has a second label, a second target or a double quote, so the
    // fix would change what the line states.
    for source in [
        "A -->|yes| B: no\n",
        "A -->|a \"b\"| B\n",
        "A -->|| B\n",
        "A -->|yes|\n",
        "A -->|a| B :x\n",
        "A -->|a|b| B\n",
        "A -- yes --> B: no\n",
        "A --> |a| B: no\n",
        "A -- yes, no --> B\n",
        "A -- yes, no --> B: x\n",
        "F(vanilla-drylus) -- CSS, JS --> E\n",
        "Client -->|HTTP / SSE| SSE[\"SSE Transport<br/>(Express :5100)\"]\n",
        "SI -->|\"keyword: graduate\"| GW\n",
    ] {
        let before = lower(&parse(source).tree);
        let fixed = fix_all(source);
        let after = lower(&parse(&fixed.text).tree);
        let pipes = |model: &horsegirl_core::model::Model| {
            model.things.iter().filter(|t| t.name.contains('|')).count()
        };
        assert_eq!(
            pipes(&before),
            pipes(&after),
            "{source:?} -> {:?}",
            fixed.text
        );
        assert_eq!(before.links.len(), after.links.len(), "{source:?}");
        // The line is refused with a diagnostic and no fix, so the check does not pass it.
        let result = check(source);
        assert!(
            result.iter().any(|d| d.code == "E0011" && d.fix.is_none()),
            "{source:?}: {result:?}"
        );
    }
    // The error quotes the names after the arrow, with or without a space
    // before the pipe.
    for source in ["A -->|a| B: no\n", "A --> |a| B: no\n"] {
        let diagnostics = check(source);
        let (error, _) = only(source, &diagnostics, "E0011");
        assert_eq!(&source[error.span.clone()], "|a| B", "{source:?}");
        assert!(error.message.starts_with("`|a| B`"), "{source:?}");
    }
}

#[test]
fn the_pipe_and_dashed_forms_treat_a_comma_after_the_target_alike() {
    // Both forms label every target of the line.
    for habit in [
        "A -- yes --> B, C\n",
        "A -->|yes| B, C\n",
        "A --> |yes| B, C\n",
    ] {
        let fixed = with_moved_label(habit);
        assert_eq!(fixed, "A -> B, C: yes\n", "{habit:?}");
        assert!(check(&fixed).is_empty(), "{habit:?}");
    }
}

/// No safe fix makes a thing whose name holds `|` or ` -- `, which is a
/// Mermaid label. Each corpus line is fixed alone. A line the fix changed
/// names no such thing.
#[test]
// The corpus is on disk, and the WebAssembly run has no files.
#[cfg(not(target_family = "wasm"))]
fn no_safe_fix_makes_a_thing_named_after_a_pipe_label() {
    let directory =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/flowcharts");
    let (mut tried, mut changed) = (0, 0);
    let mut bad = Vec::new();
    for entry in std::fs::read_dir(directory).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let mermaid = |line: &&str| line.contains('|') || line.contains(" -- ");
        for line in text.lines().filter(mermaid) {
            let line = format!("{line}\n");
            tried += 1;
            // A suggested fix moves the label out of the name, as an author
            // who checked the line would apply it.
            let moved = check(&line).iter().any(|d| {
                d.code == "N0101"
                    && d.fix
                        .as_ref()
                        .is_some_and(|f| f.confidence == Confidence::Suggested)
            });
            let fixed = if moved {
                with_moved_label(&line)
            } else {
                fix_all(&line).text
            };
            if fixed == line {
                continue;
            }
            changed += 1;
            let named = |text: &str| {
                let model = lower(&parse(text).tree);
                model
                    .things
                    .iter()
                    .filter(|t| t.name.contains('|') || t.name.contains(" -- "))
                    .map(|t| t.name.clone())
                    .collect::<Vec<_>>()
            };
            // The fixes leave a line as written, or move its label. No fix makes
            // a new name that holds one.
            let before = named(&line);
            if named(&fixed).iter().any(|name| !before.contains(name)) {
                bad.push(format!("{line:?} became {fixed:?}"));
            }
        }
    }
    assert!(tried > 50 && changed > 50, "{tried} lines, {changed} fixed");
    assert!(
        bad.is_empty(),
        "{} lines: {:#?}",
        bad.len(),
        &bad[..bad.len().min(10)]
    );
}

// BUG-246: the fix of another error on a line with a Mermaid label kept the
// label in a name, as in `L -- ok --> "C{Classifier}"`.
#[test]
fn an_error_on_a_line_with_a_mermaid_label_has_no_safe_fix() {
    for (source, code) in [
        ("L -- ok --> C{Classifier}\n", "E0004"),
        (
            "UI[Browser: public/ app] -->|session cookie| S[server.mjs]\n",
            "E0004",
        ),
        ("VF -- a b --> X[..] --> P4\n", "E0010"),
        ("A -.->|ok| B{x}\n", "E0004"),
        ("A == ok ==> B{x}\n", "E0004"),
        // The error comes before the arrow, so only the guard of the parser
        // stands between the line and a safe fix.
        ("A{x} -.->|ok| B\n", "E0004"),
        ("A{x} -->|ok| B\n", "E0004"),
        ("A{x} ==>|ok| B\n", "E0004"),
        // The mark of a dashed label touches a word.
        ("A-- ok -->B{x}\n", "E0004"),
        ("A --ok--> B{x}\n", "E0004"),
        ("VoteBot --REST--> EmojiUI{x}\n", "E0004"),
        ("v2 --\"a\"--> graph0c2{x}\n", "E0004"),
        ("s31 <-- CRR --> s32{x}\n", "E0004"),
        // The dotted label, from corpus/flowcharts/0225.mmd.
        ("G4 -. flail or fail: regenerate .-> G1{x}\n", "E0004"),
        ("A -. ok .-> B{x}\n", "E0004"),
        // The mark sits inside a word that the lexer reads whole.
        ("A--yes-->B{x}\n", "E0004"),
        ("A--a b-->B{x}\n", "E0004"),
        ("A-.yes.->B{x}\n", "E0004"),
        ("G4-.flail or fail: regenerate.->P4{x}\n", "E0004"),
        // BUG-250: the forms that `fmt` writes and the glued marks.
        ("A -. ok . -> B{x}\n", "E0004"),
        ("A -.ok. -> B{x}\n", "E0004"),
        ("A -. ok . -> B -> C\n", "E0010"),
    ] {
        let diagnostics = check(source);
        let error = diagnostics.iter().find(|d| d.code == code);
        assert!(error.is_some(), "{source:?}: {diagnostics:#?}");
        assert!(
            error.unwrap().message.contains("Mermaid label"),
            "{source:?}"
        );
        assert!(
            diagnostics.iter().all(|d| d
                .fix
                .as_ref()
                .is_none_or(|f| f.confidence != Confidence::Safe)),
            "{source:?}: {diagnostics:#?}"
        );
        assert_eq!(fix_all(source).text, source, "{source:?}");
    }
    // A line with no Mermaid label keeps the fix of its error.
    for source in [
        "L --> C{Classifier}\n",
        "A --> B --> C\n",
        "A - b --> C{x}\n",
    ] {
        assert_ne!(fix_all(source).text, source, "{source:?}");
    }
}

#[test]
fn a_mermaid_label_in_a_chain_does_not_split_the_name() {
    for source in [
        "A -->|yes| B --> C\n",
        "A -->|yes| B --> C --> D\n",
        "A -- yes --> B --> C\n",
    ] {
        // The fix may leave the line as written. It may not split the chain
        // into lines that name `|yes| B`.
        let fixed = fix_all(source);
        if fixed.text == source {
            continue;
        }
        let model = lower(&parse(&fixed.text).tree);
        let names: Vec<&str> = model.things.iter().map(|t| t.name.as_str()).collect();
        assert!(
            names.contains(&"B") && names.iter().all(|n| !n.contains('|')),
            "{source:?} became {:?}",
            fixed.text
        );
    }
}

/// The one W0112 of `source`, and the codes of the whole check.
fn foreign(source: &str) -> (Diagnostic, Vec<&'static str>) {
    let diagnostics = check(source);
    let found = codes(&diagnostics);
    let warning = diagnostics
        .into_iter()
        .find(|d| d.code == "W0112")
        .unwrap_or_else(|| panic!("no W0112 for {source:?}: {found:?}"));
    (warning, found)
}

#[test]
fn a_mermaid_arrow_with_no_form_gives_w0112_and_no_lone_thing() {
    for arrow in [
        "<->", "<-->", "-.->", "-..->", "==>", "===>", "---", "----", "--x", "--o", "~~~",
    ] {
        let source = format!("A {arrow} B\n");
        let (_, found) = foreign(&source);
        assert_eq!(found, ["W0112"], "{arrow}");
        let model = lower(&parse(&source).tree);
        assert_eq!(model.things.len(), 2, "{arrow}");
        assert_eq!(model.links.len(), 1, "{arrow}");
        assert_eq!(model.rules.len(), 0, "{arrow} states a rule");
    }
}

#[test]
fn a_two_way_arrow_gets_a_suggested_fix_with_two_links() {
    for source in ["A <-> B\n", "A <--> B\n"] {
        let (warning, _) = foreign(source);
        let fix = warning.fix.expect("a fix");
        assert_eq!(fix.confidence, Confidence::Suggested);
        assert_eq!(fix.apply(source), "A -> B\nB -> A\n");
    }
    let (warning, _) = foreign("  Web, App <-> \"API gateway\" : sync;\n");
    assert_eq!(
        warning
            .fix
            .expect("a fix")
            .apply("  Web, App <-> \"API gateway\" : sync;\n"),
        "  Web, App -> \"API gateway\": sync\n  \"API gateway\" -> Web, App: sync;\n"
    );
}

#[test]
fn a_two_way_arrow_that_cannot_split_cleanly_has_no_fix() {
    for source in ["A <-> B ?\n", "A <-> B @ a.md:3\n", "G { A <-> B }\n"] {
        let (warning, _) = foreign(source);
        assert!(warning.fix.is_none(), "{source:?}");
    }
}

#[test]
fn a_dotted_or_thick_arrow_gets_a_suggested_fix_that_writes_the_arrow() {
    for (source, fixed) in [
        ("A -.-> B\n", "A -> B\n"),
        ("A ==> B: pay\n", "A -> B: pay\n"),
        ("A -.->|yes| B\n", "A -> B: yes\n"),
        ("A ==>|yes| B\n", "A -> B: yes\n"),
        ("A -.-> B;\n", "A -> B\n"),
        // BUG-250: the lexer reads `.->` as the end of a name and `->`.
        ("A -. ok .-> B\n", "A -> B: ok\n"),
        ("A -. not now ..-> B;\n", "A -> B: not now\n"),
        ("A, C -. ok.-> B\n", "A, C -> B: ok\n"),
        ("A -.x.-> B, C\n", "A -> B, C: x\n"),
        // The form that `fmt` writes for a dotted label.
        ("A -. ok . -> B\n", "A -> B: ok\n"),
    ] {
        let (warning, found) = foreign(source);
        assert_eq!(found, ["W0112"], "{source:?}");
        let fix = warning.fix.expect("a fix");
        assert_eq!(fix.confidence, Confidence::Suggested);
        assert_eq!(fix.apply(source), fixed);
        assert_eq!(codes(&check(fixed)), [] as [&str; 0]);
    }
}

// BUG-250: `A -. ok .-> B` stated a link from a thing named `A -. ok .`
// with no diagnostic.
#[test]
fn a_dotted_label_says_what_horsegirl_reads() {
    for source in ["A -. ok .-> B\n", "A -. ok . -> B\n"] {
        let (warning, _) = foreign(source);
        assert!(
            warning.message.contains("a thing named `A -. ok .`"),
            "{source:?}: {}",
            warning.message
        );
    }
    // A second label leaves no place to move the first one to.
    let (warning, found) = foreign("A -. ok .-> B: no\n");
    assert_eq!(found, ["W0112"]);
    assert!(warning.fix.is_none());
    // A name that only holds `-.` is a name.
    for source in [
        "x -.y -> B\n",
        "x -. y -> B\n",
        "A -. -> B\n",
        "-. ok .-> B\n",
    ] {
        assert_eq!(codes(&check(source)), [] as [&str; 0], "{source:?}");
    }
}

// The formatter writes `A -. ok .-> B` as `A -. ok . -> B`. The line still
// states a thing named `A -. ok .`, so it keeps its warning.
#[test]
fn a_formatted_dotted_label_keeps_its_warning() {
    for source in ["A -. ok .-> B\n", "A -.ok.-> B\n", "A -. a b ..-> B, C\n"] {
        let formatted = horsegirl_core::format::format(source).expect("the line formats");
        let (_, found) = foreign(&formatted);
        assert_eq!(found, ["W0112"], "{source:?} became {formatted:?}");
    }
}

#[test]
fn an_arrow_with_no_arrowhead_says_so_and_has_no_fix() {
    for arrow in ["---", "--o", "~~~"] {
        let (warning, _) = foreign(&format!("A {arrow} B\n"));
        assert!(warning.fix.is_none(), "{arrow}");
        assert!(warning.message.contains(arrow));
    }
    let (warning, _) = foreign("A --- B\n");
    assert!(warning.message.contains("no arrowhead"));
}

#[test]
fn a_cross_arrow_is_not_the_cross_rule() {
    let source = "A --x B\nC -x D\n";
    let model = lower(&parse(source).tree);
    assert_eq!(model.links.len(), 1);
    assert_eq!(model.rules.len(), 1);
    assert_eq!(codes(&check(source)), ["W0112"]);
}

#[test]
fn a_name_that_holds_a_mermaid_arrow_stays_a_name() {
    for source in ["A--xB -> C\n", "A -> x--o\n", "A -> --xB\n"] {
        assert_eq!(codes(&check(source)), [] as [&str; 0], "{source:?}");
    }
}

#[test]
fn the_formatter_keeps_an_arrow_with_no_form() {
    let source = "A   <->   B\n";
    assert_eq!(
        horsegirl_core::format::format(source),
        Ok("A <-> B\n".to_owned())
    );
}

#[test]
fn a_mermaid_text_on_a_link_with_a_foreign_arrow_moves_to_the_label() {
    // The line has one label and no comma, so it is no E0011. The things are
    // `A` and `B`, and the label is the text between the marks.
    for source in [
        "A -- yes --- B\n",
        "A -- yes --x B\n",
        "A -- yes --o B\n",
        "A == yes ==> B\n",
    ] {
        let found = codes(&check(source));
        assert!(!found.contains(&"E0011"), "{source:?}: {found:?}");
        assert!(found.contains(&"W0112"), "{source:?}: {found:?}");
    }
    // The suggested fix moves the text, and the things are `A` and `B`.
    for source in ["A -- yes --- B\n", "A -- yes --x B\n", "A -- yes --o B\n"] {
        let fixed = with_moved_label(source);
        let model = lower(&parse(&fixed).tree);
        let names: Vec<&str> = model.things.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["A", "B"], "{source:?} became {fixed:?}");
        assert_eq!(model.links[0].labels, ["yes"], "{source:?}");
    }
    // The suggested fix of a thick arrow writes the link and keeps the label.
    let source = "A == yes ==> B\n";
    let (warning, _) = foreign(source);
    let fix = warning.fix.expect("the warning suggests a fix");
    assert_eq!(fix.apply(source), "A -> B: yes\n");
    // A second label or a comma still cannot move.
    let found = codes(&check("A -- yes, no --- B\n"));
    assert!(found.contains(&"E0011"), "{found:?}");
}

#[test]
fn a_double_equals_before_a_plain_arrow_stays_in_the_name() {
    // `==` opens label text only before a thick arrow.
    for source in [
        "count == 0 --> Reset\n",
        "x == 1, y --> Z\n",
        "A == yes --> B: no\n",
    ] {
        let found = codes(&check(source));
        assert!(!found.contains(&"E0011"), "{source:?}: {found:?}");
    }
    let source = "count == 0 --> Reset\n";
    let fixed = fix_all(source);
    assert_eq!(fixed.text, "count == 0 -> Reset\n");
    let model = lower(&parse(source).tree);
    assert_eq!(model.things[0].name, "count == 0");
}

#[test]
fn a_foreign_arrow_word_with_no_name_before_it_stays_a_name() {
    for source in ["---\n", "A -> ---\n", "--- \n", "~~~\n"] {
        let found = codes(&check(source));
        assert!(
            !found.contains(&"E0006") && !found.contains(&"W0112"),
            "{source:?}: {found:?}"
        );
    }
    let model = lower(&parse("A -> ---\n").tree);
    assert_eq!(model.things.len(), 2);
    assert_eq!(model.links.len(), 1);
}

#[test]
fn a_foreign_arrow_with_no_name_after_it_names_the_arrow() {
    let found = check("A ---\n");
    let error = found.iter().find(|d| d.code == "E0006").expect("E0006");
    assert!(error.message.contains("Mermaid arrow"), "{}", error.message);
}

#[test]
fn a_story_inside_a_story_is_an_error_with_no_fix() {
    let source = "story s {\n  A -> B\n  story t {\n    B -> C\n  }\n}\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["E0012"]);
    let (error, text) = only(source, &diagnostics, "E0012");
    assert_eq!(text, "story t");
    assert!(error.fix.is_none());
    assert!(
        error.message.contains("inside the story `s`")
            && error
                .message
                .contains("A story holds links only, at the top level"),
        "{}",
        error.message
    );
}

#[test]
fn a_story_inside_the_braces_of_a_group_is_an_error_with_no_fix() {
    let source = "X -> G\nG {\n  story t { A -> B }\n}\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["E0012"]);
    let (error, text) = only(source, &diagnostics, "E0012");
    assert_eq!(text, "story t");
    assert!(error.fix.is_none());
    assert!(
        error.message.contains("inside the braces of `G`"),
        "{}",
        error.message
    );
}

#[test]
fn two_stories_with_one_name_are_an_error_that_names_both_lines() {
    let source = "story s {\n  A -> B\n}\nstory s {\n  B -> C\n}\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["E0013"]);
    let (error, text) = only(source, &diagnostics, "E0013");
    assert_eq!(text, "story s");
    assert_eq!(error.span.start, 21);
    assert!(error.fix.is_none());
    assert!(
        error.message.contains("line 1 and line 4"),
        "{}",
        error.message
    );
}

#[test]
fn a_list_in_a_story_gives_no_diagnostic() {
    // ADR-184: the list expands into steps, which tests/model.rs holds.
    assert_eq!(check("story s {\n  A, B -> C\n  C -> D, E\n}\n"), []);
}

#[test]
fn a_fact_in_a_story_is_a_warning_and_stays_a_fact() {
    for (line, kind) in [
        ("A { owner: X }", "is no link"),
        ("A: note", "is a fact"),
        ("A -x C", "is a rule"),
        ("C", "is no link"),
    ] {
        let source = format!("story s {{\n  A -> B\n  {line}\n}}\nA -> C\n");
        let diagnostics = check(&source);
        let (warning, text) = only(&source, &diagnostics, "W0012");
        assert_eq!(text, line);
        assert!(warning.fix.is_none());
        assert!(
            warning.message.contains(kind) && warning.message.contains("story `s`"),
            "{}",
            warning.message
        );
    }
    // The fact holds, as if it were written outside the story.
    let model = lower(&parse("story s {\n  A -> B\n  A { owner: X }\n}\n").tree);
    assert_eq!(model.owners(), ["X"]);
}

#[test]
fn a_show_line_in_a_story_is_a_warning() {
    let source = "story s {\n  A -> B\n  show flow\n}\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["W0012"]);
    let (warning, text) = only(source, &diagnostics, "W0012");
    assert_eq!(text, "show flow");
    assert!(
        warning.message.contains("is no link") && warning.message.contains("story `s`"),
        "{}",
        warning.message
    );
}

#[test]
fn a_line_in_a_nested_story_names_the_story_that_holds_it() {
    let source = "story s {\n  A -> B\n  story t {\n    C { owner: X }\n    C -> D\n  }\n}\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["E0012", "W0012"]);
    let (warning, text) = only(source, &diagnostics, "W0012");
    assert_eq!(text, "C { owner: X }");
    assert!(
        warning.message.contains("story `s`") && !warning.message.contains("story `t`"),
        "{}",
        warning.message
    );
    // In the braces of a group, a nested story holds no story, so its lines
    // give no W0012.
    let source = "X -> G\nG {\n  story t {\n    A { owner: X }\n    A -> B\n  }\n}\n";
    assert_eq!(codes(&check(source)), ["E0012"]);
}

// 0073: a `where` clause that matches nothing would draw an empty picture.
#[test]
fn where_with_an_unknown_value_lists_the_values_of_its_field() {
    let source = CHECKOUT.replace("show flow", "show flow where owner is Nobody");
    let diagnostics = check(&source);
    assert_eq!(codes(&diagnostics), ["E0304"]);
    let (error, text) = only(&source, &diagnostics, "E0304");
    assert_eq!(text, "Nobody");
    assert!(
        error.message.contains(
            "The values of `owner` in this file are: `Apps`, `Platform`, `Commerce`, `Growth`, `External`."
        ),
        "{}",
        error.message
    );
}

#[test]
fn where_with_an_unknown_field_lists_the_fields_of_the_file() {
    let source = CHECKOUT
        .replace(
            "Email provider { owner: External }",
            "Email provider { owner: External, tier: 2 }",
        )
        .replace("show flow", "show flow where team is Commerce");
    let diagnostics = check(&source);
    assert_eq!(codes(&diagnostics), ["E0304"]);
    let (error, text) = only(&source, &diagnostics, "E0304");
    assert_eq!(text, "team");
    assert!(
        error
            .message
            .contains("The fields of this file are: `owner`, `tier`."),
        "{}",
        error.message
    );
}

#[test]
fn where_in_a_file_with_no_fact_says_how_to_state_one() {
    let source = "A -> B\nshow flow where owner is X\n";
    let diagnostics = check(source);
    let (error, text) = only(source, &diagnostics, "E0304");
    assert_eq!(text, "owner");
    assert!(
        error.message.contains("states no fact"),
        "{}",
        error.message
    );
}

#[test]
fn where_folds_only_what_it_selects() {
    // 70 things would fold, and the 3 that state the fact fit the budget.
    let mut source = String::from("show flow where owner is A\n");
    for i in 0..70 {
        writeln!(source, "N{i} -> N{}", i + 1).unwrap();
    }
    source.push_str("G { N0, N1, N2 }\nN0, N1, N2 { owner: A }\n");
    assert!(codes(&check(&source)).iter().all(|&code| code != "N0300"));
    assert!(codes(&check(&source.replace(" where owner is A", ""))).contains(&"N0300"));
}

#[test]
fn a_dashed_label_with_a_reserved_character_gets_no_quote_fix() {
    for line in ["A -- yes: no --> B\n", "A -- x@y --> B\n"] {
        let fixed = fix_all(line);
        let model = lower(&parse(&fixed.text).tree);
        let bad: Vec<_> = model
            .things
            .iter()
            .filter(|t| t.name.contains(" -- "))
            .map(|t| t.name.clone())
            .collect();
        assert!(bad.is_empty(), "{line:?} became {:?}", fixed.text);
        let codes: Vec<_> = parse(line).diagnostics.iter().map(|d| d.code).collect();
        assert!(codes.contains(&"E0011"), "{line:?} gave {codes:?}");
    }
}

// 0185: a lens that draws a story must name a story that the file has.
#[test]
fn show_of_a_name_that_is_no_story_lists_the_stories() {
    let source = format!("{CHECKOUT}show sequence of nothing\n");
    let diagnostics = check(&source);
    assert_eq!(codes(&diagnostics), ["E0303"]);
    let (error, text) = only(&source, &diagnostics, "E0303");
    assert_eq!(text, "nothing");
    assert!(error.message.contains("`checkout`"), "{}", error.message);
    assert!(error.fix.is_none());
}

#[test]
fn show_of_a_story_lens_in_a_file_with_no_story_says_so() {
    for lens in ["sequence", "lanes"] {
        let source = format!("A -> B\nshow {lens} of nothing\n");
        let diagnostics = check(&source);
        assert_eq!(codes(&diagnostics), ["E0303"], "{lens}");
        let (error, _) = only(&source, &diagnostics, "E0303");
        assert!(error.message.contains("no story"), "{}", error.message);
        assert!(error.message.contains("story <name>"), "{}", error.message);
    }
}

#[test]
fn show_of_a_thing_for_a_lens_that_draws_no_story_gives_no_e0303() {
    let source = "A -> B\nshow rings from Nothing\n";
    assert!(!codes(&check(source)).contains(&"E0303"));
}

// 0185: a story holds links, so the quotes go round the name and not the value.
#[test]
fn the_fix_for_a_colon_in_a_story_quotes_the_left_side_of_the_link() {
    let fixed = |source: &str| {
        let diagnostics = check(source);
        let error = diagnostics.iter().find(|d| d.code == "E0004");
        let error = error.unwrap_or_else(|| panic!("an E0004 in {source}"));
        let fix = error.fix.as_ref().expect("a fix");
        assert_eq!(fix.confidence, Confidence::Safe);
        let mut text = source.to_owned();
        for edit in fix.edits.iter().rev() {
            text.replace_range(edit.span.clone(), &edit.text);
        }
        text
    };
    assert_eq!(
        fixed("story s {\n  Sensors: wind -> Hub\n}\n"),
        "story s {\n  \"Sensors: wind\" -> Hub\n}\n"
    );
    assert_eq!(
        fixed("story s {\n  A, Sensors: wind -> Hub\n}\n"),
        "story s {\n  A, \"Sensors: wind\" -> Hub\n}\n"
    );
    assert_eq!(
        fixed("story s {\n  Sensors: wind, B -> Hub\n}\n"),
        "story s {\n  \"Sensors: wind\", B -> Hub\n}\n"
    );
    assert_eq!(
        fixed("story s {\n  Sensors: wind, Pumps: oil -> Hub\n}\n"),
        "story s {\n  \"Sensors: wind\", Pumps: oil -> Hub\n}\n"
    );
    assert_eq!(
        fixed("story s {\n  A -> B\n  Hub {\n    note: wind -> Hub\n  }\n}\n"),
        "story s {\n  A -> B\n  Hub {\n    note: \"wind -> Hub\"\n  }\n}\n"
    );
    assert_eq!(
        fixed("story s {\n  A -> B\n  group g {\n    note: wind -> Hub\n  }\n}\n"),
        "story s {\n  A -> B\n  group g {\n    note: \"wind -> Hub\"\n  }\n}\n"
    );
    assert_eq!(
        fixed("group {\n  Sensors: wind -> Hub\n}\n"),
        "group {\n  Sensors: \"wind -> Hub\"\n}\n"
    );
}

// A sequence of a story with no step would be an empty picture.
#[test]
fn show_sequence_of_a_story_with_no_step_gives_e0301() {
    let source = "A -> B\nstory s {\n}\nshow sequence of s\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["E0301"]);
    let (error, text) = only(source, &diagnostics, "E0301");
    assert_eq!(text, "s");
    assert!(error.message.contains("has no step"), "{}", error.message);
}

// A step is drawn when `where` keeps both of its things.
#[test]
fn a_where_clause_that_keeps_no_step_of_the_story_gives_e0304() {
    for source in [
        "A { owner: x }\nB { owner: y }\nstory s {\n  A -> B\n}\nshow sequence of s where owner is y\n",
        "A, B { owner: x }\nC\nstory s {\n  A -> C: one\n  C -> A: two\n}\nshow sequence of s where owner is x\n",
    ] {
        let diagnostics = check(source);
        let (error, text) = only(source, &diagnostics, "E0304");
        assert!(text.starts_with("owner is "), "{text}");
        assert!(error.message.contains("keeps no step"), "{}", error.message);
    }
    let kept = "A { owner: x }\nB { owner: x }\nstory s {\n  A -> B\n}\nshow sequence of s where owner is x\n";
    assert_eq!(codes(&check(kept)), Vec::<&str>::new());
}

// A picture draws one story, so a story lens names it with `of`.
#[test]
fn show_sequence_with_no_of_names_the_story_to_draw() {
    let source = CHECKOUT.replace("show flow", "show sequence");
    let diagnostics = check(&source);
    assert_eq!(codes(&diagnostics), ["E0303"]);
    let (error, text) = only(&source, &diagnostics, "E0303");
    assert_eq!(text, "sequence");
    assert!(
        error.message.contains("Write `show sequence of checkout`"),
        "{}",
        error.message
    );
    let fix = error.fix.as_ref().unwrap();
    assert_eq!(fix.confidence, Confidence::Safe);
    let fixed = fix_all(&source).text;
    assert!(fixed.ends_with("show sequence of checkout\n"), "{fixed}");
    assert!(check(&fixed).is_empty(), "{:?}", check(&fixed));
}

#[test]
fn show_sequence_with_no_of_and_two_stories_suggests_the_first() {
    let source = "story a b {\n  A -> B\n}\nstory c {\n  C -> D\n}\nshow sequence\n";
    let diagnostics = check(source);
    let (error, _) = only(source, &diagnostics, "E0303");
    assert!(error.message.contains("`a b`, `c`"), "{}", error.message);
    let fix = error.fix.as_ref().unwrap();
    assert_eq!(fix.confidence, Confidence::Suggested);
    assert_eq!(fix.edits[0].text, " of a b");
}

// A bare name after `of` ends before `where` or `at depth`, so the safe fix
// quotes a story name that holds one, and the fixed file has no error.
#[test]
fn the_fix_for_show_sequence_quotes_a_story_name_that_starts_a_clause() {
    for (name, quoted) in [
        ("pay where ok", "\"pay where ok\""),
        ("a at depth 1", "\"a at depth 1\""),
        ("x of y", "\"x of y\""),
        ("a\u{a0}where b", "\"a\u{a0}where b\""),
        ("a\twhere b", "\"a\twhere b\""),
        (
            "a\u{3000}at\u{2003}depth 1",
            "\"a\u{3000}at\u{2003}depth 1\"",
        ),
        ("a at b", "a at b"),
    ] {
        let source = format!("story \"{name}\" {{\n  A -> B\n}}\nshow sequence\n");
        let diagnostics = check(&source);
        let (error, _) = only(&source, &diagnostics, "E0303");
        assert_eq!(error.fix.as_ref().unwrap().confidence, Confidence::Safe);
        let fixed = fix_all(&source).text;
        assert!(
            fixed.ends_with(&format!("show sequence of {quoted}\n")),
            "{fixed}"
        );
        assert!(check(&fixed).is_empty(), "{name}: {:?}", check(&fixed));
    }
}

// 0239: a link that is no step of a drawn story is left out of a sequence, so
// W0110 still reports it.
#[test]
fn a_link_that_is_no_step_still_gives_w0110_in_a_sequence() {
    let source = "G { X }\nG -> X\nstory s {\n  A -> X\n}\nshow sequence of s\n";
    let diagnostics = check(source);
    assert_eq!(codes(&diagnostics), ["W0110"]);
    let (_, text) = only(source, &diagnostics, "W0110");
    assert_eq!(text, "G -> X");
}

// 0239: the text after `where` in E0304 is text that parses.
#[test]
fn e0304_writes_a_quoted_value_with_its_quotes() {
    let source = "A { team: \"x, y\" }\nB { team: z }\nstory s {\n  A -> B\n}\nshow sequence of s where team is \"x, y\"\n";
    let diagnostics = check(source);
    let (error, _) = only(source, &diagnostics, "E0304");
    assert!(
        error
            .message
            .contains("`where team is \"x, y\"` keeps no step"),
        "{}",
        error.message
    );
    assert!(
        error.message.contains("`team: \"x, y\"`"),
        "{}",
        error.message
    );
    let unknown = "A { team: z }\nB { team: z }\nstory s {\n  A -> B\n}\nshow sequence of s where team is \"x, y\"\n";
    let diagnostics = check(unknown);
    let (error, _) = only(unknown, &diagnostics, "E0304");
    assert!(
        error.message.contains("`team: \"x, y\"`"),
        "{}",
        error.message
    );
    let listed = "A { team: z }\nB { team: z }\nC { team: \"x, y\" }\nC -> A\nstory s {\n  A -> B\n}\nshow sequence of s where team is \"q, r\"\n";
    let diagnostics = check(listed);
    let (error, _) = only(listed, &diagnostics, "E0304");
    assert!(
        error.message.contains("are: `z`, `\"x, y\"`."),
        "{}",
        error.message
    );
}

// 0239: a fix for `show sequence` with no `of` must name a story that has a
// step, or the fixed file gives E0301.
#[test]
fn the_e0303_fix_skips_a_story_with_no_step() {
    let source = "story a {\n}\nstory b {\n  A -> B\n}\nshow sequence\n";
    let diagnostics = check(source);
    let (error, _) = only(source, &diagnostics, "E0303");
    assert_eq!(error.fix.as_ref().unwrap().edits[0].text, " of b");
    let fixed = error.fix.as_ref().unwrap().apply(source);
    assert!(fixed.ends_with("show sequence of b\n"), "{fixed}");
    assert!(check(&fixed).is_empty(), "{:?}", check(&fixed));
}

// 0239: a story name that holds a clause word is written in quotes after `of`.
#[test]
fn the_e0303_unknown_name_message_quotes_the_stories() {
    let source = "story \"pay where ok\" {\n  A -> B\n}\nshow sequence of pay\n";
    let diagnostics = check(source);
    let (error, _) = only(source, &diagnostics, "E0303");
    assert!(
        error.message.contains("`\"pay where ok\"`"),
        "{}",
        error.message
    );
}

// BUG-228: `A -- p --> B` names a thing `A -- p`, and `A -->|q| C` names a
// thing `|q| C`. A fix that writes a label would change the model, so the
// note says what horsegirl reads and only suggests the fix.
#[test]
#[cfg(not(target_family = "wasm"))]
fn a_dashed_or_piped_label_is_a_suggested_fix_and_the_safe_fixes_keep_the_model() {
    for (source, canonical) in [
        ("A -- p --> B\n", "A -> B: p\n"),
        ("A -->|q| C\n", "A -> C: q\n"),
    ] {
        let diagnostics = check(source);
        let (note, _) = only(source, &diagnostics, "N0101");
        assert!(
            note.message.contains("part of a name"),
            "{source:?}: {}",
            note.message
        );
        let fix = note.fix.as_ref().expect("the note carries a fix");
        assert_eq!(fix.confidence, Confidence::Suggested, "{source:?}");
        assert_eq!(fix.apply(source), canonical, "{source:?}");
        assert_eq!(fix_all(source).text, source, "{source:?}");
        same_model_after_fix(source, source);
    }
}
