//! `load` and the braces of a `show` line: the tables that a file loads, the
//! facts that they add, and links as wide as a number.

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
    let (model, found) = data::join(&lower(&parse(source).tree), &files);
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
        ("t.csv", "name,n\nA,1\nGhost,2\n"),
        ("l.csv", "from,to,n\nA,Nowhere,1\nB,A,2\n"),
    ];
    let found = checked(source, &tables);
    assert_eq!(codes(&found), ["W0800", "W0800", "W0800"]);
    assert!(
        found[0].message.contains("Line 3 of `t.csv` names `Ghost`"),
        "{}",
        found[0].message
    );
    assert!(
        found[1].message.contains("names `Nowhere`"),
        "{}",
        found[1].message
    );
    assert!(
        found[2].message.contains("the link `B -> A`"),
        "{}",
        found[2].message
    );
    assert_eq!(&source[found[0].span.clone()], "t.csv");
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
    let model = data::join(&lower(&parse(source).tree), &files).0;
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
