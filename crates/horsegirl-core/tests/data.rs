//! `load` and the braces of a `show` line: the tables that a file loads, the
//! facts that they add, and links as wide as a number.

// The tables need the reader, which the npm package leaves out.
#![cfg(feature = "tables")]

use horsegirl_core::check::check;
use horsegirl_core::data::{self, Files, Found};
use horsegirl_core::diagnostic::Diagnostic;
use horsegirl_core::format::format;
use horsegirl_core::lens;
use horsegirl_core::model::{Fact, lower};
use horsegirl_core::picture::pictures_with;
use horsegirl_core::scene::{Role, Scene};
use horsegirl_core::syntax::parse;
use horsegirl_core::theme::Theme;

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const CALLS: &str = include_str!("../../../examples/checkout.calls.csv");

/// The tables of `source`, read from `tables` by path. A path that `tables`
/// does not hold has no file.
fn files(source: &str, tables: &[(&str, &str)]) -> (Files, Vec<String>) {
    let mut asked = Vec::new();
    let files = data::files(source, |path| {
        asked.push(path.to_owned());
        tables.iter().find(|(name, _)| *name == path).map_or_else(
            || Found::Missing("no file is there".to_owned()),
            |(_, text)| Found::Text((*text).to_owned()),
        )
    });
    (files, asked)
}

fn checked(source: &str, tables: &[(&str, &str)]) -> Vec<Diagnostic> {
    data::check(source, &files(source, tables).0)
}

fn codes(diagnostics: &[Diagnostic]) -> Vec<&str> {
    diagnostics.iter().map(|d| d.code).collect()
}

/// The reference file, with the reference table loaded and thickness bound.
fn thick() -> String {
    let body = CHECKOUT.replace("show flow\n", "");
    format!("load data/calls.csv\n{body}show flow {{ thickness: calls }}\n")
}

/// The first picture of `source` with the reference table.
fn scene(source: &str) -> Scene {
    let files = files(source, &[("data/calls.csv", CALLS)]).0;
    let pictures = pictures_with(source, "t", &Theme::plain(), &files).unwrap();
    pictures.into_iter().next().unwrap().scene
}

/// The width of each link of `scene`, with its two ends.
fn widths(scene: &Scene) -> Vec<(String, f64)> {
    let links = scene.shapes.iter().filter(|s| s.role == Role::Link);
    links
        .map(|s| (s.of.join(" -> "), scene.thickness(s).unwrap_or(0.0)))
        .collect()
}

#[test]
fn a_load_line_names_a_table() {
    let model = lower(&parse("load data/calls.csv\nload \"my data.csv\"\nA -> B\n").tree);
    let paths: Vec<&str> = model.loads.iter().map(|l| l.path.as_str()).collect();
    assert_eq!(paths, ["data/calls.csv", "my data.csv"]);
    assert_eq!(model.things.len(), 2);
}

#[test]
fn load_with_no_path_is_a_word_of_a_name() {
    // `load balancer` holds no `.` and no `/`, and braces hold no load line.
    let source = "load balancer -> API\nload balancer\nG { load x.csv }\n";
    let model = lower(&parse(source).tree);
    assert_eq!(model.loads, []);
    let names: Vec<&str> = model.things.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["load balancer", "API", "G", "load x.csv"]);
}

#[test]
fn braces_on_a_show_line_bind_a_channel() {
    let model = lower(&parse("A -> B\nshow flow { thickness: calls }\n").tree);
    assert_eq!(model.things.len(), 2, "`show flow` is no thing");
    let dials = &model.shows[0].dials;
    assert_eq!(dials.len(), 1);
    assert_eq!(
        (dials[0].channel.as_str(), dials[0].field.as_str()),
        ("thickness", "calls")
    );
    assert_eq!(check("A -> B\nshow flow { thickness: calls }\n"), []);
}

#[test]
fn fmt_writes_the_braces_last_and_keeps_a_load_line() {
    let source = "load   data/calls.csv\nA -> B\nshow  flow {thickness:calls}  at depth 2\n";
    assert_eq!(
        format(source).unwrap(),
        "load data/calls.csv\nA -> B\nshow flow at depth 2 { thickness: calls }\n"
    );
}

#[test]
fn braces_that_hold_a_name_are_e0008() {
    let found = check("A -> B\nshow flow { thickness: calls, width }\n");
    assert_eq!(codes(&found), ["E0008"]);
    assert!(
        found[0].message.contains("`channel: field`"),
        "{}",
        found[0].message
    );
}

#[test]
fn an_unknown_channel_a_twice_bound_channel_and_another_lens_are_e0307() {
    let found = check("A -> B\nshow flow { colour: team }\n");
    assert_eq!(codes(&found), ["E0308"]);
    assert!(
        found[0].message.contains("`colour`"),
        "{}",
        found[0].message
    );
    let found = check("A -> B\nshow flow { thickness: calls, thickness: bytes }\n");
    assert_eq!(codes(&found), ["E0308"]);
    assert!(found[0].message.contains("twice"), "{}", found[0].message);
    let source = "story s {\n  A -> B\n}\nshow sequence of s { thickness: calls }\n";
    let found = check(source);
    assert_eq!(codes(&found), ["E0308"]);
    assert!(
        found[0].message.contains("`show sequence`"),
        "{}",
        found[0].message
    );
}

#[test]
fn rows_add_facts_to_things_and_links_by_name() {
    let source =
        "load teams.csv\nload calls.csv\nWeb app -> API\nAPI -> DB\nWeb app { owner: Apps }\n";
    let teams = "name,owner,tier\nWeb app,Web,1\nAPI,Platform,\n";
    let calls = "From,To,calls\nWeb app,API,\"1,200\"\nAPI,DB,7\n";
    let tables = [("teams.csv", teams), ("calls.csv", calls)];
    let (files, asked) = files(source, &tables);
    assert_eq!(asked, ["teams.csv", "calls.csv"]);
    let mut model = lower(&parse(source).tree);
    let found = data::join(&mut model, &files);
    assert!(found.is_empty(), "{found:?}");
    let fact = |key: &str, value: &str| Fact {
        key: key.to_owned(),
        value: value.to_owned(),
    };
    // A fact that the file states wins, and an empty cell states none.
    assert_eq!(
        model.things[0].facts,
        [fact("owner", "Apps"), fact("tier", "1")]
    );
    assert_eq!(model.things[1].facts, [fact("owner", "Platform")]);
    assert_eq!(model.links[0].facts, [fact("calls", "1,200")]);
    assert_eq!(model.links[1].facts, [fact("calls", "7")]);
}

#[test]
fn a_row_that_names_no_thing_is_w0800_with_the_name() {
    let source = "load t.csv\nload l.csv\nA -> B\n";
    let tables = [
        ("t.csv", "name,n\nA,1\nGhost,2\n,3\n"),
        ("l.csv", "from,to,n\nA,Nowhere,1\nB,A,2\n"),
    ];
    let found = checked(source, &tables);
    assert_eq!(codes(&found), ["W0800", "W0800"]);
    let message = &found[0].message;
    assert!(message.starts_with("2 rows of `t.csv`"), "{message}");
    assert!(message.contains("line 3 names `Ghost`"), "{message}");
    assert!(
        message.contains("line 4 has an empty first cell"),
        "{message}"
    );
    let message = &found[1].message;
    assert!(message.contains("names `Nowhere`"), "{message}");
    assert!(message.contains("the link `B -> A`"), "{message}");
    assert_eq!(&source[found[0].span.clone()], "t.csv");
}

#[test]
fn a_large_table_gives_one_w0800_that_counts_its_rows() {
    let rows = (0..10_000).map(|row| format!("Ghost {row},1\n"));
    let table = format!("name,n\n{}", rows.collect::<String>());
    let found = checked("load t.csv\nA -> B\n", &[("t.csv", &table)]);
    assert_eq!(codes(&found), ["W0800"]);
    let message = &found[0].message;
    assert!(message.starts_with("10000 rows of `t.csv`"), "{message}");
    assert!(message.contains("that name; and 9997 more."), "{message}");
}

#[test]
fn a_name_in_two_rows_is_w0804_and_the_first_row_wins() {
    let source = "load t.csv\nA -> B\n";
    let table = [("t.csv", "name,n\nA,1\nA,2\nB,3\nB,4\n")];
    let found = checked(source, &table);
    assert_eq!(codes(&found), ["W0804"]);
    assert!(
        found[0].message.contains("line 3; line 5"),
        "{}",
        found[0].message
    );
    let (files, _) = files(source, &table);
    let mut model = lower(&parse(source).tree);
    let _ = data::join(&mut model, &files);
    assert_eq!(model.things[0].facts[0].value, "1");
}

#[test]
fn a_path_outside_the_root_is_never_read() {
    let source = "load ../up.csv\nload /etc/x.csv\nload \"C:/x.csv\"\nA -> B\n";
    let (files, asked) = files(source, &[]);
    assert!(asked.is_empty(), "{asked:?}");
    assert_eq!(
        codes(&data::check(source, &files)),
        ["E0801", "E0801", "E0801"]
    );
}

#[test]
fn a_path_that_the_host_finds_outside_is_e0801() {
    let source = "load link.csv\nA -> B\n";
    let files = data::files(source, |_| Found::Outside);
    assert_eq!(codes(&data::check(source, &files)), ["E0801"]);
}

#[test]
fn a_file_that_is_gone_or_not_a_table_is_an_error() {
    let found = checked("load gone.csv\nA -> B\n", &[]);
    assert_eq!(codes(&found), ["E0800"]);
    assert!(
        found[0].message.contains("no file is there"),
        "{}",
        found[0].message
    );
    for (table, why) in [
        ("", "no header row"),
        ("name\nA\n", "one column"),
        ("name,\nA,1\n", "column 2 has no header"),
        ("name,n\nA,1,2\n", "line 2 has 3 cells"),
        ("name,n\n\"A,1\n", "line 2 does not close"),
    ] {
        let found = checked("load t.csv\nA -> B\n", &[("t.csv", table)]);
        assert_eq!(codes(&found), ["E0802"], "{table:?}");
        assert!(
            found[0].message.contains(why),
            "{table:?}: {}",
            found[0].message
        );
    }
    let found = checked("load t.json\nA -> B\n", &[("t.json", "name,n\nA,1\n")]);
    assert_eq!(codes(&found), ["E0802"]);
}

#[test]
fn a_host_that_reads_no_files_gives_e0800_and_check_alone_gives_nothing() {
    let source = "load data/calls.csv\nA -> B\n";
    assert_eq!(check(source), []);
    let found = data::check(source, &Files::new());
    assert_eq!(codes(&found), ["E0800"]);
    assert!(
        found[0].message.contains("reads no files"),
        "{}",
        found[0].message
    );
}

#[test]
fn a_where_clause_can_select_a_fact_from_a_table() {
    let source = "load t.csv\nA -> B\nB -> C\nshow flow where team is X\n";
    let table = [("t.csv", "name,team\nA,X\nB,X\n")];
    assert_eq!(codes(&check(source)), ["E0304"], "check alone has no table");
    assert_eq!(checked(source, &table), []);
}

#[test]
fn thickness_draws_the_reference_file_in_proportion_to_the_data() {
    let scene = scene(&thick());
    assert_eq!(scene.thickness.as_deref(), Some("calls"));
    let calls: Vec<f64> = CALLS
        .lines()
        .skip(1)
        .map(|line| line.rsplit(',').next().unwrap().parse().unwrap())
        .collect();
    let widths = widths(&scene);
    assert_eq!(widths.len(), calls.len());
    let largest = calls.iter().copied().fold(0.0, f64::max);
    for ((link, width), n) in widths.iter().zip(&calls) {
        // The table lists the links in the order of the model.
        assert!(
            (width - 6.0 * n / largest).abs() < 1e-9,
            "{link}: {width} for {n} of {largest}"
        );
    }
}

#[test]
fn a_link_with_no_number_draws_thinnest_and_is_w0801() {
    let source = "load l.csv\nA -> B\nB -> C\nC -> D\nshow flow { thickness: n }\n";
    let table = [("l.csv", "from,to,n\nA,B,100\nB,C,many\n")];
    let found = checked(source, &table);
    assert_eq!(codes(&found), ["W0801"]);
    assert!(
        found[0].message.contains("`B -> C` (many)"),
        "{}",
        found[0].message
    );
    let files = files(source, &table).0;
    let pictures = pictures_with(source, "t", &Theme::plain(), &files).unwrap();
    let widths: Vec<f64> = widths(&pictures[0].scene)
        .into_iter()
        .map(|w| w.1)
        .collect();
    assert_eq!(widths, [6.0, 1.0, 1.0]);
    let found = checked("A -> B\nshow flow { thickness: n }\n", &[]);
    assert_eq!(codes(&found), ["W0801"]);
    assert!(
        found[0].message.contains("No link states a number"),
        "{}",
        found[0].message
    );
}

#[test]
fn a_folded_link_carries_the_sum_of_its_links() {
    let source = "load l.csv\nG { B, C }\nA -> B\nA -> C\nshow flow at depth 1 { thickness: n }\n";
    let table = [("l.csv", "from,to,n\nA,B,2\nA,C,3\n")];
    let files = files(source, &table).0;
    let mut model = lower(&parse(source).tree);
    let _ = data::join(&mut model, &files);
    let show = &model.shows[0];
    let folded = lens::fold(&model, &lens::folds(&model, &lens::FLOW, show.depth).all());
    assert_eq!(folded.links.len(), 1);
    assert_eq!(folded.links[0].facts[0].value, "5");
}

#[test]
fn a_picture_with_thickness_is_the_same_bytes_on_every_run() {
    let source = thick();
    let files = files(&source, &[("data/calls.csv", CALLS)]).0;
    let svg = |files: &Files| {
        pictures_with(&source, "t", &Theme::plain(), files).unwrap()[0]
            .svg
            .clone()
    };
    let first = svg(&files);
    assert_eq!(first, svg(&files));
    assert!(first.contains(" stroke-width=\"6\""), "{first}");
    // Without the table, the picture is the plain flow of the reference file.
    let plain = pictures_with(CHECKOUT, "t", &Theme::plain(), &Files::new()).unwrap();
    let bare = pictures_with(&source, "t", &Theme::plain(), &Files::new()).unwrap();
    assert!(!bare[0].svg.contains("stroke-width"));
    assert_eq!(plain[0].scene.shapes.len(), bare[0].scene.shapes.len());
}

#[test]
fn braces_that_hold_a_name_stay_a_name() {
    // No `word:` in the braces: a group named `show flow`.
    let model = lower(&parse("show flow { A, B }\nA -> B\n").tree);
    assert_eq!(model.shows, []);
    assert_eq!(model.things[0].name, "show flow");
    // Braces glued to a word are characters of a name, even with a colon.
    for source in [
        "A -> B\nshow rings from GET /users/{id}\n",
        "A -> B\nshow rings from GET /users/{id:int}\n",
    ] {
        let found = check(source);
        assert_eq!(codes(&found), ["E0004"], "{source}");
    }
    // Braces after a space with `word:` are dials, after any clause.
    let found = check("A -> B\nshow rings from A { thickness: calls }\n");
    assert_eq!(codes(&found), ["E0308"]);
    assert!(
        found[0].message.contains("`show rings`"),
        "{}",
        found[0].message
    );
}

#[test]
fn a_quoted_key_in_the_braces_is_a_dial_too() {
    // N0101 may remove the quotes, so the line means the same with them.
    let source = "A -> B\nshow flow { \"thickness\": calls }\n";
    let model = lower(&parse(source).tree);
    assert_eq!(model.things.len(), 2);
    assert_eq!(model.shows[0].dials[0].channel, "thickness");
}

#[test]
fn a_name_that_reads_as_a_load_line_keeps_its_quotes() {
    let source = "\"load x.csv\" -> B\n\"load x.csv\"\n";
    // No N0101 note offers to remove the quotes.
    assert_eq!(check(source), []);
    assert_eq!(format(source).unwrap(), source);
    let fixed = horsegirl_core::check::fix_all(source).text;
    assert_eq!(fixed, source);
    assert_eq!(lower(&parse(&fixed).tree).loads, []);
    // convert writes the Mermaid label in quotes.
    let mermaid = "graph TD\n  a[load x.csv] --> b\n";
    let converted = horsegirl_core::mermaid::convert(mermaid, "t").unwrap().text;
    assert!(converted.contains("\"load x.csv\""), "{converted}");
    assert_eq!(lower(&parse(&converted).tree).loads, []);
}

#[test]
fn a_load_line_in_a_wrong_form_is_w0802() {
    for source in [
        "load a.csv, b.csv\nA -> B\n",
        "load x.csv @ src/a.rs:1\nA -> B\n",
        "load x.csv extra\nA -> B\n",
        "load x.csv { owner: X }\nA -> B\n",
        "G { load x.csv }\nA -> B\n",
    ] {
        let found = check(source);
        let warned: Vec<_> = found.iter().filter(|d| d.code == "W0802").collect();
        assert_eq!(warned.len(), 1, "{source}: {found:?}");
        assert!(
            warned[0].message.contains("`load data/calls.csv`"),
            "{source}"
        );
        assert_eq!(lower(&parse(source).tree).loads, [], "{source}");
    }
    // A quoted name is a thing on purpose, and `load balancer` holds no path.
    let quiet = check("\"load x.csv\" -> B\nload balancer -> B\n");
    assert!(quiet.iter().all(|d| d.code != "W0802"), "{quiet:?}");
}

#[test]
fn a_negative_or_infinite_number_is_no_number() {
    let source = "load l.csv\nA -> B\nB -> C\nC -> D\nshow flow { thickness: n }\n";
    let table = [("l.csv", "from,to,n\nA,B,10\nB,C,-5\nC,D,inf\n")];
    let found = checked(source, &table);
    assert_eq!(codes(&found), ["W0801"]);
    assert!(
        found[0].message.contains("`B -> C` (-5)"),
        "{}",
        found[0].message
    );
    assert!(
        found[0].message.contains("`C -> D` (inf)"),
        "{}",
        found[0].message
    );
}

#[test]
fn the_largest_number_is_6_px_and_never_infinite() {
    let source = "load l.csv\nA -> B\nB -> C\nshow flow { thickness: n }\n";
    let table = [("l.csv", "from,to,n\nA,B,1.7e308\nB,C,8.5e307\n")];
    let files = files(source, &table).0;
    let pictures = pictures_with(source, "t", &Theme::plain(), &files).unwrap();
    let widths: Vec<f64> = widths(&pictures[0].scene)
        .into_iter()
        .map(|w| w.1)
        .collect();
    assert_eq!(widths, [6.0, 3.0]);
    assert!(
        pictures[0].svg.contains("stroke-width=\"6\""),
        "{}",
        pictures[0].svg
    );
    assert!(!pictures[0].svg.contains("inf"));
}

#[test]
fn a_fold_keeps_small_numbers_skips_others_and_stops_at_the_largest() {
    let fold = |rows: &str| {
        let source = "load l.csv\nG { B, C, D }\nA -> B\nA -> C\nA -> D\nshow flow at depth 1 { thickness: n }\n";
        let table = [("l.csv", rows)];
        let files = files(source, &table).0;
        let mut model = lower(&parse(source).tree);
        let _ = data::join(&mut model, &files);
        let folded = lens::fold(&model, &lens::folds(&model, &lens::FLOW, Some(1)).all());
        folded.links[0].facts[0].value.clone()
    };
    assert_eq!(
        fold("from,to,n\nA,B,0.001\nA,C,0.001\nA,D,0.001\n"),
        "0.003"
    );
    assert_eq!(fold("from,to,n\nA,B,many\nA,C,2\nA,D,3\n"), "5");
    assert_eq!(fold("from,to,n\nA,B,2\nA,C,many\nA,D,3\n"), "5");
    let largest = fold("from,to,n\nA,B,1.7e308\nA,C,1.7e308\nA,D,1\n");
    assert_eq!(largest, "1.79769313486e308");
    assert_eq!(fold("from,to,n\nA,B,0.1\nA,C,0.2\nA,D,many\n"), "0.3");
}

#[test]
fn csv_reads_doubled_quotes_and_drops_a_byte_order_mark() {
    let source = "load t.csv\nA -> B\n\"say \"\"hi\"\"\" -> A\n";
    let source = source.replace("\"say \"\"hi\"\"\"", "Say");
    let table = [(
        "t.csv",
        "\u{feff}name,note\nA,\"say \"\"hi\"\", then go\"\n",
    )];
    let (files, _) = files(&source, &table);
    let mut model = lower(&parse(&source).tree);
    let found = data::join(&mut model, &files);
    assert_eq!(found, []);
    assert_eq!(model.things[0].facts[0].key, "note");
    assert_eq!(model.things[0].facts[0].value, "say \"hi\", then go");
}

#[test]
fn a_table_with_carriage_returns_or_two_like_headers_is_e0802() {
    for (table, why) in [
        ("name,n\rA,1\r", "carriage return alone"),
        ("name,n,n\nA,1,2\n", "the header `n` names two columns"),
    ] {
        let found = checked("load t.csv\nA -> B\n", &[("t.csv", table)]);
        assert_eq!(codes(&found), ["E0802"], "{table:?}");
        assert!(found[0].message.contains(why), "{}", found[0].message);
    }
    // A line feed after each carriage return is a Windows line end.
    assert_eq!(
        checked("load t.csv\nA -> B\n", &[("t.csv", "name,n\r\nA,1\r\n")]),
        []
    );
}

#[test]
fn a_table_that_is_not_utf8_is_w0803() {
    let found = checked(
        "load t.csv\nA -> B\n",
        &[("t.csv", "name,n\nA,1\nB\u{fffd},2\n")],
    );
    assert_eq!(codes(&found), ["W0800", "W0803"]);
}

#[test]
fn fmt_keeps_the_meaning_of_braces_after_the_lens() {
    for source in [
        "A -> B\nshow flow{thickness: calls}\n",
        "A -> B\nshow flow{owner: team}\n",
        "A -> B\nshow flow { owner: team }\n",
        "A -> B\nshow flow { A, B }\n",
        "A -> B\nshow flow at depth 1{owner: team}\n",
        "A -> B\nshow flow where tier is gold{thickness: calls}\n",
    ] {
        let formatted = format(source).unwrap();
        assert_eq!(
            codes(&check(source)),
            codes(&check(&formatted)),
            "{source:?} -> {formatted:?}"
        );
        let before = lower(&parse(source).tree);
        let after = lower(&parse(&formatted).tree);
        assert_eq!(
            before.shows.len(),
            after.shows.len(),
            "{source:?} -> {formatted:?}"
        );
        assert_eq!(
            before.things.len(),
            after.things.len(),
            "{source:?} -> {formatted:?}"
        );
    }
    // Braces glued to a name after `from` stay in the name, as in a path.
    let found = check("A -> B\nshow rings from A{thickness: calls}\n");
    assert_eq!(codes(&found), ["E0004"]);
    // A `{` straight after the lens binds, with or without a space.
    let model = lower(&parse("A -> B\nshow flow{thickness: calls}\n").tree);
    assert_eq!(model.shows[0].dials[0].field, "calls");
}

#[test]
fn a_byte_order_mark_before_from_still_names_links() {
    let source = "load l.csv\nA -> B\n";
    let table = [("l.csv", "\u{feff}from,to,n\nA,B,4\n")];
    let (files, _) = files(source, &table);
    let mut model = lower(&parse(source).tree);
    let found = data::join(&mut model, &files);
    assert_eq!(found, []);
    assert_eq!(model.links[0].facts[0].value, "4");
}

#[test]
fn one_row_takes_a_singular_verb() {
    let found = checked(
        "load t.csv\nA -> B\n",
        &[("t.csv", "name,n\nGhost,1\nA,1\nA,2\n")],
    );
    assert_eq!(codes(&found), ["W0800", "W0804"]);
    assert!(
        found[0]
            .message
            .starts_with("1 row of `t.csv` names no thing"),
        "{}",
        found[0].message
    );
    assert!(
        found[0].message.contains("so its facts"),
        "{}",
        found[0].message
    );
    assert!(
        found[1]
            .message
            .starts_with("1 row of `t.csv` names a thing"),
        "{}",
        found[1].message
    );
}

/// What a file means, without its spans: each thing with its parent and
/// facts, each link, each `show` line and each `load` line.
fn meaning(source: &str) -> String {
    let model = lower(&parse(source).tree);
    let things: Vec<_> = model
        .things
        .iter()
        .map(|t| (t.name.clone(), t.parent, t.facts.clone()))
        .collect();
    let links: Vec<_> = model.links.iter().map(|l| (l.from, l.to)).collect();
    let shows: Vec<_> = model
        .shows
        .iter()
        .map(|s| (s.lens.clone(), s.arg.clone(), s.depth, s.dials.len()))
        .collect();
    let loads: Vec<_> = model.loads.iter().map(|l| l.path.clone()).collect();
    format!(
        "{things:?} {links:?} {shows:?} {loads:?} {}",
        model.stories.len()
    )
}

#[test]
fn fmt_and_fix_never_turn_a_show_like_thing_into_a_line() {
    let names = [
        "show flow",
        "show flow at depth 1",
        "show flow where tier is gold",
        "show rings from A",
        "show sequence of S",
        "show",
        "story S",
        "load x.csv",
        "load data/x.csv",
    ];
    let forms = [
        "{n}\nA -> B\n",
        "{n} -> B\n",
        "{n} {{ owner: X }}\nA -> B\n",
        "{n}{{owner: X}}\nA -> B\n",
        "{n}{{thickness: calls}}\nA -> B\n",
        "G {{ {n} }}\nA -> B\n",
    ];
    let mut tried = 0;
    for name in names {
        for quoted in [name.to_owned(), format!("\"{name}\"")] {
            for form in forms {
                let source = form
                    .replace("{n}", &quoted)
                    .replace("{{", "{")
                    .replace("}}", "}");
                // A line with an error states nothing yet, and its fix may
                // make it a `show` line, as `show rings from A -> B` asks.
                let errors = check(&source)
                    .iter()
                    .filter(|d| d.code.starts_with('E'))
                    .count();
                if errors > 0 {
                    continue;
                }
                let fixed = horsegirl_core::check::fix_all(&source).text;
                assert_eq!(
                    meaning(&fixed),
                    meaning(&source),
                    "fix: {source:?} -> {fixed:?}"
                );
                let Ok(formatted) = format(&source) else {
                    continue;
                };
                tried += 1;
                assert_eq!(
                    meaning(&formatted),
                    meaning(&source),
                    "fmt: {source:?} -> {formatted:?}"
                );
                assert_eq!(
                    format(&formatted).unwrap(),
                    formatted,
                    "fmt is stable: {source:?}"
                );
            }
        }
    }
    assert!(tried > 50, "{tried}");
}
