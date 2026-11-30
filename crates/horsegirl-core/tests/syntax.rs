//! The parser against the reference file, the corpus and bad input.

use horsegirl_core::syntax::{Confidence, Diagnostic, Element, Fix, Node, NodeKind, parse};

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const CHECKOUT_TREE: &str = include_str!("checkout.tree");

/// The tree of `source` as text, and the code of each diagnostic.
fn read(source: &str) -> (String, Vec<&'static str>) {
    let parse = parse(source);
    assert_eq!(parse.tree.to_string(), source, "the tree lost a byte");
    let codes = parse.diagnostics.iter().map(|d| d.code).collect();
    (format!("{:?}", parse.tree), codes)
}

/// The one diagnostic of `source`.
fn only(source: &str) -> Diagnostic {
    let mut diagnostics = parse(source).diagnostics;
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    diagnostics.remove(0)
}

/// The source after the fix of its one diagnostic.
fn fixed(source: &str) -> String {
    let fix = only(source).fix.expect("the diagnostic carries a fix");
    fix.apply(source)
}

/// The bytes that the edits of a fix write.
fn fix_len(fix: &Fix) -> usize {
    fix.edits.iter().map(|edit| edit.text.len()).sum()
}

fn kinds(node: &Node<'_>) -> Vec<NodeKind> {
    let nodes = node.children.iter().filter_map(|child| match child {
        Element::Node(node) => Some(node.kind),
        Element::Token(_) => None,
    });
    nodes.collect()
}

#[test]
fn the_reference_file_parses_into_the_expected_tree() {
    let (tree, codes) = read(CHECKOUT);
    assert!(tree == CHECKOUT_TREE, "the tree moved; it is now:\n{tree}");
    assert_eq!(codes, [""; 0]);
}

#[test]
fn a_story_parses_with_no_diagnostic() {
    // W0010 said that stories arrive in v0.2. They have, so it is not given.
    let (tree, codes) = read("story checkout {\n  A -> B: pay\n}\nshow flow\n");
    assert_eq!(codes, [""; 0]);
    assert!(tree.contains("Story"), "{tree}");
}

// The corpus is 239 files, and the WebAssembly tests get no directory to
// read. The reference file above covers that target.
#[cfg(not(target_family = "wasm"))]
#[test]
fn every_file_in_the_corpus_prints_back_byte_for_byte() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let mut flowcharts = 0;
    let mut horse = 0;
    for directory in [
        "corpus/flowcharts",
        "examples",
        "spikes/layered-layout/corpus",
    ] {
        let mut paths: Vec<_> = std::fs::read_dir(format!("{root}/{directory}"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        paths.sort();
        for path in paths {
            let source = std::fs::read_to_string(&path).unwrap();
            let parse = parse(&source);
            assert!(
                parse.tree.to_string() == source,
                "{} changed",
                path.display()
            );
            match path.extension().and_then(|e| e.to_str()) {
                Some("mmd") => flowcharts += 1,
                // A horsegirl file in this repository has no error. A Mermaid
                // file has many, and it still prints back.
                Some("horse") => {
                    let errors: Vec<_> = parse
                        .diagnostics
                        .iter()
                        .filter(|d| d.code.starts_with('E'))
                        .collect();
                    assert!(errors.is_empty(), "{}: {errors:?}", path.display());
                    horse += 1;
                }
                _ => {}
            }
        }
    }
    assert_eq!((flowcharts, horse), (239, 11));
}

#[test]
fn three_bad_lines_give_three_errors_and_the_good_lines_still_parse() {
    let source = "\
Web app -> API gateway
owner: Commerce
API gateway -> Orders: create
Orders -> -> Payments
Services { Orders, Payments }
Payments -> Notify -> Events
show flow
";
    let parse = parse(source);
    let found: Vec<_> = parse
        .diagnostics
        .iter()
        .map(|d| (d.code, source[..d.span.start].matches('\n').count() + 1))
        .collect();
    // Each diagnostic is paired with its line, counted from 1.
    assert_eq!(found, [("E0009", 2), ("E0006", 4), ("E0010", 6)]);
    assert_eq!(
        kinds(&parse.tree),
        [
            NodeKind::Link,
            NodeKind::Error,
            NodeKind::Link,
            NodeKind::Error,
            NodeKind::Things,
            NodeKind::Error,
            NodeKind::Show,
        ]
    );
    let (tree, _) = read(source);
    assert!(tree.contains("Label \"create\""), "{tree}");
    assert!(tree.contains("Lens \"flow\""), "{tree}");
}

#[test]
fn a_quoted_name_holds_reserved_characters() {
    let (tree, codes) =
        read("\"Sensors: wind\", \"a -> b\" -> \"Hub, main\": \"GET /users/{id}\"\n");
    assert_eq!(codes, [""; 0]);
    assert_eq!(
        tree,
        "\
File
  Link
    Names
      Name \"\\\"Sensors: wind\\\"\"
      Comma \",\"
      Name \"\\\"a -> b\\\"\"
    Arrow \"->\"
    Names
      Name \"\\\"Hub, main\\\"\"
    Colon \":\"
    Label \"\\\"GET /users/{id}\\\"\"
"
    );
}

// ADR-119: a name or a value that needs quotes and lacks them is an error
// whose fix adds the quotes.
#[test]
fn a_name_or_a_value_that_needs_quotes_gets_them_from_the_fix() {
    for (source, repaired) in [
        ("Sensors: wind -> Hub", "\"Sensors: wind\" -> Hub"),
        (
            "A, up:Disease { owner: X }",
            "A, \"up:Disease\" { owner: X }",
        ),
        (
            "wally { note: install, list }",
            "wally { note: \"install, list\" }",
        ),
        (
            "api { note: django :8000 }",
            "api { note: \"django :8000\" }",
        ),
        ("api {\n  note: a -> b\n}", "api {\n  note: \"a -> b\"\n}"),
        ("A -> B: returns {id}", "A -> B: \"returns {id}\""),
        // `@` and a brace end a bare name too. An arrow after them is the
        // first arrow of its line.
        (
            "Renderer PixiJS / @pixi/react",
            "\"Renderer PixiJS / @pixi/react\"",
        ),
        (
            "Renderer PixiJS / @pixi/react -> B",
            "\"Renderer PixiJS / @pixi/react\" -> B",
        ),
        (
            "A -> Renderer PixiJS / @pixi/react",
            "A -> \"Renderer PixiJS / @pixi/react\"",
        ),
        ("@pixi/react, A -> B", "\"@pixi/react\", A -> B"),
        (
            "A -> B: email bob@example.com",
            "A -> B: \"email bob@example.com\"",
        ),
        (
            "A -> B: mail bob@example.com ? @ a.rs:3",
            "A -> B: \"mail bob@example.com\" ? @ a.rs:3",
        ),
        (
            "A { mail: bob@example.com, owner: X }",
            "A { mail: \"bob@example.com\", owner: X }",
        ),
        // A citation is `@ path:line` after a space. A path with no line
        // number is not one.
        ("A -> B @ src/app.ts", "A -> \"B @ src/app.ts\""),
        ("A @ a.rs:3 -> B", "\"A @ a.rs:3\" -> B"),
        ("A {x} -> B", "\"A {x}\" -> B"),
        ("A, GET /users/{id} -x B", "A, \"GET /users/{id}\" -x B"),
        // A block is not a part of a name. The quotes end before a `{` that
        // does not close on its line, and before a group or a block of facts.
        (
            "Renderer @pixi/react {\n  owner: Web\n}",
            "\"Renderer @pixi/react\" {\n  owner: Web\n}",
        ),
        ("Team @pixi {\n  A\n}", "\"Team @pixi\" {\n  A\n}"),
        ("Team@x { A, B }", "\"Team@x\" { A, B }"),
        ("@pixi/react { A, B }", "\"@pixi/react\" { A, B }"),
        ("Team@x { A -> B }", "\"Team@x\" { A -> B }"),
        ("Team: x {\n  A\n}", "\"Team: x\" {\n  A\n}"),
        // A group with one part is a group too. The name needs its quotes in
        // any case, so the block stays outside them.
        ("Team@x { A }", "\"Team@x\" { A }"),
        ("Team @pixi/react { Web }", "\"Team @pixi/react\" { Web }"),
        ("A, B@x { C }", "A, \"B@x\" { C }"),
        // Braces with no space before them are characters of the name.
        ("GET@v1 /users/{id} -> B", "\"GET@v1 /users/{id}\" -> B"),
        ("A {x} @y -> B", "\"A {x} @y\" -> B"),
        // A quote that touches `-x` would be a character of that word.
        ("A -x@pixi/react", "A -x \"@pixi/react\""),
        // From BUG-134. A name ends at a comma, and an arrow after the comma
        // still makes the colon a character of the name.
        ("Sensors: wind, B -> Hub", "\"Sensors: wind\", B -> Hub"),
        // A value runs on past a comma until a fact follows, so one fix
        // quotes all of it.
        (
            "api { note: GET /users/{id}, list }",
            "api { note: \"GET /users/{id}, list\" }",
        ),
        (
            "A { note: install, list {x} }",
            "A { note: \"install, list {x}\" }",
        ),
        (
            "A { note: install, list {x}, owner: X }",
            "A { note: \"install, list {x}\", owner: X }",
        ),
        // The name after an arrow gets the same fix as the name before one.
        ("A -> GET /users/{id}", "A -> \"GET /users/{id}\""),
        ("A -x GET /users/{id}", "A -x \"GET /users/{id}\""),
    ] {
        assert_eq!(only(source).code, "E0004", "{source}");
        assert_eq!(fixed(source), repaired);
        assert_eq!(read(repaired).1, [""; 0], "{repaired}");
    }
    // The keyword of a story stays outside the quotes.
    let story = "story s@x {\n  A -> B\n}";
    assert_eq!(fixed(story), "story \"s@x\" {\n  A -> B\n}");
    assert_eq!(read(&fixed(story)).1, [""; 0]);
    let story = "story s@x { A -> B }";
    assert_eq!(fixed(story), "story \"s@x\" { A -> B }");
    assert_eq!(read(&fixed(story)).1, [""; 0]);
    let story = "story s@x { A }";
    assert_eq!(fixed(story), "story \"s@x\" { A }");
    assert_eq!(read(&fixed(story)).1, [""; 0]);
    // A colon in the name of a story takes the same fix.
    let story = "story s: x {\n  A -> B\n}";
    assert_eq!(fixed(story), "story \"s: x\" {\n  A -> B\n}");
    assert_eq!(read(&fixed(story)).1, [""; 0]);
    let story = "story checkout: card { A -> B }";
    assert_eq!(fixed(story), "story \"checkout: card\" { A -> B }");
    assert_eq!(read(&fixed(story)).1, [""; 0]);
    assert_eq!(fixed("story: x {\n  A\n}"), "\"story: x\" {\n  A\n}");
    // Without a block, `story` is a word of the name.
    assert_eq!(fixed("story s: x -> B"), "\"story s: x\" -> B");
    assert_eq!(fixed("story s@x -> B"), "\"story s@x\" -> B");
}

// Quotes around a group would make one thing of it and lose its parts, so a
// group before an arrow has no fix.
#[test]
fn a_group_or_an_open_block_is_never_quoted_into_a_name() {
    for source in [
        "Services { Orders, Payments } -> Postgres: save",
        "G{ A, B } -> C",
        "A -> B: x {\n}",
        "A -> B: x { a, b }",
        "A {\n  note: b {\n  }\n}",
    ] {
        let stray = only(source);
        assert_eq!(stray.code, "E0001", "{source}");
        assert_eq!(stray.fix, None, "{source}");
    }
    // From BUG-134: a brace with no space before it opens a group too.
    // Braces that hold one word are a group too when no arrow is on the
    // line, as in `Team {A}`.
    for (source, repaired) in [
        ("Team@x{ A }", "\"Team@x\"{ A }"),
        ("Team@x{A}", "\"Team@x\"{A}"),
        ("Team@x {A}", "\"Team@x\" {A}"),
        ("A, Team@x {A}", "A, \"Team@x\" {A}"),
        ("X {\n  Team@x {A}\n}", "X {\n  \"Team@x\" {A}\n}"),
    ] {
        assert_eq!(only(source).code, "E0004", "{source}");
        assert_eq!(fixed(source), repaired, "{source}");
        assert_eq!(read(repaired).1, [""; 0], "{repaired}");
    }
    // A block cannot follow a link. The name still gets its quotes, and the
    // fix leaves the brace outside them for the next message.
    for (source, repaired) in [
        ("A -> B @x {\n}", "A -> \"B @x\" {\n}"),
        ("A -> B@x { C }", "A -> \"B@x\" { C }"),
    ] {
        assert_eq!(fixed(source), repaired);
        assert_eq!(only(repaired).code, "E0001");
    }
}

// From BUG-140: after an arrow, a colon starts the label. The fix for a
// target quotes the name and leaves the label outside. A name that holds a
// colon is written in quotes, and then it has no fix.
#[test]
fn a_quote_fix_for_a_target_leaves_the_label_outside() {
    for (source, repaired) in [
        ("A -> B@x: pay", "A -> \"B@x\": pay"),
        ("A@b -> C: pay", "\"A@b\" -> C: pay"),
        ("A -x C@y: no", "A -x \"C@y\": no"),
    ] {
        assert_eq!(only(source).code, "E0004", "{source}");
        assert_eq!(fixed(source), repaired, "{source}");
        assert_eq!(read(repaired).1, [""; 0], "{repaired}");
    }
    // A quoted name holds a colon with no fix.
    assert_eq!(read("A -> \"B: x\": pay").1, [""; 0]);
}

// Before or after an arrow, braces that hold one word and no space are
// characters of the name. Any other braces are a group, and a link cannot
// hold a group, so the arrow is the mistake and quotes are not the fix.
#[test]
fn braces_before_an_arrow_are_characters_only_around_one_word() {
    for (source, repaired) in [
        ("A {x} -> B", "\"A {x}\" -> B"),
        ("G{x} -> B", "\"G{x}\" -> B"),
        ("GET /users/{id} -> B", "\"GET /users/{id}\" -> B"),
        // A colon in the name takes another path through the parser. The
        // braces stay inside the quotes there too.
        ("a: b{c} -> D", "\"a: b{c}\" -> D"),
        ("x, a: b{c} -> D", "x, \"a: b{c}\" -> D"),
    ] {
        assert_eq!(fixed(source), repaired, "{source}");
        assert_eq!(read(repaired).1, [""; 0], "{repaired}");
    }
    // Braces after the comma belong to the next name, which gets its own fix
    // on the next run.
    assert_eq!(fixed("a: b, c{d} -> E"), "\"a: b\", c{d} -> E");
    for source in [
        "Services { Orders } -> Postgres",
        "Services {Orders, Payments} -> Postgres",
        "Services { Orders, Payments } -> Postgres",
        "G{ A } -> C",
        "G{ A, B } -> C",
        "G {} -> C",
    ] {
        let error = only(source);
        assert_eq!((error.code, error.fix), ("E0001", None), "{source}");
        assert_eq!(&source[error.span], "->", "{source}");
        // From BUG-167: the message says why, and what to do.
        assert!(
            error.message.contains("A link cannot hold a group")
                && error.message.contains("on its own line"),
            "{source}: {}",
            error.message
        );
    }
}

// A text in double quotes cannot hold a double quote, so the message says to
// remove it and does not say to add quotes.
#[test]
fn a_text_that_holds_a_double_quote_is_told_to_remove_it() {
    for (source, text) in [
        ("A { note: a \"b\" c }", "a \"b\" c"),
        ("A { note: x, \"y\" }", "x, \"y\""),
        ("A \"b\" -> C", "A \"b\""),
        ("A -> B \"c\"", "B \"c\""),
        ("A -> B: say \"hi\" {x}", "say \"hi\" {x}"),
    ] {
        let error = only(source);
        assert_eq!(error.code, "E0004", "{source}");
        assert_eq!(&source[error.span.clone()], text, "{source}");
        assert!(
            error.message.contains("Remove each double quote"),
            "{}",
            error.message
        );
        assert!(!error.message.contains("Write the"), "{}", error.message);
        assert_eq!(error.fix, None, "{source}");
    }
}

// A bare text holds a double quote. Only a character that needs quotes beside
// one is a mistake, and every kind of text gets the one message that says
// why: a text in double quotes cannot hold a double quote.
#[test]
fn a_bare_text_holds_a_double_quote() {
    for source in [
        "A -> B: x \"y\"",
        "A -> C: \"p\" q",
        "A -x B: say \"hi\"",
        "x\"y\" -> A",
        "A -> x\"y\"",
        "A, x\"y\" -> B",
        "A { note: x\"y\" }",
    ] {
        let (_, codes) = read(source);
        assert_eq!(codes, [""; 0], "{source}");
    }
    for source in [
        "A -> D: say \"hi\" {x}",
        "A -> D: say \"hi\" @x",
        "x\"y\"@z -> A",
        "A -> x\"y\" {z}",
        "A { note: x\"y\", z }",
    ] {
        let error = only(source);
        assert_eq!((error.code, error.fix), ("E0004", None), "{source}");
        assert!(
            error
                .message
                .contains("a text in double quotes cannot hold a double quote"),
            "{}",
            error.message
        );
        assert!(
            !error.message.contains("cannot hold one"),
            "{}",
            error.message
        );
    }
}

// A name in quotes needs no more quotes. The `@` after it is the mistake.
#[test]
fn a_bad_citation_after_a_quoted_name_is_not_told_to_use_quotes() {
    for source in ["\"A\" @x", "A -> \"B\" @x"] {
        let stray = only(source);
        assert_eq!(stray.code, "E0001", "{source}");
        assert!(
            stray.message.contains("not a citation"),
            "{}",
            stray.message
        );
    }
}

// Only a line that already holds an arrow has a second one.
#[test]
fn an_arrow_after_a_block_is_not_called_a_second_arrow() {
    for source in ["A { owner: X } -> B", "A {\n  B\n} -> C"] {
        let stray = only(source);
        assert_eq!(stray.code, "E0001", "{source}");
        assert!(!stray.message.contains("second"), "{}", stray.message);
        assert_eq!(stray.fix, None, "{source}");
    }
    let second = only("A -> B -> C");
    assert!(second.message.contains("second"), "{}", second.message);
}

// A megabyte of JSON on one line can reach `check` through the MCP tool. The
// lexer once read to the end of the line for every quote: 14 s for 320 KB.
// The WebAssembly target has no clock to hold the bound with.
#[cfg(not(target_family = "wasm"))]
#[test]
fn a_long_line_of_quoted_names_parses_in_linear_time() {
    for piece in [
        "\"\" ",
        "\"a\",",
        "\"a\" @ a:1 ? ",
        "A @b ",
        // Braces that do not close on the line. Each fact once quoted the
        // rest of the line in its message and in its fix: 5.7 GB for 240 KB.
        "{a: b {y} ",
        "A {a: b {x} ",
        "{A -> B: x {y} ",
        // A bad line once read its start again at each `{`.
        "{a: b {y} } ",
        "A @b {x} ",
        "{x} ",
        "A @ a\"b:1 ",
        "A @ a:1 @ \"b ",
    ] {
        linear(|scale| piece.repeat(scale * 15_000 / piece.len()));
    }
    // Past 64 levels the parser opens no block, so the braces of a line do
    // not pair the way the parser reads them. Each fact once quoted most of
    // the line in its fix: 4.7 GB for 480 KB.
    for piece in ["a@b {}{", "a@b{}{", "a@b {} {"] {
        linear(|scale| {
            let count = scale * 15_000 / piece.len();
            format!("{}{}", piece.repeat(count), "}".repeat(count))
        });
    }
    // A name once read its whole line for each pair of braces in it.
    for piece in ["B/{x}", "B {x} {y} "] {
        linear(|scale| format!("A -> {}", piece.repeat(scale * 15_000 / piece.len())));
    }
    linear(|scale| {
        format!(
            "{}{}{}",
            "{ } {a: b ".repeat(scale * 2_000),
            "-x:?".repeat(scale * 5_000),
            " {x} }  a: b ".repeat(scale * 1_500)
        )
    });
}

/// Parses the source that `make` writes at scale 1 and at scale 4, and holds
/// how the time grows and the size of what comes back.
// A fixed limit on the time fails on a busy machine. So the test compares 4n
// parses of the small source with n parses of the large source in one round. A
// linear parse takes about as long for each, and a quadratic one takes four
// times as long for the large source. The two measures of a round run back to
// back, so a burst of load falls on both. Each measure lasts about 150 ms, so a
// few lost scheduler slices do not double it. One round that holds the bound is
// enough: a quadratic parse passes only if load doubles the small measure and
// spares the large one in the same round. A count of parser steps would need a
// counter in every scan of the lexer and the parser, and a scan without one
// could go quadratic unseen.
#[cfg(not(target_family = "wasm"))]
fn linear(make: impl Fn(usize) -> String) {
    use std::time::{Duration, Instant};
    let (small, large) = (make(1), make(4));
    let piece: String = small.chars().take(20).collect();
    let parsed = parse(&large);
    assert!(parsed.tree.to_string() == large, "lost a byte of {piece:?}");
    let text = parsed
        .diagnostics
        .iter()
        .map(|d| d.message.len() + d.fix.as_ref().map_or(0, fix_len));
    let text: usize = text.sum();
    assert!(
        text < 100 * large.len(),
        "{piece:?} gave {text} bytes of diagnostics"
    );
    let time = |source: &str, times: u32| {
        let start = Instant::now();
        for _ in 0..times {
            drop(parse(source));
        }
        start.elapsed()
    };
    // The far bound: a parse this slow is wrong whatever the ratio says.
    let once = time(&large, 1);
    assert!(once.as_secs() < 5, "{piece:?} took {once:?}");
    let target = Duration::from_millis(150);
    let times = (target.as_nanos() / once.as_nanos().max(1)).clamp(1, 64) as u32;
    let mut rounds = Vec::new();
    for round in 0..30 {
        // The order alternates, so neither measure always runs first.
        let (small_time, large_time) = if round % 2 == 0 {
            let small_time = time(&small, 4 * times);
            (small_time, time(&large, times))
        } else {
            let large_time = time(&large, times);
            (time(&small, 4 * times), large_time)
        };
        if large_time < 2 * small_time {
            return;
        }
        rounds.push((small_time, large_time));
    }
    panic!(
        "{piece:?} took longer than twice the time of {} parses of {} bytes for {times} parses of {} bytes in each of 30 rounds: {rounds:?}",
        4 * times,
        small.len(),
        large.len()
    );
}

#[test]
fn a_message_quotes_the_start_of_a_long_text() {
    let source = format!("A -> B: {} {{x}}", "word ".repeat(100));
    let long = only(&source);
    assert_eq!(long.code, "E0004");
    assert!(long.message.len() < 200, "{}", long.message);
    assert!(long.message.contains("..."), "{}", long.message);
    // A fix would hold the whole text, so a text this long gets none.
    assert_eq!(long.fix, None);
    let source = format!("A -> B: {} {{x}}", "word ".repeat(39));
    assert_eq!(only(&source).span.len(), 199);
    assert_eq!(read(&fixed(&source)).1, [""; 0]);
}

#[test]
fn a_fact_in_quotes_is_one_fact() {
    let (tree, codes) = read("wally { note: \"install, list\", owner: X }");
    assert_eq!(codes, [""; 0]);
    assert_eq!(tree.matches("Fact\n").count(), 2, "{tree}");
    assert!(tree.contains("Value \"\\\"install, list\\\"\""), "{tree}");
}

#[test]
fn a_final_question_mark_is_a_guess_and_any_other_is_text() {
    let (tree, _) = read("A -> B ?\nA -> B: is it ok ?\nIs valid? -> B: sure?\nA ? B\n");
    assert_eq!(tree.matches("Guess").count(), 2, "{tree}");
    assert!(tree.contains("Label \"is it ok\""), "{tree}");
    assert!(tree.contains("Name \"Is valid?\""), "{tree}");
    assert!(tree.contains("Label \"sure?\""), "{tree}");
    assert!(tree.contains("Name \"A ? B\""), "{tree}");
}

#[test]
fn a_citation_ends_a_line() {
    let (tree, codes) =
        read("Orders -> Postgres: save  @ src/repo.ts:17\nA { owner: X @ a.rs:3 }\n");
    assert_eq!(codes, [""; 0]);
    assert!(tree.contains("Label \"save\""), "{tree}");
    assert!(tree.contains("Cite \"@ src/repo.ts:17\""), "{tree}");
    assert!(tree.contains("Cite \"@ a.rs:3\""), "{tree}");
    assert_eq!(only("A -> B @ a.rs:3 more").code, "E0001");
    assert_eq!(only("A -> B @").code, "E0001");
}

#[test]
fn a_crossed_arrow_is_a_whole_word() {
    let (tree, codes) = read("Dash-x, -xray -x B\n");
    assert_eq!(codes, [""; 0]);
    assert!(tree.contains("Rule"), "{tree}");
    assert!(tree.contains("Name \"Dash-x\""), "{tree}");
    assert!(tree.contains("Name \"-xray\""), "{tree}");
}

#[test]
fn a_show_line_names_a_lens_and_an_argument() {
    let (tree, codes) =
        read("show sequence of checkout\nshow rings from API gateway\nshow seams by owner\n");
    assert_eq!(codes, [""; 0]);
    assert_eq!(tree.matches("Show").count(), 3, "{tree}");
    assert!(tree.contains("Arg \"API gateway\""), "{tree}");
    for bad in [
        "show",
        "show flow fo checkout",
        "show flow of",
        "show flow of a b ?",
    ] {
        assert_eq!(only(bad).code, "E0008", "{bad}");
    }
    // `show` is a word of a name when the line is a link.
    assert_eq!(read("show room -> Hall\n").1, [""; 0]);
}

// ADR-190: `show <lens> [of <story>] [at depth <n>] [where <field> is <value>]`,
// with the clauses in any order.
#[test]
fn a_show_line_reads_its_clauses_in_any_order() {
    for source in [
        "show flow at depth 1\n",
        "show flow where owner is Commerce\n",
        "show sequence of checkout at depth 2 where owner is Commerce\n",
        "show sequence where owner is Commerce of checkout at depth 2\n",
        "show flow at depth 10 of Sign up by email\n",
    ] {
        let (tree, codes) = read(source);
        assert_eq!(codes, [""; 0], "{source:?}");
        assert_eq!(kinds(&parse(source).tree), [NodeKind::Show], "{tree}");
    }
    // A bare name ends before a clause that the line has not had.
    let tree = read("show sequence of Sign up at depth 2\n").0;
    assert!(tree.contains("Arg \"Sign up\""), "{tree}");
    assert!(tree.contains("Depth \"at depth 2\""), "{tree}");
    let tree = read("show flow where team lead is Ann of Arc\n").0;
    assert!(tree.contains("Key \"team lead\""), "{tree}");
    assert!(tree.contains("Value \"Ann\""), "{tree}");
    assert!(tree.contains("Arg \"Arc\""), "{tree}");
}

#[test]
fn a_clause_written_twice_names_both() {
    let error = only("show flow at depth 1 at depth 2\n");
    assert_eq!(error.code, "E0008");
    assert_eq!(error.span, 21..31);
    assert!(
        error.message.contains("`at depth 1` and `at depth 2`"),
        "{}",
        error.message
    );
    let error = only("show flow where a is b at depth 1 where c is d\n");
    assert!(
        error.message.contains("`where a is b` and `where c is d`"),
        "{}",
        error.message
    );
}

#[test]
fn a_word_that_starts_no_clause_lists_the_clauses() {
    for source in ["show flow at level 1\n", "show flow at depth 1 for me\n"] {
        let error = only(source);
        assert_eq!(error.code, "E0008", "{source:?}");
        for clause in [
            "`of <name>`",
            "`at depth <n>`",
            "`where <field> is <value>`",
        ] {
            assert!(error.message.contains(clause), "{}", error.message);
        }
    }
}

#[test]
fn a_misspelt_lens_comes_before_a_word_that_starts_no_clause() {
    let error = only("show flwo at level 1\n");
    assert_eq!(error.code, "E0300");
    assert_eq!(fixed("show flwo at level 1\n"), "show flow at level 1\n");
    assert_eq!(only("show me the money\n").code, "E0008");
}

#[test]
fn a_clause_with_a_part_missing_is_an_error() {
    for source in [
        "show flow at depth\n",
        "show flow at depth one\n",
        "show flow at depth -1\n",
        "show flow at depth 99999999999999999999999\n",
        "show flow where owner\n",
        "show flow where owner is\n",
        "show flow where is Commerce\n",
    ] {
        assert_eq!(only(source).code, "E0008", "{source:?}");
    }
}

#[test]
fn at_depth_0_is_an_error_whose_fix_writes_1() {
    let error = only("show flow at depth 0\n");
    assert_eq!(error.code, "E0305");
    let fix = error.fix.expect("a fix");
    assert_eq!(fix.confidence, Confidence::Suggested);
    assert_eq!(
        fix.apply("show flow at depth 0\n"),
        "show flow at depth 1\n"
    );
}

#[test]
fn a_show_line_with_a_mistake_in_its_argument_is_still_a_show_line() {
    for (source, quoted) in [
        (
            "show rings from GET /users/{id}",
            "show rings from \"GET /users/{id}\"",
        ),
        (
            "show rings from Sensors: wind",
            "show rings from \"Sensors: wind\"",
        ),
        ("show sequence of a@b", "show sequence of \"a@b\""),
        // With no space after the join word, the fix adds one.
        ("show rings from{id}", "show rings from \"{id}\""),
        // A name may hold a colon in double quotes, so the fix keeps every byte.
        ("show rings from: x", "show rings from \": x\""),
    ] {
        let error = only(source);
        assert_eq!(error.code, "E0004", "{source}");
        assert_eq!(fixed(source), quoted);
        let (tree, codes) = read(quoted);
        assert_eq!(codes, [""; 0], "{quoted}");
        assert_eq!(kinds(&parse(quoted).tree), [NodeKind::Show], "{tree}");
    }
    for source in ["show sequence of S, T", "show rings from, T"] {
        let error = only(source);
        assert_eq!(error.code, "E0008", "{source}");
        assert!(error.message.contains("one name"), "{}", error.message);
        assert_eq!(error.fix, None, "{source}");
        assert_eq!(kinds(&parse(source).tree), [NodeKind::Error], "{source}");
    }
    // A lens one edit from a known lens starts a `show` line, and the lens is
    // the first error. Any other word leaves a link a link.
    let error = only("show flwo from Sensors: wind");
    assert_eq!(error.code, "E0300");
    assert!(error.message.contains("flow"), "{}", error.message);
    assert_eq!(
        fixed("show flwo from Sensors: wind"),
        "show flow from Sensors: wind"
    );
    assert_eq!(read("show room of Mirrors -> Hall\n").1, [""; 0]);
    assert_eq!(
        kinds(&parse("show room of Mirrors -> Hall").tree),
        [NodeKind::Link]
    );
    // A word one edit from a lens is still a name when the line is a link.
    for source in [
        "show teams of Acme -> Hall",
        "show lines of Code -> Review",
        "show kings of Spain -> Court",
        "show Rings of Saturn -> Telescope",
    ] {
        assert_eq!(read(source).1, [""; 0], "{source}");
        assert_eq!(kinds(&parse(source).tree), [NodeKind::Link], "{source}");
    }
    // A fact in braces, or a group after the argument, is not a show line.
    for source in [
        "Court { show kings of Spain: rich }\nCourt -> Hall",
        "Court {\n  show lines of code: 40\n}\nCourt -> Hall",
        "show teams of Acme { owner: Bob }\nshow teams of Acme -> Hall",
    ] {
        assert_eq!(read(source).1, [""; 0], "{source}");
    }
    // A comma makes the fix a guess: the line is a list without the fix.
    let diagnostics = parse("show teams of Acme, Hall").diagnostics;
    let lens = diagnostics
        .iter()
        .find(|d| d.code == "E0300")
        .expect("E0300");
    let fix = lens.fix.as_ref().expect("a fix");
    assert_eq!(fix.confidence, Confidence::Suggested);
    // A link or a group after the lens is an error in the show line too.
    for (source, code) in [
        ("show flow of A -> B", "E0004"),
        ("show lanes by X { a, b }", "E0008"),
    ] {
        let (tree, codes) = read(source);
        assert_eq!(codes, [code], "{source}");
        assert_eq!(kinds(&parse(source).tree), [NodeKind::Error], "{tree}");
    }
    // Without a lens and `of`, `from` or `by`, `show` is a word of a name.
    let (tree, codes) = read("show, A -> B\nshow { owner: X }\n");
    assert_eq!(codes, [""; 0]);
    assert!(tree.contains("Name \"show\""), "{tree}");
    assert!(!tree.contains("Show"), "{tree}");
}

#[test]
fn each_mistake_has_its_own_code() {
    for (source, code) in [
        ("A -> B -> C", "E0010"),
        ("A {\n  B\n", "E0002"),
        ("A }", "E0003"),
        ("A -> \"B", "E0005"),
        ("A -> B: \"oops", "E0005"),
        ("A, -> B", "E0006"),
        ("A ->", "E0006"),
        ("A { owner: }", "E0006"),
        ("A -> B:", "E0006"),
        ("A -> B: ?", "E0006"),
        ("A { B, owner: X }", "E0009"),
    ] {
        assert_eq!(only(source).code, code, "{source}");
    }
}

#[test]
fn a_comment_a_blank_line_and_a_windows_line_end_are_kept() {
    let source = "\u{feff}# the edge\r\n\r\n  # indented\r\nDeploy EC2 #1 -> B\r\n";
    let (tree, codes) = read(source);
    assert_eq!(codes, [""; 0]);
    assert_eq!(tree.matches("Comment").count(), 2, "{tree}");
    assert!(tree.contains("Name \"Deploy EC2 #1\""), "{tree}");
}

#[test]
fn braces_that_nest_too_deep_are_an_error_and_not_a_crash() {
    let source = "A {".repeat(10_000);
    let parse = parse(&source);
    assert_eq!(parse.tree.to_string(), source);
    assert!(parse.diagnostics.iter().any(|d| d.code == "E0007"));
}

#[test]
fn a_bad_line_with_an_open_brace_keeps_the_lines_after_it() {
    for (source, code) in [
        ("A -> B: uses {braces\nC -> D\nshow flow\n", "E0001"),
        ("A@b -> C: uses {braces\nC -> D\nshow flow\n", "E0004"),
    ] {
        let parse = parse(source);
        assert_eq!(parse.tree.to_string(), source);
        assert_eq!(
            kinds(&parse.tree),
            [NodeKind::Error, NodeKind::Link, NodeKind::Show],
            "{source:?}"
        );
        let codes: Vec<_> = parse.diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, [code], "{source:?}");
    }
}

#[test]
fn a_bad_line_keeps_a_block_whose_brace_ends_the_line() {
    let source = "A -> B: x {\n  C -> D\n}\nE -> F\n";
    let parse = parse(source);
    assert_eq!(kinds(&parse.tree), [NodeKind::Error, NodeKind::Link]);
    let codes: Vec<_> = parse.diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["E0001"]);
}

#[test]
fn a_name_that_needs_quotes_keeps_its_group_across_lines() {
    for (source, code) in [
        ("G@x { A\nB\n}\nafter\n", "E0004"),
        ("Team: x { A\nB\n}\nafter\n", "E0004"),
        ("G@x, H { A\nB\n}\nafter\n", "E0004"),
        ("G@x{ A\nB\n}\nafter\n", "E0004"),
        ("{ A\nB\n}\nafter\n", "E0006"),
    ] {
        let parse = parse(source);
        assert_eq!(parse.tree.to_string(), source);
        assert_eq!(
            kinds(&parse.tree),
            [NodeKind::Error, NodeKind::Things],
            "{source:?}"
        );
        let codes: Vec<_> = parse.diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, [code], "{source:?}");
    }
}

#[test]
fn a_brace_after_a_label_is_a_stray_mark_even_with_a_part_after_it() {
    // A label cannot open a group, so the `{` opens no block, and the `}`
    // that the author meant for it closes nothing.
    let source = "A -> B: x { C\nD\n}\nafter\n";
    let parse = parse(source);
    assert_eq!(parse.tree.to_string(), source);
    assert_eq!(
        kinds(&parse.tree),
        [
            NodeKind::Error,
            NodeKind::Things,
            NodeKind::Error,
            NodeKind::Things
        ]
    );
    let codes: Vec<_> = parse.diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["E0001", "E0003"]);
}

#[test]
fn braces_past_the_depth_limit_stay_paired() {
    let lines = format!("{}{}after\n", "G {\n".repeat(70), "}\n".repeat(70));
    let one_line = format!("{}{}\nafter\n", "G { ".repeat(70), "} ".repeat(70));
    let part_after = format!("{}{}after\n", "G { A\n".repeat(70), "}\n".repeat(70));
    for source in [lines, one_line, part_after] {
        let parse = parse(&source);
        assert_eq!(parse.tree.to_string(), source);
        let codes: Vec<_> = parse.diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, ["E0007"], "{source:?}");
        assert_eq!(
            kinds(&parse.tree),
            [NodeKind::Things, NodeKind::Things],
            "{source:?}"
        );
    }
}

#[test]
fn a_block_past_the_depth_limit_that_never_closes_is_reported() {
    let source = format!("{}H {{\n", "G {\n".repeat(64));
    let codes: Vec<_> = parse(&source).diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(codes.iter().filter(|&&code| code == "E0007").count(), 1);
    assert_eq!(codes.iter().filter(|&&code| code == "E0002").count(), 65);
}

#[test]
fn a_story_line_that_fails_after_its_block_is_one_error() {
    let source = "story s {} x\nA -> B\n";
    let codes: Vec<_> = parse(source).diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["E0001"]);
}

/// Asserts that `source` has no diagnostic.
fn silent(source: &str) {
    let diagnostics = parse(source).diagnostics;
    assert!(diagnostics.is_empty(), "{source:?} gave {diagnostics:?}");
}

const MERMAID_LINE: &str = "\"Web app\" --> \"API gateway\" : HTTPS;\n";

#[test]
fn a_mermaid_link_reads_as_one_link_with_its_label() {
    let model = horsegirl_core::model::lower(&parse(MERMAID_LINE).tree);
    let names: Vec<&str> = model.things.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["Web app", "API gateway"]);
    assert_eq!(model.links.len(), 1);
    assert_eq!(model.links[0].labels, ["HTTPS"]);
}

#[test]
fn a_mermaid_link_gets_one_note_whose_fix_rewrites_the_line() {
    let note = only(MERMAID_LINE);
    assert_eq!(note.code, "N0101");
    assert_eq!(note.span, 0..MERMAID_LINE.len() - 1);
    let fix = note.fix.expect("the note carries a fix");
    assert_eq!(fix.confidence, horsegirl_core::syntax::Confidence::Safe);
    assert_eq!(fix.apply(MERMAID_LINE), "Web app -> API gateway: HTTPS\n");
}

#[test]
fn the_canonical_line_has_no_note() {
    let canonical = "Web app -> API gateway: HTTPS\n";
    silent(canonical);
}

#[test]
fn each_habit_alone_gets_its_own_rewrite() {
    for (habit, canonical) in [
        ("A --> B\n", "A -> B\n"),
        ("A ---> B\n", "A -> B\n"),
        ("A-->B\n", "A->B\n"),
        ("A -> B;\n", "A -> B\n"),
        ("A -> B ;\n", "A -> B\n"),
        ("A, B;\n", "A, B\n"),
        ("A -> B: go;  \n", "A -> B: go  \n"),
        ("\"A b\" -> C\n", "A b -> C\n"),
        ("A -> B : go\n", "A -> B: go\n"),
        ("show flow;\n", "show flow\n"),
        ("A -> B ? @ src/a.ts:1;\n", "A -> B ? @ src/a.ts:1\n"),
        ("A --> \"B\";\n", "A -> B\n"),
        ("\"A\" -> \"B\": x\n", "A -> B: x\n"),
        ("\"a\";\n", "a\n"),
        ("\"a b\" ->\"c d\";\n", "a b ->c d\n"),
    ] {
        let note = only(habit);
        assert_eq!(note.code, "N0101", "{habit:?}");
        assert_eq!(note.fix.unwrap().apply(habit), canonical, "{habit:?}");
        silent(canonical);
        assert_eq!(meaning(habit), meaning(canonical), "{habit:?}");
    }
}

/// The model without its spans: a fix moves text, and it must not change meaning.
fn meaning(source: &str) -> String {
    let model = horsegirl_core::model::lower(&parse(source).tree);
    let things: Vec<_> = model
        .things
        .iter()
        .map(|t| format!("{:?} {:?} {:?}", t.name, t.parent, t.facts))
        .collect();
    let links: Vec<_> = model
        .links
        .iter()
        .map(|l| format!("{} {} {:?}", l.from, l.to, l.labels))
        .collect();
    format!("{things:?} {links:?} {:?}", model.shows)
}

#[test]
fn a_double_semicolon_is_not_a_mark() {
    for source in [
        "A, b;;\n",
        "A -> B;;;\n",
        "A -> B: go;;\n",
        "A -> B; ;\n",
        "A, b; ;\n",
        "A -> B: go; ;\n",
        "A { owner: x; ; }\n",
        "A -> B ? ; ;\n",
    ] {
        silent(source);
    }
    let lowered = horsegirl_core::model::lower(&parse("A, b;;\n").tree);
    assert_eq!(lowered.things[1].name, "b;;");
}

#[test]
fn a_semicolon_after_a_group_does_not_panic() {
    for source in ["A { x };\n", "A {};\n", "A {} ;\n", "story S {A{}; "] {
        let _ = parse(source);
    }
}

#[test]
fn quotes_stay_where_the_name_needs_them() {
    for source in [
        "\"Sensors: wind\" -> Hub\n",
        "\"a, b\" -> C\n",
        "\"show\" -> C\n",
        "\"show it\" -> C\n",
        "\"two  spaces\" -> C\n",
        "\"-x\" -> C\n",
        "\"?\" -> C\n",
        "\"#tag\" -> C\n",
        "\"\" -> C\n",
        "\"a->b\" -> C\n",
        "A { owner: \"Team A\" }\n",
        "\"a-\"->B\n",
        "A, \"b-\"->C\n",
        "\"a-\"-x B\n",
    ] {
        silent(source);
    }
}

#[test]
fn a_fix_never_joins_a_name_to_an_arrow() {
    let habit = "\"x-\"-->B\n";
    let fixed = only(habit).fix.unwrap().apply(habit);
    assert_eq!(fixed, "\"x-\"->B\n");
    let before = horsegirl_core::model::lower(&parse(habit).tree);
    let after = horsegirl_core::model::lower(&parse(&fixed).tree);
    assert_eq!(before.things[0].name, "x-");
    assert_eq!(after.things[0].name, "x-");
}

#[test]
fn a_group_and_its_parts_get_separate_notes() {
    let source = "\"Services\" {\n  \"Orders\" --> Payments;\n}\n";
    let notes = parse(source).diagnostics;
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert!(notes.iter().all(|note| note.code == "N0101"));
    let mut edits: Vec<_> = notes
        .iter()
        .flat_map(|note| note.fix.iter().flat_map(|fix| fix.edits.iter()))
        .collect();
    edits.sort_by_key(|edit| edit.span.start);
    let mut out = String::new();
    let mut from = 0;
    for edit in edits {
        out.push_str(&source[from..edit.span.start]);
        out.push_str(&edit.text);
        from = edit.span.end;
    }
    out.push_str(&source[from..]);
    assert_eq!(out, "Services {\n  Orders -> Payments\n}\n");
}

#[test]
fn a_semicolon_inside_a_line_is_a_character_of_the_name() {
    let source = "a;b -> C\n";
    silent(source);
    let model = horsegirl_core::model::lower(&parse(source).tree);
    assert_eq!(model.things[0].name, "a;b");
}

#[test]
fn a_line_with_a_mistake_gets_the_mistake_and_no_note() {
    let diagnostics = parse("\"A\" --> B -> C;\n").diagnostics;
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert_eq!(diagnostics[0].code, "E0010");
}

// An agent that knows Mermaid or D2 writes a chain. The fix writes one link
// on each line, with the indent of the chain.
#[test]
fn a_chain_of_arrows_gets_a_safe_fix_that_splits_it() {
    let chain = only("A -> B -> C\n");
    assert_eq!(chain.code, "E0010");
    let fix = chain.fix.as_ref().expect("the diagnostic carries a fix");
    assert_eq!(fix.confidence, Confidence::Safe);
    for (source, repaired) in [
        ("A -> B -> C\n", "A -> B\nB -> C\n"),
        ("A -> B -> C -> D", "A -> B\nB -> C\nC -> D"),
        ("A, B -> C -> D, E\n", "A, B -> C\nC -> D, E\n"),
        (
            "Web app -x \"API: v2\" -> DB\n",
            "Web app -x \"API: v2\"\n\"API: v2\" -> DB\n",
        ),
        ("G {\n  A -> B -> C\n}\n", "G {\n  A -> B\n  B -> C\n}\n"),
        ("A -> show flow -> C\n", "A -> show flow\nshow flow -> C\n"),
        ("A -> story S -> C\n", "A -> story S\nstory S -> C\n"),
    ] {
        assert_eq!(fixed(source), repaired, "{source}");
        assert_eq!(parse(repaired).diagnostics, [], "{repaired}");
        assert_eq!(
            links(&parse(repaired).tree),
            chain_links(source),
            "{source}"
        );
    }
}

/// The name lists of each link and each rule in the tree under `node`.
fn links(node: &Node<'_>) -> Vec<Vec<String>> {
    let mut found = Vec::new();
    if matches!(node.kind, NodeKind::Link | NodeKind::Rule) {
        let names = node.children.iter().filter_map(|child| match child {
            Element::Node(names) if names.kind == NodeKind::Names => {
                Some(names.to_string().trim().to_owned())
            }
            _ => None,
        });
        found.push(names.collect());
    }
    for child in &node.children {
        if let Element::Node(child) = child {
            found.extend(links(child));
        }
    }
    found
}

/// The name lists of each link that the one chain in `source` means.
fn chain_links(source: &str) -> Vec<Vec<String>> {
    let line = source
        .lines()
        .find(|line| line.contains(" -"))
        .unwrap_or("");
    let lists: Vec<String> = line
        .trim()
        .split(" -> ")
        .flat_map(|part| part.split(" -x "))
        .map(|list| list.trim().to_owned())
        .collect();
    lists.windows(2).map(<[String]>::to_vec).collect()
}

// A name list in the middle of a chain moves to the start of one line and the
// end of another. A list that reads differently there gets no fix.
#[test]
fn a_chain_whose_middle_name_reads_differently_gets_no_fix() {
    for source in [
        "A -> #ops -> C\n",
        "A -> B ? -> C\n",
        "A -> B; -> C\n",
        "A -> show flow of S -> C\n",
        "A -> show rings from T -> C\n",
        "A -> show seams by owner -> C\n",
        "G {\n  A -> show flow of S -> C\n}\n",
    ] {
        let diagnostics = parse(source).diagnostics;
        assert_eq!(diagnostics[0].code, "E0010", "{source}");
        assert_eq!(diagnostics[0].fix, None, "{source}");
    }
}

// The parser cannot know which link a label, a guess mark or a citation is
// for. The fix gives it to each link, and an agent decides.
#[test]
fn a_chain_with_a_label_gets_a_suggested_fix() {
    for (source, repaired) in [
        ("A -> B -> C: label\n", "A -> B: label\nB -> C: label\n"),
        ("A -> B -> C ?\n", "A -> B ?\nB -> C ?\n"),
        (
            "A -> B -> C @ a.rs:3\n",
            "A -> B @ a.rs:3\nB -> C @ a.rs:3\n",
        ),
    ] {
        let chain = only(source);
        assert_eq!(chain.code, "E0010", "{source}");
        let fix = chain.fix.expect("the diagnostic carries a fix");
        assert_eq!(fix.confidence, Confidence::Suggested, "{source}");
        let repaired_text = fix.apply(source);
        assert_eq!(repaired_text, repaired, "{source}");
        assert_eq!(parse(&repaired_text).diagnostics, [], "{repaired_text}");
    }
}

#[test]
fn a_chain_that_the_fix_cannot_split_gets_the_message_only() {
    for source in [
        "G { A -> B -> C }",
        "A -> B -> C { D }",
        "A -> B -> -> C",
        &format!("A -> B -> {}", "C".repeat(300)),
    ] {
        let diagnostics = parse(source).diagnostics;
        assert_eq!(diagnostics[0].code, "E0010", "{source}");
        assert_eq!(diagnostics[0].fix, None, "{source}");
    }
}

#[test]
fn a_name_in_quotes_that_holds_an_arrow_is_not_a_chain() {
    for source in [
        "\"A -> B\" -> C\n",
        "A -> \"B -> C\"\n",
        "\"A -x B\" -x \"C -> D\"\n",
    ] {
        assert_eq!(parse(source).diagnostics, [], "{source}");
    }
}

#[test]
fn a_citation_path_with_paired_quotes_stays_a_citation() {
    for source in ["A -> B @ src/\"a\".rs:3", "A -> B @ \"src a.rs\":3"] {
        let (tree, codes) = read(source);
        assert_eq!(codes, [""; 0], "{source:?}");
        assert!(tree.contains("Cite"), "{source:?}: {tree}");
    }
}

#[test]
fn a_bad_citation_with_paired_quotes_is_not_an_unclosed_quote() {
    for source in [
        "A -> B @ src/\"a\".rs",
        "A -> B @ \"src a.rs\"",
        "A -> B @ \"x\" y",
    ] {
        let codes: Vec<&str> = parse(source).diagnostics.iter().map(|d| d.code).collect();
        assert!(!codes.contains(&"E0005"), "{source:?}: {codes:?}");
    }
}

#[test]
fn an_unclosed_quote_in_a_citation_is_an_error() {
    for source in [
        "A -> B @ \"src/a.rs:3",
        "A { owner: X @ \"src/a.rs:3\n}\n",
        "A -> B @ src/\"a.rs:3",
        "A -> B @ src/\"a\"/\"b.rs:3",
        "A -> B @ a\"b\"c\"d.rs:3",
    ] {
        let parse = parse(source);
        let codes: Vec<&str> = parse.diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, ["E0005"], "{source:?}");
        assert_eq!(parse.tree.to_string(), source);
        assert!(!format!("{:?}", parse.tree).contains("Cite"), "{source:?}");
    }
}

#[test]
fn an_empty_link_label_says_to_write_it_or_drop_the_colon() {
    for source in ["A -> B:", "A -> B: ?"] {
        let found = only(source);
        assert_eq!(found.code, "E0006", "{source}");
        assert!(found.message.contains("label"), "{}", found.message);
        assert!(
            found.message.contains("remove the colon"),
            "{}",
            found.message
        );
    }
    assert_eq!(parse("A -> B: save").diagnostics, []);
}

/// Only `\n` and `\r\n` end a line. A lone `\r`, U+2028 and U+0085 are spaces.
#[test]
fn only_a_line_feed_ends_a_line() {
    for separator in ["\r", "\u{2028}", "\u{85}"] {
        let source = format!("A{separator}B -> C{separator}D -> E\n");
        assert_eq!(
            read(&source).1,
            ["E0010"],
            "{separator:?} must not end a line"
        );
    }
    assert_eq!(read("A -> B\r\nB -> C\n").1, [] as [&str; 0]);
    // A lone carriage return is a space, so a `;` before it does not end a line.
    for separator in ["\r", "\u{2028}", "\u{85}"] {
        let source = format!("A;{separator}B -> C\n");
        assert_eq!(read(&source).1, read("A; B -> C\n").1, "{separator:?}");
    }
    // The same holds between two semicolons.
    for separator in [" ", "\t", "\r", "\u{2028}", "\u{85}"] {
        let source = format!("A -> B;{separator};\n");
        assert_eq!(read(&source).1, read("A -> B; ;\n").1, "{separator:?}");
    }
    // The same separators are spaces before the end of the line or the file.
    for separator in ["\r", "\r\r", "\u{2028}", "\u{85}"] {
        for tail in ["", "\n", "\r\n"] {
            let source = format!("A -> B;{separator}{tail}");
            assert_eq!(read(&source).1, read("A -> B; \n").1, "{source:?}");
        }
    }
}

const MERMAID_FLOWCHART: &str = include_str!("../../../corpus/flowcharts/0001.mmd");

#[test]
fn a_mermaid_header_gets_a_note_whose_fix_removes_the_line() {
    for (header, rest) in [
        ("graph TD", "A -> B\n"),
        ("flowchart LR", "A -> B\n"),
        ("graph", "A -> B\n"),
        ("graph TD;", "A -> B\n"),
        ("graph", ""),
    ] {
        let source = format!("{header}\n{rest}");
        let note = only(&source);
        assert_eq!(note.code, "N0101", "{header:?}");
        assert_eq!(note.span, 0..header.len(), "{header:?}");
        let fix = note.fix.expect("the note carries a fix");
        assert_eq!(fix.confidence, Confidence::Safe);
        assert_eq!(fix.apply(&source), rest, "{header:?}");
        let model = horsegirl_core::model::lower(&parse(&source).tree);
        assert!(model.things.iter().all(|t| !t.name.starts_with("graph")));
    }
}

#[test]
fn a_mermaid_header_fix_removes_a_crlf_line_whole() {
    let source = "graph TD\r\nA -> B\r\n";
    let fix = only(source).fix.expect("the note carries a fix");
    assert_eq!(fix.apply(source), "A -> B\r\n");
}

#[test]
fn a_header_word_later_or_in_quotes_stays_a_thing() {
    for source in [
        "A -> B\ngraph TD\n",
        "\"graph TD\" -> B\n",
        "\"graph TD\"\n",
        "graph TD -> B\n",
        "graph XX\n",
    ] {
        let model = horsegirl_core::model::lower(&parse(source).tree);
        assert!(
            model.things.iter().any(|t| t.name.starts_with("graph")),
            "{source:?}"
        );
        assert!(
            parse(source)
                .diagnostics
                .iter()
                .all(|d| d.code != "N0101" || !d.message.contains("header")),
            "{source:?}"
        );
    }
}

#[test]
fn fix_leaves_no_header_on_a_pasted_flowchart() {
    let note = parse(MERMAID_FLOWCHART)
        .diagnostics
        .into_iter()
        .find(|d| d.message.contains("header"))
        .expect("the header has a note");
    let fixed = note
        .fix
        .expect("the note carries a fix")
        .apply(MERMAID_FLOWCHART);
    assert!(!fixed.starts_with("flowchart"), "{fixed}");
    assert_eq!(fixed, MERMAID_FLOWCHART.split_once('\n').unwrap().1);
}

/// The names of the things in `source`, in model order.
fn names(source: &str) -> Vec<String> {
    horsegirl_core::model::lower(&parse(source).tree)
        .things
        .iter()
        .map(|t| t.name.clone())
        .collect()
}

#[test]
fn fmt_keeps_a_header_line_whole_and_is_a_fixed_point() {
    for header in ["graph TD", "flowchart LR;", "graph", "graph TD;"] {
        let source = format!("{header}\nA -> B\n");
        let once = horsegirl_core::format::format(&source).unwrap();
        assert_eq!(once, source, "{header:?}");
        assert_eq!(names(&once), ["A", "B"], "{header:?}");
        assert_eq!(horsegirl_core::format::format(&once).unwrap(), once);
    }
}

#[test]
fn a_quoted_header_word_on_line_one_survives_fix_and_fmt() {
    for name in ["graph TD", "graph", "flowchart LR"] {
        let source = format!("\"{name}\"\nA -> B\n");
        let before = names(&source);
        assert_eq!(before, [name, "A", "B"]);
        let fixed = horsegirl_core::check::fix_all(&source).text;
        assert_eq!(names(&fixed), before, "fix of {source:?} gave {fixed:?}");
        let formatted = horsegirl_core::format::format(&source).unwrap();
        assert_eq!(names(&formatted), before, "fmt of {source:?}");
        assert_eq!(
            horsegirl_core::format::format(&formatted).unwrap(),
            formatted
        );
    }
}
