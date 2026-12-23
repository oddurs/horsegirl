use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use horsegirl_core::add::add_with;
use horsegirl_core::check::fix_all_with;
use horsegirl_core::data::{self, Files};
use horsegirl_core::diagnostic::{Diagnostic, LineIndex, Severity};
use horsegirl_core::import::{
    self, Dependency, DependencyKind, Member, Workspace, first_diff_line, splice_region,
};
use horsegirl_core::lens::{NamedSeed, SeedUnit};
use horsegirl_core::model::lower;
use horsegirl_core::picture::{
    Picture, Version, Wanted, diffs_seeded, pictures_seeded, texts_with,
};
use horsegirl_core::syntax::parse;
use horsegirl_core::terminal::{self, Charset};
use horsegirl_core::theme::{self, Theme};
use horsegirl_core::verify::{Found, verify};
use horsegirl_core::{describe, format, mermaid, model, query, suggest as lenses, syntax};

mod mcp;

// The site lists the commands from the Commands block, read to the end of
// this text, so the block stays last.
const USAGE: &str = "\
horsegirl: an agent-first diagram language
Usage: horsegirl <command> [options] [FILE]

FILE is `-` or absent for stdin. Exit codes: 0 ok, 1 error, 2 bad arguments.
Run `horsegirl <command> --help` for the options of one command.

Commands:
  spec       Print the one-page language card
  check      Print every diagnostic of a file, each with its fix
  fix        Apply every safe fix to a file
  fmt        Print a file in its one canonical form
  add        Append a fact to a file and change no other byte
  draw       Draw a file as SVG, Mermaid or text
  convert    Write a Mermaid flowchart or sequence diagram in horsegirl
  import     Import cited facts from another source, such as Cargo
  diff       Draw what changed between two versions of a file
  describe   Print what each picture of a file shows, and its faults
  query      Answer a question about the paths and the owners of a file
  suggest    Print which lenses the facts of a file support
  verify     Report each citation that no longer holds
  theme      Check the contrast and the owner colours of a theme
  mcp        Serve all but convert, diff, import, verify and theme over MCP
  --version  Print the version
  --help     Print this help";

const SPEC_USAGE: &str = "\
Usage: horsegirl spec

Prints the language card: the whole language on one page. Read it before you
write a file.";

const CHECK_USAGE: &str = "\
Usage: horsegirl check [--root DIR] [--json] [FILE]

Prints every diagnostic of FILE: its code, its place, what to do next and,
where one exists, the exact fix. Exits 0 when no diagnostic is an error, and
1 when one is. Warnings and notes do not change the exit code. Reads each
table that a `load` line names, as verify reads a cited file.

  --root DIR  The repository root that a `load` path is read from. When
              absent, as verify finds it.
  --json      Print one JSON object on one line for each diagnostic, and
              nothing else. docs/diagnostics.md states the shape.";

const FIX_USAGE: &str = "\
Usage: horsegirl fix [--root DIR] [--json] [FILE]

Applies every safe fix that check gives for FILE, and changes no other byte.
Then checks again and applies each safe fix that appears, until none is left.
Writes FILE in place, or prints the result when the input is standard input.
Then prints to standard error each diagnostic that is left. A suggested fix
is left for you to decide. Exits 1 when an error is left.

  --root DIR  The root that a `load` table is read from, as for verify.
  --json      Print each diagnostic that is left as one JSON object on one
              line.";

const FMT_USAGE: &str = "\
Usage: horsegirl fmt [--check | --write] [FILE]

Prints FILE in its canonical form. With --check, prints nothing and exits 1
when the file would change. With --write, replaces FILE with its canonical
form, only when the text changes, and prints nothing. --write needs a FILE and
cannot join --check. A file with an error has no canonical form: fmt
names each error and exits 1. A bare name that needs quotes and holds a `\"`
has none either: fmt names it and exits 1.";

const ADD_USAGE: &str = "\
Usage: horsegirl add FILE FACT

Appends FACT to the end of FILE in canonical form, and changes no byte before
it. The fact is fixed first, so `A -> B -> C` adds `A -> B` and `B -> C`.
Prints each line added. A statement that FILE makes already is skipped, and
the command prints the line where it is. Exits 0 for both.
It exits 1, and leaves FILE as it is, when FILE has an error, when the fact
has one, or when the fact gives a key a second value. FILE is checked with
the tables that its `load` lines name, from the root that verify finds.";

const DRAW_USAGE: &str = "\
Usage: horsegirl draw [--to svg|mermaid|text] [-o OUT] [--theme THEME] [--json]
         [--width N] [--chars ascii|boxes] [--from mermaid] [--root DIR]
         [--seed SVG | --fresh] [FILE]

Draws FILE through the lens of each `show` line, or through flow. Writes the
picture beside FILE, or to OUT; `-o -`, or stdin with no -o, prints it. Several
`show` lines give one picture each, <stem>-<lens>, in the directory OUT. A file
with an error gives no picture. An SVG flow holds its places: draw keeps those
of the file that it replaces, so a second draw writes the same bytes.

  --to FORMAT    svg (default); mermaid (.mmd), with a warning for each rule,
                 fact or clause it has no form for; or text (.txt), a flow on
                 character cells. Only `show flow` draws as text.
  -o OUT         The path to write the picture to.
  --theme THEME  plain (default), rosette, blueprint, ink, or a theme file.
  --seed SVG     Keep the places of this picture instead.
  --fresh        Keep no earlier places.
  --width N      Text: the most columns, 100 when absent. Wider gives E0306.
  --chars SET    Text: ascii (default), or boxes for box-drawing glyphs.
  --from mermaid Read FILE as Mermaid, as a FILE that ends in .mmd is.
  --root DIR     The root that a `load` table is read from, as for verify.
  --json         Print each diagnostic as one JSON object on one line.";

const SUGGEST_USAGE: &str = "\
Usage: horsegirl suggest [--json] [FILE]

Prints one line for each lens on the language card: whether `show <lens>`
draws from the facts of FILE, which facts are missing and what to add, or that
this version does not draw the lens. Reads the facts that parse, so it works
on a file that is not finished. Exits 0.

  --json  Print one JSON object on one line for each lens, with `state` as
          drawn, missing or not-drawn, and the missing facts as `missing`.";
const CONVERT_USAGE: &str = "\
Usage: horsegirl convert [--from mermaid] [-o OUT] [--json] [FILE]

Reads a Mermaid flowchart, `flowchart` or `graph`, and prints the same things,
links, labels and subgraphs in horsegirl, or writes them to OUT. A node label
becomes a name, and two nodes that share a label become two things. Styles,
shapes and the look of an arrow are dropped.
A Mermaid `sequenceDiagram` becomes one story: each message is a step, in
order, and the file ends with `show sequence of` the story. The story takes
its name from `title`, or else from FILE (`Sequence` for standard input).
A participant is a thing, a note is a `note` fact and a box is a group.
Each line that cannot be converted gives a warning that names it, on
standard error. convert reads FILE as Mermaid when it ends in .mmd, or with
--from mermaid. Exits 0 when the file converts, and 1 when it is neither.

  --from mermaid  Read FILE, or standard input, as Mermaid.
  -o OUT          The path to write the horsegirl file to. It must not be FILE;
                  off Unix, a hard link to FILE is not found.
  --json          Print each warning as one JSON object on one line.";

const IMPORT_USAGE: &str = "\
Usage: horsegirl import cargo [--root DIR] [--into FILE] [--check] [MANIFEST]

Imports the dependency graph of a Cargo workspace as cited facts in a marked
region. MANIFEST defaults to Cargo.toml and must be inside the root. Runs
`cargo metadata --no-deps --offline` with RUSTUP_AUTO_INSTALL=0, so import
trusts the checkout as `cargo build` does: never run import on a checkout
you would not build. Exits 0 on success, 1 on error or drift, 2 on bad args.

  --root DIR   The repository root for citations. When absent, the nearest
               folder above --into FILE, or above the current folder, that
               holds .git, or else the current folder.
  --into FILE  Replace the cargo region in FILE, or append a blank line and
               the region when FILE has none. Creates FILE when missing.
               FILE must not be a manifest of the workspace.
  --check      Verify that FILE holds the same cargo region. Needs --into.
               Writes nothing; exits 1 with the first differing line.";

const THEME_USAGE: &str = "\
Usage: horsegirl theme check THEME

Measures THEME in light and in dark mode: the contrast of each text colour
with each fill it sits on, which must be at least 4.5:1, and the CIEDE2000
distance of each pair of owner colours under typical vision, deuteranopia,
protanopia and tritanopia, which must be at least 10. Prints each measure
that fails and what to change, then a count. Exits 0 when every measure
passes, 1 when one fails, and 2 when THEME cannot be read.

THEME is plain, rosette, blueprint, ink, or a theme file: a JSON object that
maps a token to its light and dark colour, such as {\"ink\": [\"#1F2328\",
\"#E6E8EB\"]}, and \"font\" to a font stack. A token the file does not name
keeps its plain value. docs/theme.md lists the tokens.";

const DESCRIBE_USAGE: &str = "\
Usage: horsegirl describe [--root DIR] [--seed SVG] [--json] [FILE]

Prints what the picture of FILE shows, as draw would draw it: the count of
things, groups and links, the deepest path, the busiest thing, each handoff
between two owners, the drawn size, and the number of overlaps and crossings.
A good picture has 0 overlaps. A file with several `show` lines gives one
block for each, headed by its lens. The SVG holds the same text in its desc.
A file with an error gives no picture: describe names each error and exits 1.

  --root DIR  The root that a `load` table is read from, as for verify.
  --seed SVG  Read back the picture that keeps the places of this one, as
              draw --seed draws it. describe looks for no file on its own.
  --json      Print each picture as one JSON object on one line, in the order
              of the `show` lines, and each diagnostic as JSON on standard
              error.";

const QUERY_USAGE: &str = "\
Usage: horsegirl query QUESTION [--root DIR] [FILE]

Answers QUESTION about FILE, one line for each path or owner. QUESTION is one
of these forms. Write a name as a file writes it, in double quotes when it
holds the word `to` or a `\"`.

  paths A to B   every path from A to B
  reaches X      every path to X from a thing that no link reaches
  from X         every path from X to a thing that links to nothing
  owners of S    the owners of the things in story S, in step order

A path follows links, never a `-x` rule, and holds no thing twice. An answer
lists at most 100 paths. A file with an error gives no answer: query names
each error and exits 1. A question that is none of the forms, or a name that
is no thing or story, exits 2. --root DIR is the root that a `load` table is
read from, as for verify.";

const DIFF_USAGE: &str = "\
Usage: horsegirl diff [-o OUT] [--theme THEME] [--read-back] [--root DIR]
                      [--seed SVG] [--json] BEFORE AFTER

Draws one SVG picture of what changed from BEFORE to AFTER, two versions of a
file: what AFTER adds in the accent colour, and what it removes dotted. A flow
keeps the places of BEFORE. The show lines of AFTER choose the pictures. When
nothing changed, it is the picture of draw. One file can be `-`, for stdin:

  git show main:system.horse | horsegirl diff - system.horse

  -o OUT         Write the SVG to OUT, or print it when absent. When AFTER has
                 several show lines, OUT is a directory and is required.
  --theme THEME  A theme that ships, or the path of a theme file.
  --seed SVG     The picture of BEFORE that a reader saw. BEFORE keeps its
                 places.
  --read-back    Print no picture, but what each one shows, as describe does,
                 and what was added, removed and changed.
  --root DIR     The repository root that a load path is read from. When
                 absent, as verify finds it for each file.
  --json         Print one JSON object on one line for each diagnostic, and
                 for each read-back.";

const VERIFY_USAGE: &str = "\
Usage: horsegirl verify [--root DIR] [--json] [FILE]

Reads the file that each citation `@ path:line` of FILE names, and reports a
citation that no longer holds: E0700 when the file is gone, with its old
path; E0701 when the path leaves the root; E0702 when the line is past the
end of the file; and E0703 when the line names neither end of its link or
rule. A suggested fix cites the nearest line that names both ends. Each error
of check comes first. Exits 0 when no diagnostic is an error, and 1 when one
is.

  --root DIR  The repository root. A path is read from it, and never from
              outside it. When absent, the nearest folder above FILE, or
              above the current folder for standard input, that holds .git,
              or else the folder of FILE.
  --json      Print one JSON object on one line for each diagnostic.";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let command = args.next();
    let rest: Vec<String> = args.collect();
    match command.as_deref() {
        Some("spec") => spec(&rest),
        Some("check") => run("check", CHECK_USAGE, &["--root"], rest, |options| {
            check_command(&options)
        }),
        Some("fix") => run("fix", FIX_USAGE, &["--root"], rest, |options| fix(&options)),
        Some("fmt") => run("fmt", FMT_USAGE, &["--check", "--write"], rest, |options| {
            fmt(&options)
        }),
        Some("add") => add_command(&rest),
        Some("draw") => run(
            "draw",
            DRAW_USAGE,
            &[
                "--to", "-o", "--theme", "--from", "--width", "--chars", "--root", "--seed",
                "--fresh",
            ],
            rest,
            draw,
        ),
        Some("convert") => run(
            "convert",
            CONVERT_USAGE,
            &["-o", "--from"],
            rest,
            |options| convert(&options),
        ),
        Some("import") => import_command(&rest),
        Some("diff") => diff_command(rest),
        Some("describe") => run(
            "describe",
            DESCRIBE_USAGE,
            &["--root", "--seed"],
            rest,
            |options| describe(&options),
        ),
        Some("query") => query_command(rest),
        Some("suggest") => run("suggest", SUGGEST_USAGE, &[], rest, |options| {
            suggest(&options)
        }),
        Some("verify") => run("verify", VERIFY_USAGE, &["--root"], rest, |options| {
            verify_command(&options)
        }),
        Some("theme") => theme_command(&rest),
        Some("mcp") => mcp::main(&rest),
        Some("--version" | "-V") => {
            println!("horsegirl {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--help" | "-h") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("horsegirl: unknown command `{other}`\n\n{USAGE}");
            ExitCode::from(2)
        }
        None => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn spec(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        None => {
            print!("{}", horsegirl_core::SPEC);
            ExitCode::SUCCESS
        }
        Some("--help" | "-h") => {
            println!("{SPEC_USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("horsegirl spec: unexpected `{other}`\n\n{SPEC_USAGE}");
            ExitCode::from(2)
        }
    }
}

/// The command line of one command, read.
struct Options {
    json: bool,
    /// `--check`, the one switch of `fmt`.
    check: bool,
    /// `--write`, the other switch of `fmt`.
    write: bool,
    /// The value of each option that takes one, such as `-o`. The switch
    /// `--fresh` is here with an empty value.
    values: Vec<(&'static str, String)>,
    input: Input,
}

impl Options {
    fn value(&self, name: &str) -> Option<&str> {
        let found = self.values.iter().find(|(key, _)| *key == name);
        found.map(|(_, value)| value.as_str())
    }
}

struct Input {
    /// The file, or `None` for standard input.
    path: Option<PathBuf>,
    /// What a diagnostic calls the file.
    label: String,
    source: String,
}

/// Reads the command line of `name` and its input, then runs `command`.
///
/// Every command but `fmt` and `query` takes `--json`. `extra` names the other options of
/// the command: `--check` and `--write` are switches, and every other one takes a value.
fn run(
    name: &str,
    usage: &str,
    extra: &[&'static str],
    args: Vec<String>,
    command: impl FnOnce(Options) -> ExitCode,
) -> ExitCode {
    let usage_error = |message: String| {
        eprintln!("horsegirl {name}: {message}\n\n{usage}");
        ExitCode::from(2)
    };
    let mut json = false;
    let mut check = false;
    let mut write = false;
    let mut values = Vec::new();
    let mut file: Option<String> = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{usage}");
                return ExitCode::SUCCESS;
            }
            "--json" if !["fmt", "query"].contains(&name) => json = true,
            "--check" if extra.contains(&"--check") => check = true,
            "--write" if extra.contains(&"--write") => write = true,
            "--fresh" if extra.contains(&"--fresh") => values.push(("--fresh", String::new())),
            option if extra.contains(&option) => {
                let key = extra.iter().find(|known| **known == option).copied();
                let (Some(key), Some(value)) = (key, args.next()) else {
                    return usage_error(format!("`{option}` needs a value"));
                };
                if values.iter().any(|(seen, _)| *seen == key) {
                    return usage_error(format!("`{option}` is given twice"));
                }
                // Checked before the input is read, so a mistake in the
                // command line is named first.
                if let Some(message) = bad_value(key, &value) {
                    return usage_error(message);
                }
                values.push((key, value));
            }
            option if option.starts_with('-') && option != "-" => {
                return usage_error(format!("unknown option `{option}`"));
            }
            _ if file.is_some() => return usage_error("one file at a time".to_owned()),
            _ => file = Some(arg),
        }
    }
    let path = file.filter(|file| file != "-").map(PathBuf::from);
    if write && check {
        return usage_error("`--write` and `--check` cannot be used together".to_owned());
    }
    if let Some(message) = clash(&values) {
        return usage_error(message);
    }
    if write && path.is_none() {
        return usage_error("`--write` needs a FILE, not standard input".to_owned());
    }
    let label = path
        .as_ref()
        .map_or_else(|| "<stdin>".to_owned(), |path| path.display().to_string());
    let read = if let Some(path) = &path {
        std::fs::read_to_string(path)
    } else {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).map(|_| text)
    };
    let source = match read {
        Ok(source) => source,
        Err(error) => {
            eprintln!("horsegirl {name}: cannot read {label}: {error}");
            return ExitCode::from(2);
        }
    };
    command(Options {
        json,
        check,
        write,
        values,
        input: Input {
            path,
            label,
            source,
        },
    })
}

/// What is wrong with `value` for the option `key`, when something is.
fn bad_value(key: &str, value: &str) -> Option<String> {
    match key {
        "--to" if !["svg", "mermaid", "text"].contains(&value) => Some(format!(
            "`--to {value}` is not a format; the formats are svg, mermaid and text"
        )),
        "--width" if !value.parse::<usize>().is_ok_and(|n| n > 0) => Some(format!(
            "`--width {value}` is not a number of columns; write a whole number above 0, such as `--width 100`"
        )),
        "--chars" if value != "ascii" && value != "boxes" => Some(format!(
            "`--chars {value}` is not a set of characters; the sets are ascii and boxes"
        )),
        "--from" if value != "mermaid" => Some(format!(
            "`--from {value}` is not a format; mermaid is the only one"
        )),
        _ => None,
    }
}

/// Two options that cannot be used together, or an option that needs
/// another, when the command line has one.
fn clash(values: &[(&'static str, String)]) -> Option<String> {
    let to = values
        .iter()
        .find(|(key, _)| *key == "--to")
        .map(|(_, value)| value.as_str());
    let given = |name: &str| values.iter().any(|(key, _)| *key == name);
    let fresh = given("--fresh");
    if given("--seed") && fresh {
        return Some(
            "`--seed` reads an earlier picture and `--fresh` reads none; remove one".to_owned(),
        );
    }
    let option = if fresh { "--fresh" } else { "--seed" };
    if to == Some("text") && (given("--seed") || fresh) {
        return Some(format!(
            "text pictures take no seed, so `{option}` has no effect; remove `{option}`"
        ));
    }
    if to == Some("mermaid") && (given("--seed") || fresh) {
        return Some(format!(
            "a Mermaid block holds no places, so `{option}` has no effect; remove `{option}`"
        ));
    }
    if to == Some("mermaid") && given("--theme") {
        return Some(
            "`--theme` colours an SVG picture, and a Mermaid block has no theme; remove `--theme`"
                .to_owned(),
        );
    }
    if to == Some("text") && given("--theme") {
        return Some(
            "`--theme` colours an SVG picture, and a text picture has no colour; remove `--theme`"
                .to_owned(),
        );
    }
    ["--width", "--chars"]
        .into_iter()
        .find(|option| to != Some("text") && given(option))
        .map(|option| {
            format!("`{option}` sets a text picture; add `--to text`, or remove `{option}`")
        })
}

/// The diagnostics of `input`: one JSON object on each line, or the text form
/// with a blank line between two diagnostics.
fn report(input: &Input, diagnostics: &[Diagnostic], json: bool) -> String {
    let lines = LineIndex::new(&input.source);
    if json {
        let objects = diagnostics.iter().map(|d| d.to_json(&lines) + "\n");
        objects.collect()
    } else {
        let blocks = diagnostics.iter().map(|d| d.render(&lines, &input.label));
        blocks.collect::<Vec<_>>().join("\n")
    }
}

/// [`report`] for a command that reads two files: each JSON object names its
/// file, as the text form does.
fn report_in(input: &Input, diagnostics: &[Diagnostic], json: bool) -> String {
    if !json {
        return report(input, diagnostics, json);
    }
    let lines = LineIndex::new(&input.source);
    let object = |d: &Diagnostic| d.to_json_in(&lines, Some(&input.label)) + "\n";
    diagnostics.iter().map(object).collect()
}

fn errors(diagnostics: &[Diagnostic]) -> usize {
    let errors = diagnostics
        .iter()
        .filter(|d| d.severity() == Severity::Error);
    errors.count()
}

/// The count of each severity, as a person reads it.
fn summary(diagnostics: &[Diagnostic]) -> String {
    let count = |severity: Severity| {
        let found = diagnostics.iter().filter(|d| d.severity() == severity);
        let n = found.count();
        let word = severity.word();
        if n == 1 {
            format!("1 {word}")
        } else {
            format!("{n} {word}s")
        }
    };
    format!(
        "{}, {}, {}",
        count(Severity::Error),
        count(Severity::Warning),
        count(Severity::Note)
    )
}

fn exit(diagnostics: &[Diagnostic]) -> ExitCode {
    if errors(diagnostics) > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn check_command(options: &Options) -> ExitCode {
    let input = &options.input;
    let files = match tables("check", options) {
        Ok(files) => files,
        Err(code) => return code,
    };
    let diagnostics = data::check(&input.source, &files);
    print!("{}", report(input, &diagnostics, options.json));
    if !options.json {
        let separator = if diagnostics.is_empty() { "" } else { "\n" };
        println!("{separator}{}: {}", input.label, summary(&diagnostics));
    }
    exit(&diagnostics)
}

fn verify_command(options: &Options) -> ExitCode {
    let input = &options.input;
    let root = match repository_root(options) {
        Ok(root) => root,
        Err(message) => {
            eprintln!("horsegirl verify: {message}");
            return ExitCode::from(2);
        }
    };
    let files = match tables("verify", options) {
        Ok(files) => files,
        Err(code) => return code,
    };
    let mut diagnostics: Vec<Diagnostic> = data::check(&input.source, &files)
        .into_iter()
        .filter(|d| d.severity() == Severity::Error)
        .collect();
    diagnostics.extend(verify(&input.source, |path| read_cited(&root, path)));
    diagnostics.sort_by(|a, b| (a.span.start, a.code).cmp(&(b.span.start, b.code)));
    print!("{}", report(input, &diagnostics, options.json));
    if !options.json {
        let separator = if diagnostics.is_empty() { "" } else { "\n" };
        println!("{separator}{}: {}", input.label, summary(&diagnostics));
    }
    exit(&diagnostics)
}

/// Each table that a `load` line of the input names, read from the
/// repository root as verify reads a cited file. The root is found only when
/// the input has a `load` line. A root that cannot be read exits 2.
fn tables(command: &str, options: &Options) -> Result<Files, ExitCode> {
    let input = &options.input;
    let root = options.value("--root");
    tables_of(command, &input.source, root, input.path.as_deref())
}

/// [`tables`] of `source`, the text of the file at `path`, or of standard
/// input when `path` is `None`, with `root` as `--root` gives it.
fn tables_of(
    command: &str,
    source: &str,
    given: Option<&str>,
    path: Option<&Path>,
) -> Result<Files, ExitCode> {
    let mut root: Option<Result<PathBuf, String>> = None;
    let files = data::files(source, |table| {
        match root.get_or_insert_with(|| repository_root_of(given, path)) {
            Ok(root) => read_cited(root, table),
            Err(message) => Found::Missing(message.clone()),
        }
    });
    if let Some(Err(message)) = root {
        eprintln!("horsegirl {command}: {message}");
        return Err(ExitCode::from(2));
    }
    Ok(files)
}

/// The root that verify reads cited paths from, as a canonical path, so a
/// path read under it can be compared with it.
fn repository_root(options: &Options) -> Result<PathBuf, String> {
    repository_root_of(options.value("--root"), options.input.path.as_deref())
}

/// [`repository_root`] from `--root`, when given, or from the folder of the
/// file at `path`.
fn repository_root_of(given: Option<&str>, path: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(root) = given {
        let real = std::fs::canonicalize(root)
            .map_err(|error| format!("cannot read --root {root}: {error}"))?;
        if !real.is_dir() {
            return Err(format!(
                "--root {root} is not a folder; give the folder of the repository"
            ));
        }
        return Ok(real);
    }
    let start = match path {
        Some(path) => path
            .parent()
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf),
        None => PathBuf::from("."),
    };
    // `Path::parent` of a bare file name is the empty path.
    let start = if start.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        start
    };
    let start = std::fs::canonicalize(&start)
        .map_err(|error| format!("cannot read {}: {error}", start.display()))?;
    // A worktree has a `.git` file, and a clone has a `.git` folder.
    let found = start.ancestors().find(|dir| dir.join(".git").exists());
    Ok(found.unwrap_or(&start).to_path_buf())
}

/// The most bytes that verify reads from one cited file. A source file is far
/// smaller, and a larger one is likely data that no fact cites by line.
const CITED_LIMIT: u64 = 8 * 1024 * 1024;

/// The file at `path` under `root`. A symbolic link that leads out of the
/// root is outside it, so verify reads nothing there, whether or not its
/// target exists. Only a regular file is read, so a FIFO or a device cannot
/// hold the command.
fn read_cited(root: &Path, path: &str) -> Found {
    let full = root.join(path);
    let real = match full.canonicalize() {
        Ok(real) => real,
        Err(error) => {
            let mut hops = 0;
            return match settle(&full, &mut hops) {
                Some(end) if !end.starts_with(root) => Found::Outside,
                Some(_) => Found::Missing(why(error.kind()).to_owned()),
                None => Found::Missing(why(std::io::ErrorKind::Other).to_owned()),
            };
        }
    };
    if !real.starts_with(root) {
        return Found::Outside;
    }
    // Opening a FIFO waits for a writer, so the type is checked before the
    // open. It is checked again on the open file, which is what is read.
    match std::fs::metadata(&real) {
        Ok(meta) if !meta.is_file() => return not_a_file(),
        Ok(_) => {}
        Err(error) => return Found::Missing(why(error.kind()).to_owned()),
    }
    let file = match std::fs::File::open(&real) {
        Ok(file) => file,
        Err(error) => return Found::Missing(why(error.kind()).to_owned()),
    };
    match file.metadata() {
        Ok(meta) if !meta.is_file() => return not_a_file(),
        Ok(meta) if meta.len() > CITED_LIMIT => return too_large(),
        Ok(_) => {}
        Err(error) => return Found::Missing(why(error.kind()).to_owned()),
    }
    let mut bytes = Vec::new();
    match file.take(CITED_LIMIT + 1).read_to_end(&mut bytes) {
        // The file can grow between the two looks.
        Ok(_) if bytes.len() as u64 > CITED_LIMIT => too_large(),
        Ok(_) => Found::Text(String::from_utf8_lossy(&bytes).into_owned()),
        Err(error) => Found::Missing(why(error.kind()).to_owned()),
    }
}

fn not_a_file() -> Found {
    Found::Missing("it is not a file".to_owned())
}

fn too_large() -> Found {
    Found::Missing("it is larger than 8 MiB, the most that horsegirl reads".to_owned())
}

/// The reason for an error, in the same words on every machine. The text of
/// an operating system error differs between systems.
fn why(kind: std::io::ErrorKind) -> &'static str {
    match kind {
        std::io::ErrorKind::NotFound => "no file is there",
        std::io::ErrorKind::PermissionDenied => "permission is denied",
        _ => "the file cannot be read",
    }
}

/// The most symbolic links that `settle` follows, as Linux allows.
const HOPS: usize = 40;

/// Where `path` leads, with every symbolic link on the way followed, even a
/// link whose target is gone. Each part is read against the real folder
/// before it, so a `..` in a link target leaves the folder where the link
/// leads, as the disk reads it. The parts after the first missing one are
/// taken as written. `None` when the links go round more than [`HOPS`] times.
fn settle(path: &Path, hops: &mut usize) -> Option<PathBuf> {
    let mut at = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                at.pop();
            }
            std::path::Component::Normal(name) => {
                let next = at.join(name);
                match std::fs::read_link(&next) {
                    Ok(target) => {
                        *hops += 1;
                        if *hops > HOPS {
                            return None;
                        }
                        // An absolute target replaces `at` in the join.
                        at = settle(&at.join(target), hops)?;
                    }
                    Err(_) => at = next,
                }
            }
            root => at.push(root),
        }
    }
    Some(at)
}

fn fix(options: &Options) -> ExitCode {
    let input = &options.input;
    let files = match tables("fix", options) {
        Ok(files) => files,
        Err(code) => return code,
    };
    let fixed = fix_all_with(&input.source, &files);
    if let Some(path) = &input.path {
        if fixed.text != input.source
            && let Err(error) = std::fs::write(path, &fixed.text)
        {
            eprintln!("horsegirl fix: cannot write {}: {error}", input.label);
            return ExitCode::from(2);
        }
    } else {
        print!("{}", fixed.text);
    }
    let left = Input {
        path: None,
        label: input.label.clone(),
        source: fixed.text,
    };
    let diagnostics = data::check(&left.source, &files);
    eprint!("{}", report(&left, &diagnostics, options.json));
    if !options.json {
        let noun = if fixed.applied == 1 { "fix" } else { "fixes" };
        let separator = if diagnostics.is_empty() { "" } else { "\n" };
        eprintln!(
            "{separator}{}: {} safe {noun} applied; left: {}",
            left.label,
            fixed.applied,
            summary(&diagnostics)
        );
    }
    exit(&diagnostics)
}

fn fmt(options: &Options) -> ExitCode {
    let input = &options.input;
    let label = &input.label;
    let text = match format::format(&input.source) {
        Ok(text) => text,
        Err(errors) => {
            eprint!("{}", report(input, &errors, false));
            return ExitCode::FAILURE;
        }
    };
    // The formatter returns such a file as it is. Without this report, --check
    // would pass a file that is in no canonical form.
    if let Some(name) = format::unquotable_name(&input.source) {
        eprintln!(
            "horsegirl fmt: {label} has no canonical form: the name `{name}` needs quotes, and quotes cannot hold a `\"`. Rename it without the `\"`."
        );
        return ExitCode::FAILURE;
    }
    if options.write {
        // The path exists: run() refuses --write without a file.
        if let Some(path) = &input.path
            && text != input.source
            && let Err(error) = std::fs::write(path, &text)
        {
            eprintln!("horsegirl fmt: cannot write {label}: {error}");
            return ExitCode::from(2);
        }
    } else if !options.check {
        print!("{text}");
    } else if text != input.source {
        eprintln!("horsegirl fmt: {label} would change");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// `add FILE FACT`: the one command with two arguments, so it reads its own
/// command line.
fn add_command(args: &[String]) -> ExitCode {
    let usage_error = |message: &str| {
        eprintln!("horsegirl add: {message}\n\n{ADD_USAGE}");
        ExitCode::from(2)
    };
    let [file, fact] = args else {
        if matches!(args.first().map(String::as_str), Some("--help" | "-h")) {
            println!("{ADD_USAGE}");
            return ExitCode::SUCCESS;
        }
        return usage_error("give a file and a fact");
    };
    if file.starts_with('-') || fact.is_empty() {
        return usage_error("give a file and a fact");
    }
    let source = match std::fs::read_to_string(file) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("horsegirl add: cannot read {file}: {error}");
            return ExitCode::from(2);
        }
    };
    let files = match tables_of("add", &source, None, Some(Path::new(file))) {
        Ok(files) => files,
        Err(code) => return code,
    };
    let added = match add_with(&source, fact, &files) {
        Ok(added) => added,
        Err(refusal) => {
            let input = Input {
                path: None,
                label: file.clone(),
                source: refusal.source,
            };
            eprint!("{}", report(&input, &refusal.diagnostics, false));
            let separator = if refusal.diagnostics.is_empty() {
                ""
            } else {
                "\n"
            };
            eprintln!("{separator}horsegirl add: {file}: {}", refusal.message);
            return ExitCode::FAILURE;
        }
    };
    if added.text != source
        && let Err(error) = std::fs::write(file, &added.text)
    {
        eprintln!("horsegirl add: cannot write {file}: {error}");
        return ExitCode::from(2);
    }
    for (line, text) in &added.added {
        println!("{file}:{line}: added {text}");
    }
    for (text, line) in &added.present {
        match line {
            Some(line) => println!("{file}:{line}: already there: {text}"),
            None => println!("{file}: already there: {text}"),
        }
    }
    ExitCode::SUCCESS
}

/// The most bytes that a seed is read from. A picture is far smaller.
const SEED_LIMIT: u64 = CITED_LIMIT;

/// Where the pictures of one command find the places of the earlier ones.
struct Seeds {
    /// The path and the text of the picture that `--seed` names.
    given: Option<(PathBuf, String)>,
    /// The output of `draw`: each picture reads the file that it replaces.
    out: Option<Output>,
    /// Why a seed, or a part of one, is not used.
    notes: Vec<Diagnostic>,
    /// The last seed that is read. A file with many `show` lines of one lens
    /// asks for one seed many times. Only one is kept, because a file can ask
    /// for many, and each can be as large as the picture.
    last: Option<(Asked, Option<NamedSeed>)>,
}

/// The picture file of a seed, the lens and the count of things.
type Asked = (PathBuf, &'static str, usize);

impl Seeds {
    /// The seeds that `--seed` names, or none. A file that cannot be read
    /// exits 2.
    fn given(command: &str, options: &Options) -> Result<Seeds, ExitCode> {
        let mut seeds = Seeds {
            given: None,
            out: None,
            notes: Vec::new(),
            last: None,
        };
        if let Some(path) = options.value("--seed") {
            let path = PathBuf::from(path);
            match read_picture(&path) {
                Ok(text) => seeds.given = Some((path, text)),
                Err(why) => {
                    eprintln!(
                        "horsegirl {command}: cannot read --seed {}: {why}",
                        path.display()
                    );
                    return Err(ExitCode::from(2));
                }
            }
        }
        Ok(seeds)
    }

    /// The seed of the picture that `wanted` asks about.
    fn read(&mut self, wanted: &Wanted) -> Option<NamedSeed> {
        if !wanted.takes_seed {
            // Only a seed that someone named: the file that `draw` replaces
            // has no places for such a lens.
            if let Some((path, _)) = &self.given {
                let path = path.display();
                let lens = wanted.lens;
                self.note(format!(
                    "{path}: `show {lens}` has no places, so this seed does not change its picture."
                ));
            }
            return None;
        }
        let path = match (&self.given, &self.out) {
            (Some((path, _)), _) => path.clone(),
            (None, Some(out)) => out.picture(wanted.label, wanted.alone)?,
            (None, None) => return None,
        };
        let asked = (path, wanted.lens, wanted.things);
        if let Some((last, seed)) = &self.last
            && *last == asked
        {
            return seed.clone();
        }
        let path = &asked.0;
        let (seed, note) = match &self.given {
            Some((_, text)) => NamedSeed::read(text, wanted.lens, SeedUnit::Px, wanted.things),
            // A picture that is not there yet is not a fault.
            None if std::fs::symlink_metadata(path).is_err() => return None,
            None => match read_picture(path) {
                Ok(text) => NamedSeed::read(&text, wanted.lens, SeedUnit::Px, wanted.things),
                Err(why) => (None, Some(why)),
            },
        };
        if let Some(why) = note {
            let without = if seed.is_some() {
                "the rest of its places are kept"
            } else {
                "the picture is laid out with no earlier places"
            };
            self.note(format!("{}: {why}, so {without}.", path.display()));
        }
        self.last = Some((asked, seed.clone()));
        seed
    }

    /// Adds one note. A file with many `show` lines reads one seed many times,
    /// and says each thing once.
    fn note(&mut self, message: String) {
        if self.notes.iter().all(|note| note.message != message) {
            self.notes.push(Diagnostic {
                code: "N0900",
                span: 0..0,
                message,
                fix: None,
            });
        }
    }
}

/// The text of the picture at `path`, or why it cannot be read.
fn read_picture(path: &Path) -> Result<String, String> {
    let fail = |error: std::io::Error| why(error.kind()).to_owned();
    // Opening a FIFO waits for a writer, so the type is checked first.
    let meta = std::fs::metadata(path).map_err(fail)?;
    if !meta.is_file() {
        return Err("it is not a file".to_owned());
    }
    if meta.len() > SEED_LIMIT {
        return Err("it is larger than 8 MiB".to_owned());
    }
    std::fs::read_to_string(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::InvalidData {
            "it is not UTF-8 text".to_owned()
        } else {
            fail(error)
        }
    })
}

/// Where `draw` writes: one file, or a directory with a file for each `show`
/// line.
struct Output {
    /// `-o`, or `None` to write beside the input.
    given: Option<PathBuf>,
    /// The input file, or `None` for standard input.
    input: Option<PathBuf>,
    title: String,
    extension: &'static str,
}

impl Output {
    /// The output of `draw`, or `None` when it prints the pictures.
    fn of(options: &Options, title: &str, extension: &'static str) -> Option<Output> {
        let given = match (options.value("-o"), &options.input.path) {
            (Some("-"), _) | (None, None) => return None,
            (out, _) => out.map(PathBuf::from),
        };
        Some(Output {
            given,
            input: options.input.path.clone(),
            title: title.to_owned(),
            extension,
        })
    }

    /// The directory of several pictures.
    fn directory(&self) -> PathBuf {
        match &self.given {
            Some(out) => out.clone(),
            None => self
                .input
                .as_ref()
                .and_then(|path| path.parent())
                .map_or_default(Path::to_path_buf),
        }
    }

    /// The file of the picture with `label`, where `alone` says that it is the
    /// one picture.
    fn picture(&self, label: &str, alone: bool) -> Option<PathBuf> {
        if !alone {
            let name = format!("{}-{label}.{}", self.title, self.extension);
            return Some(self.directory().join(name));
        }
        match &self.given {
            Some(out) => Some(out.clone()),
            None => Some(self.input.as_ref()?.with_extension(self.extension)),
        }
    }
}

/// The pictures of the input of `command`, with its file stem as their
/// title, or the exit code when the file has an error. Each diagnostic goes
/// to standard error.
fn drawn(
    command: &str,
    options: &Options,
    mut seeds: Seeds,
) -> Result<(String, Vec<Picture>), ExitCode> {
    let input = &options.input;
    let theme = match options
        .value("--theme")
        .map_or_else(|| Ok(Theme::plain()), load_theme)
    {
        Ok(theme) => theme,
        Err(message) => {
            eprintln!("horsegirl {command}: {message}");
            return Err(ExitCode::from(2));
        }
    };
    let files = tables(command, options)?;
    let title = checked(command, options, &files)?;
    let drawn = pictures_seeded(&input.source, &title, &theme, &files, |wanted: &Wanted| {
        seeds.read(wanted)
    });
    match drawn {
        Ok(pictures) => {
            eprint!("{}", report(input, &seeds.notes, options.json));
            Ok((title, pictures))
        }
        Err(diagnostic) => {
            eprint!("{}", report(input, &[diagnostic], options.json));
            Err(ExitCode::FAILURE)
        }
    }
}

/// The file stem of the input of `command`, once `check` finds no error in
/// it, or the exit code when it finds one. Each diagnostic goes to standard
/// error.
fn checked(command: &str, options: &Options, files: &Files) -> Result<String, ExitCode> {
    let input = &options.input;
    let diagnostics = data::check(&input.source, files);
    let report = if command == "diff" { report_in } else { report };
    eprint!("{}", report(input, &diagnostics, options.json));
    let count = errors(&diagnostics);
    // With --json the error stream holds JSON lines and nothing else.
    if count > 0 && options.json {
        return Err(ExitCode::FAILURE);
    }
    if count > 0 {
        let s = if count == 1 { "" } else { "s" };
        eprintln!(
            "\nhorsegirl {command}: {} has {count} error{s}, so no picture was drawn. Fix each error above and {command} again.",
            input.label
        );
        return Err(ExitCode::FAILURE);
    }
    Ok(stem(input))
}

/// The title of the pictures of `input`.
fn stem(input: &Input) -> String {
    input.path.as_deref().and_then(Path::file_stem).map_or_else(
        || "diagram".to_owned(),
        |stem| stem.to_string_lossy().into_owned(),
    )
}

/// The Mermaid blocks of the input, labelled as pictures are, with the
/// warnings of what they leave out on standard error.
fn mermaid_blocks(options: &Options) -> Result<(String, Vec<(String, String)>), ExitCode> {
    let input = &options.input;
    let title = checked("draw", options, &tables("draw", options)?)?;
    match mermaid::blocks(&input.source) {
        Ok(written) => {
            eprint!("{}", report(input, &written.diagnostics, options.json));
            if !options.json && !written.diagnostics.is_empty() {
                eprintln!();
            }
            let blocks = written.blocks.into_iter();
            Ok((
                title,
                blocks.map(|block| (block.label, block.text)).collect(),
            ))
        }
        Err(diagnostic) => {
            eprint!("{}", report(input, &[diagnostic], options.json));
            Err(ExitCode::FAILURE)
        }
    }
}

/// The text pictures of the input, labelled as pictures are.
fn text_pictures(options: &Options) -> Result<(String, Vec<(String, String)>), ExitCode> {
    let input = &options.input;
    let files = tables("draw", options)?;
    let title = checked("draw", options, &files)?;
    let charset = match options.value("--chars") {
        Some("boxes") => Charset::Boxes,
        _ => Charset::Ascii,
    };
    let width = options
        .value("--width")
        .and_then(|n| n.parse().ok())
        .unwrap_or(terminal::WIDTH);
    match texts_with(&input.source, terminal::Options { charset, width }, &files) {
        Ok(texts) => Ok((title, texts)),
        Err(diagnostic) => {
            eprint!("{}", report(input, &[diagnostic], options.json));
            Err(ExitCode::FAILURE)
        }
    }
}

fn describe(options: &Options) -> ExitCode {
    let seeds = match Seeds::given("describe", options) {
        Ok(seeds) => seeds,
        Err(code) => return code,
    };
    let pictures = match drawn("describe", options, seeds) {
        Ok((_, pictures)) => pictures,
        Err(code) => return code,
    };
    print_read_backs(&pictures, options.json);
    ExitCode::SUCCESS
}

fn print_read_backs(pictures: &[Picture], json: bool) {
    let several = pictures.len() > 1;
    for (index, picture) in pictures.iter().enumerate() {
        let read = describe::describe(&picture.scene);
        if json {
            // The label leads the object, so a reader with several pictures
            // knows which one each line is.
            let fields = read.to_json();
            let label = format!("{{\"picture\":\"{}\",", picture.label);
            println!("{label}{}", &fields[1..]);
            continue;
        }
        if several {
            let gap = if index == 0 { "" } else { "\n" };
            println!("{gap}{}:", picture.label);
        }
        println!("{}", read.text());
    }
}

/// The options of `diff` that take a value.
const DIFF_VALUES: [&str; 4] = ["-o", "--theme", "--root", "--seed"];

/// `diff BEFORE AFTER`: `run` reads one file, so BEFORE is taken from the
/// arguments first.
fn diff_command(mut args: Vec<String>) -> ExitCode {
    let bad = |message: &str| {
        eprintln!("horsegirl diff: {message}\n\n{DIFF_USAGE}");
        ExitCode::from(2)
    };
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("{DIFF_USAGE}");
        return ExitCode::SUCCESS;
    }
    let given = args.len();
    args.retain(|arg| arg != "--read-back");
    let read_back = args.len() < given;
    let files: Vec<usize> = (0..args.len())
        .filter(|&at| args[at] == "-" || !args[at].starts_with('-'))
        .filter(|&at| at == 0 || !DIFF_VALUES.contains(&args[at - 1].as_str()))
        .collect();
    let [first, second] = files[..] else {
        return bad("give two files, BEFORE and AFTER");
    };
    if args[first] == "-" && args[second] == "-" {
        return bad("only one of the two files can be standard input");
    }
    let name = args.remove(first);
    // `run` reads the options first, so a mistake in them is named before a
    // file that cannot be read.
    run("diff", DIFF_USAGE, &DIFF_VALUES, args, |after| {
        let (label, path, read) = if name == "-" {
            let mut text = String::new();
            let read = std::io::stdin().read_to_string(&mut text).map(|_| text);
            ("<stdin>".to_owned(), None, read)
        } else {
            let path = PathBuf::from(&name);
            let read = std::fs::read_to_string(&path);
            (name, Some(path), read)
        };
        match read {
            Ok(source) => {
                let before = Input {
                    path,
                    label,
                    source,
                };
                diff_files(before, &after, read_back)
            }
            Err(error) => {
                eprintln!("horsegirl diff: cannot read {label}: {error}");
                ExitCode::from(2)
            }
        }
    })
}

fn diff_files(before: Input, options: &Options, read_back: bool) -> ExitCode {
    let after = &options.input;
    let theme = match options
        .value("--theme")
        .map_or_else(|| Ok(Theme::plain()), load_theme)
    {
        Ok(theme) => theme,
        Err(message) => {
            eprintln!("horsegirl diff: {message}");
            return ExitCode::from(2);
        }
    };
    let root = options
        .value("--root")
        .map(|root| ("--root", root.to_owned()));
    let before = Options {
        json: options.json,
        check: false,
        write: false,
        values: root.into_iter().collect(),
        input: before,
    };
    let ready = |options: &Options| -> Result<(String, Files), ExitCode> {
        let files = tables("diff", options)?;
        Ok((checked("diff", options, &files)?, files))
    };
    // Both, so that one run names the errors of both files.
    let ((_, was), (title, now)) = match (ready(&before), ready(options)) {
        (Ok(was), Ok(now)) => (was, now),
        (Err(code), _) | (_, Err(code)) => return code,
    };
    let was = Version {
        source: &before.input.source,
        files: &was,
    };
    let now = Version {
        source: &after.source,
        files: &now,
    };
    let mut seeds = match Seeds::given("diff", options) {
        Ok(seeds) => seeds,
        Err(code) => return code,
    };
    let pictures = match diffs_seeded(was, now, &title, &theme, |wanted: &Wanted| {
        seeds.read(wanted)
    }) {
        Ok(pictures) => pictures,
        Err(diagnostic) => {
            eprint!("{}", report_in(after, &[diagnostic], options.json));
            return ExitCode::FAILURE;
        }
    };
    // A note names the file that the seed applies to.
    eprint!("{}", report_in(&before.input, &seeds.notes, options.json));
    if read_back {
        print_read_backs(&pictures, options.json);
        return ExitCode::SUCCESS;
    }
    let out = options.value("-o").filter(|out| *out != "-");
    if let ([picture], None) = (pictures.as_slice(), out) {
        print!("{}", picture.svg);
        return ExitCode::SUCCESS;
    }
    let Some(out) = out.map(PathBuf::from) else {
        eprintln!(
            "horsegirl diff: {} has {} `show` lines, so it has as many pictures and standard output cannot hold them. Name a directory with -o.",
            after.label,
            pictures.len()
        );
        return ExitCode::from(2);
    };
    let inputs = [&before.input, after];
    if let [picture] = pictures.as_slice() {
        return write_picture("diff", &inputs, &out, &picture.svg, options.json);
    }
    if let Err(error) = std::fs::create_dir_all(&out) {
        eprintln!("horsegirl diff: cannot make {}: {error}", out.display());
        return ExitCode::from(2);
    }
    for picture in &pictures {
        let out = out.join(format!("{title}-{}.svg", picture.label));
        let code = write_picture("diff", &inputs, &out, &picture.svg, options.json);
        if code != ExitCode::SUCCESS {
            return code;
        }
    }
    ExitCode::SUCCESS
}

/// `query QUESTION [FILE]`: the question comes first, and is read before the
/// file, so a mistake in it is named first.
fn query_command(mut args: Vec<String>) -> ExitCode {
    let question = match args.first().map(String::as_str) {
        Some("--help" | "-h") => {
            println!("{QUERY_USAGE}");
            return ExitCode::SUCCESS;
        }
        Some(_) => args.remove(0),
        None => {
            eprintln!("horsegirl query: give a question\n\n{QUERY_USAGE}");
            return ExitCode::from(2);
        }
    };
    let question = match query::parse(&question) {
        Ok(question) => question,
        Err(message) => {
            eprintln!("horsegirl query: {message}");
            return ExitCode::from(2);
        }
    };
    run("query", QUERY_USAGE, &["--root"], args, |options| {
        let input = &options.input;
        let files = match tables("query", &options) {
            Ok(files) => files,
            Err(code) => return code,
        };
        let diagnostics = data::check(&input.source, &files);
        eprint!("{}", report(input, &diagnostics, false));
        let count = errors(&diagnostics);
        if count > 0 {
            let s = if count == 1 { "" } else { "s" };
            eprintln!(
                "\nhorsegirl query: {} has {count} error{s}, so it gives no answer. Fix each error above and query again.",
                input.label
            );
            return ExitCode::FAILURE;
        }
        // The owners of a story can come from a table.
        let mut model = lower(&parse(&input.source).tree);
        // The check above reported the diagnostics of the tables.
        let _ = data::join(&mut model, &files);
        model.inherit_owners();
        match query::answer(&model, &question) {
            Ok(answer) => {
                println!("{answer}");
                ExitCode::SUCCESS
            }
            Err(message) => {
                eprintln!("horsegirl query: {message}");
                ExitCode::from(2)
            }
        }
    })
}

fn suggest(options: &Options) -> ExitCode {
    let mut model = model::lower(&syntax::parse(&options.input.source).tree);
    model.inherit_owners();
    for suggestion in lenses::suggest(&model) {
        if options.json {
            println!("{}", suggestion.to_json());
        } else {
            println!("{}", suggestion.text());
        }
    }
    ExitCode::SUCCESS
}

/// Whether the input is Mermaid: by `--from mermaid`, or by the
/// extension `.mmd`. The text alone decides nothing, so a horsegirl file is
/// never read as Mermaid.
fn is_mermaid(options: &Options) -> bool {
    options.value("--from").is_some()
        || options
            .input
            .path
            .as_deref()
            .and_then(Path::extension)
            .is_some_and(|ext| ext == "mmd")
}

/// The Mermaid input of `command` in horsegirl. The warnings go to standard
/// error with the lines of the Mermaid file.
fn converted(command: &str, options: &Options) -> Result<String, ExitCode> {
    let input = &options.input;
    // An untitled sequence diagram names its story after the file.
    let name = input
        .path
        .as_deref()
        .and_then(Path::file_stem)
        .map_or("Sequence".into(), |stem| stem.to_string_lossy());
    match mermaid::convert(&input.source, &name) {
        Ok(converted) => {
            eprint!("{}", report(input, &converted.diagnostics, options.json));
            if !options.json && !converted.diagnostics.is_empty() {
                eprintln!();
            }
            Ok(converted.text)
        }
        Err(diagnostic) => {
            eprint!("{}", report(input, &[diagnostic], options.json));
            if !options.json {
                eprintln!(
                    "\nhorsegirl {command}: {} is no Mermaid flowchart or sequence diagram, so nothing was written.",
                    input.label
                );
            }
            Err(ExitCode::FAILURE)
        }
    }
}

fn convert(options: &Options) -> ExitCode {
    let input = &options.input;
    if !is_mermaid(options) {
        eprintln!(
            "horsegirl convert: convert reads Mermaid, and {} does not end in .mmd. Name a .mmd file, or pass --from mermaid.\n\n{CONVERT_USAGE}",
            input.label
        );
        return ExitCode::from(2);
    }
    let text = match converted("convert", options) {
        Ok(text) => text,
        Err(code) => return code,
    };
    match options.value("-o") {
        None | Some("-") => print!("{text}"),
        Some(out) => {
            if is_input(input, Path::new(out)) {
                eprintln!(
                    "horsegirl convert: the result would overwrite {}; name another path with -o",
                    input.label
                );
                return ExitCode::from(2);
            }
            if let Err(error) = std::fs::write(out, &text) {
                eprintln!("horsegirl convert: cannot write {out}: {error}");
                return ExitCode::from(2);
            }
        }
    }
    ExitCode::SUCCESS
}

fn draw(mut options: Options) -> ExitCode {
    if is_mermaid(&options) {
        let source = match converted("draw", &options) {
            Ok(text) => text,
            Err(code) => return code,
        };
        // The diagnostics of check name lines of the converted text, so they
        // name that text, not the Mermaid file.
        options.input.label = format!("{} (converted)", options.input.label);
        options.input.source = source;
    }
    let options = &options;
    let input = &options.input;
    let to = options.value("--to").unwrap_or("svg");
    let drawn = if to == "mermaid" {
        mermaid_blocks(options)
    } else if to == "text" {
        text_pictures(options)
    } else {
        Seeds::given("draw", options).and_then(|mut seeds| {
            if options.value("--fresh").is_none() {
                seeds.out = Output::of(options, &stem(input), "svg");
            }
            let (title, pictures) = drawn("draw", options, seeds)?;
            let pictures = pictures.into_iter();
            Ok((title, pictures.map(|p| (p.label, p.svg)).collect()))
        })
    };
    let (title, pictures) = match drawn {
        Ok(drawn) => drawn,
        Err(code) => return code,
    };
    let extension = match to {
        "mermaid" => "mmd",
        "text" => "txt",
        _ => "svg",
    };
    let out = Output::of(options, &title, extension);
    if let [(label, picture)] = pictures.as_slice() {
        let Some(out) = out.and_then(|out| out.picture(label, true)) else {
            print!("{picture}");
            return ExitCode::SUCCESS;
        };
        return write_picture("draw", &[input], &out, picture, options.json);
    }
    // Several `show` lines: -o names a directory, and each file in it is named
    // after the file and the lens.
    let Some(out) = out else {
        eprintln!(
            "horsegirl draw: {} has {} `show` lines, so it has {} pictures and standard output cannot hold them. Name a directory with -o.",
            input.label,
            pictures.len(),
            pictures.len()
        );
        return ExitCode::from(2);
    };
    let directory = out.directory();
    if !directory.as_os_str().is_empty()
        && let Err(error) = std::fs::create_dir_all(&directory)
    {
        eprintln!(
            "horsegirl draw: cannot make {}: {error}",
            directory.display()
        );
        return ExitCode::from(2);
    }
    for (label, picture) in &pictures {
        let Some(out) = out.picture(label, false) else {
            continue;
        };
        let code = write_picture("draw", &[input], &out, picture, options.json);
        if code != ExitCode::SUCCESS {
            return code;
        }
    }
    ExitCode::SUCCESS
}

/// Whether `out` is the input file.
fn is_input(input: &Input, out: &Path) -> bool {
    input
        .path
        .as_deref()
        .is_some_and(|path| names_one_file(path, out))
}

/// Whether two paths name one file. Two paths such as `in.mmd` and
/// `./in.mmd` do, so the test compares the files when both exist.
fn names_one_file(path: &Path, out: &Path) -> bool {
    if same_file(path, out) {
        return true;
    }
    match (std::fs::canonicalize(path), std::fs::canonicalize(out)) {
        (Ok(path), Ok(out)) => path == out,
        _ => path == out,
    }
}

/// Whether two paths name one file by device and inode. A hard link has a
/// different canonical path from its target, so only this test finds it.
#[cfg(unix)]
fn same_file(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (std::fs::metadata(a), std::fs::metadata(b)) {
        (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
        _ => false,
    }
}

/// Other platforms keep the path test alone; a hard link is not found.
#[cfg(not(unix))]
fn same_file(_: &Path, _: &Path) -> bool {
    false
}

/// Writes one picture to `out`, and says so unless `--json` holds the stream.
fn write_picture(
    command: &str,
    inputs: &[&Input],
    out: &Path,
    picture: &str,
    json: bool,
) -> ExitCode {
    if let Some(input) = inputs.iter().find(|input| is_input(input, out)) {
        eprintln!(
            "horsegirl {command}: the picture would overwrite {}; name another path with -o",
            input.label
        );
        return ExitCode::from(2);
    }
    if let Err(error) = std::fs::write(out, picture) {
        eprintln!(
            "horsegirl {command}: cannot write {}: {error}",
            out.display()
        );
        return ExitCode::from(2);
    }
    if !json {
        eprintln!("horsegirl {command}: wrote {}", out.display());
    }
    ExitCode::SUCCESS
}

/// The theme that `name` names: a theme that ships, or a theme file.
fn load_theme(name: &str) -> Result<Theme, String> {
    if let Some(theme) = Theme::named(name) {
        return Ok(theme);
    }
    let names = theme::NAMES.join(", ");
    let text = std::fs::read_to_string(name).map_err(|error| {
        format!("`{name}` is not a theme and cannot be read as a theme file ({error}). The themes are: {names}.")
    })?;
    theme_file(&text).map_err(|message| format!("{name} is not a theme file: {message}"))
}

/// The theme that a theme file states. It starts from plain.
fn theme_file(text: &str) -> Result<Theme, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|error| format!("{error}. Write one JSON object."))?;
    let Some(object) = value.as_object() else {
        return Err(
            "write one JSON object, such as {\"ink\": [\"#1F2328\", \"#E6E8EB\"]}.".to_owned(),
        );
    };
    let mut theme = Theme::plain();
    for (key, value) in object {
        if key == "font" {
            let Some(font) = value.as_str() else {
                return Err("`font` must be a string, such as \"Georgia, serif\".".to_owned());
            };
            theme.set_font(font)?;
            continue;
        }
        let pair = value.as_array().map(|pair| {
            pair.iter()
                .map(serde_json::Value::as_str)
                .collect::<Vec<_>>()
        });
        let Some([Some(light), Some(dark)]) = pair.as_deref() else {
            return Err(format!(
                "`{key}` must be two colours, light then dark, such as [\"#1F2328\", \"#E6E8EB\"]."
            ));
        };
        theme.set(key, light, dark)?;
    }
    Ok(theme)
}

#[derive(serde::Deserialize)]
struct CargoMetadata {
    workspace_root: PathBuf,
    packages: Vec<CargoPackage>,
    #[serde(default)]
    workspace_members: Vec<String>,
}

#[derive(serde::Deserialize)]
struct CargoPackage {
    id: String,
    name: String,
    manifest_path: String,
    dependencies: Vec<CargoDependency>,
}

#[derive(serde::Deserialize)]
struct CargoDependency {
    name: String,
    rename: Option<String>,
    kind: Option<String>,
    path: Option<String>,
}

fn import_command(args: &[String]) -> ExitCode {
    let usage_error = |message: &str| {
        eprintln!("horsegirl import: {message}\n\n{IMPORT_USAGE}");
        ExitCode::from(2)
    };
    let rest = match args {
        [help, ..] if help == "--help" || help == "-h" => {
            println!("{IMPORT_USAGE}");
            return ExitCode::SUCCESS;
        }
        [sub, rest @ ..] if sub == "cargo" => rest,
        [] => return usage_error("name a subcommand: cargo"),
        [other, ..] => {
            return usage_error(&format!(
                "unknown subcommand `{other}`; the one subcommand is cargo"
            ));
        }
    };
    import_cargo(rest)
}

struct ImportCargoOptions<'a> {
    root: Option<&'a str>,
    into: Option<PathBuf>,
    check: bool,
    manifest: &'a str,
}

fn parse_import_cargo_args(args: &[String]) -> Result<ImportCargoOptions<'_>, ExitCode> {
    let usage_error = |message: &str| {
        eprintln!("horsegirl import cargo: {message}\n\n{IMPORT_USAGE}");
        Err(ExitCode::from(2))
    };
    let mut root: Option<&str> = None;
    let mut into: Option<PathBuf> = None;
    let mut check = false;
    let mut manifest: Option<&str> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{IMPORT_USAGE}");
                return Err(ExitCode::SUCCESS);
            }
            "--root" => {
                if root.is_some() {
                    return usage_error("`--root` is given twice");
                }
                let Some(value) = iter.next() else {
                    return usage_error("`--root` needs a value");
                };
                root = Some(value.as_str());
            }
            "--into" => {
                if into.is_some() {
                    return usage_error("`--into` is given twice");
                }
                let Some(value) = iter.next() else {
                    return usage_error("`--into` needs a value");
                };
                into = Some(PathBuf::from(value));
            }
            "--check" => check = true,
            option if option.starts_with('-') => {
                return usage_error(&format!("unknown option `{option}`"));
            }
            _ if manifest.is_some() => return usage_error("one manifest at a time"),
            value => manifest = Some(value),
        }
    }
    if check && into.is_none() {
        return usage_error("`--check` needs `--into FILE`");
    }
    Ok(ImportCargoOptions {
        root,
        into,
        check,
        manifest: manifest.unwrap_or("Cargo.toml"),
    })
}

fn import_cargo(args: &[String]) -> ExitCode {
    let options = match parse_import_cargo_args(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    let root = match import_root(options.root, options.into.as_deref()) {
        Ok(root) => root,
        Err(message) => {
            eprintln!("horsegirl import cargo: {message}");
            return ExitCode::from(2);
        }
    };
    let into = options.into.as_deref();
    let workspace = match load_cargo_workspace(&root, options.manifest, into) {
        Ok(workspace) => workspace,
        Err(code) => return code,
    };
    let imported = match import::cargo(&workspace) {
        Ok(imported) => imported,
        Err(errors) => {
            for error in errors {
                eprintln!(
                    "horsegirl import cargo: cannot write the facts: {}",
                    error.message
                );
            }
            return ExitCode::FAILURE;
        }
    };
    for warning in &imported.diagnostics {
        eprintln!("horsegirl import cargo: warning: {warning}");
    }
    let Some(into_path) = options.into else {
        print!("{}", imported.text);
        return ExitCode::SUCCESS;
    };
    write_or_check_import(&into_path, options.check, &imported.text)
}

fn run_cargo_metadata(manifest: &str) -> Result<CargoMetadata, ExitCode> {
    let output = match std::process::Command::new("cargo")
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
            "--manifest-path",
            manifest,
        ])
        .env("RUSTUP_AUTO_INSTALL", "0")
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            eprintln!("horsegirl import cargo: cannot run cargo: {error}");
            return Err(ExitCode::FAILURE);
        }
    };
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        if !stderr.is_empty() {
            eprint!("{stderr}");
        } else if !stdout.is_empty() {
            eprint!("{stdout}");
        }
        eprintln!("horsegirl import cargo: `cargo metadata` failed");
        return Err(ExitCode::FAILURE);
    }
    serde_json::from_slice(&output.stdout).map_err(|error| {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if !stdout.is_empty() {
            eprint!("{stdout}");
        }
        eprintln!("horsegirl import cargo: cannot parse `cargo metadata` JSON: {error}");
        ExitCode::FAILURE
    })
}

fn load_cargo_workspace(
    root: &Path,
    manifest: &str,
    into: Option<&Path>,
) -> Result<Workspace, ExitCode> {
    let real_manifest = match std::fs::canonicalize(manifest) {
        Ok(real) => real,
        Err(error) => {
            eprintln!("horsegirl import cargo: cannot read {manifest}: {error}");
            return Err(ExitCode::FAILURE);
        }
    };
    if !real_manifest.starts_with(root) {
        eprintln!(
            "horsegirl import cargo: `{manifest}` is outside the root `{}`",
            root.display()
        );
        return Err(ExitCode::FAILURE);
    }

    let meta = run_cargo_metadata(manifest)?;
    if let Some(into) = into {
        let workspace_manifest = meta.workspace_root.join("Cargo.toml");
        let members = meta
            .packages
            .iter()
            .map(|pkg| Path::new(&pkg.manifest_path));
        if std::iter::once(workspace_manifest.as_path())
            .chain(members)
            .any(|path| names_one_file(path, into))
        {
            eprintln!(
                "horsegirl import cargo: {} is a manifest of the workspace, and the region would break it; name another file with --into",
                into.display()
            );
            return Err(ExitCode::from(2));
        }
    }

    let member_ids: std::collections::HashSet<&str> =
        meta.workspace_members.iter().map(String::as_str).collect();
    let mut members = Vec::new();
    for pkg in &meta.packages {
        if !member_ids.is_empty() && !member_ids.contains(pkg.id.as_str()) {
            continue;
        }
        let Some(rel) = relative_to_root(root, Path::new(&pkg.manifest_path)) else {
            eprintln!(
                "horsegirl import cargo: warning: skipping member `{}`: manifest `{}` is outside the root",
                pkg.name, pkg.manifest_path
            );
            continue;
        };
        let manifest_text = match read_cited(root, &rel) {
            Found::Text(text) => text,
            Found::Outside => {
                eprintln!(
                    "horsegirl import cargo: warning: skipping member `{}`: manifest `{rel}` is outside the root",
                    pkg.name
                );
                continue;
            }
            Found::Missing(why) => {
                eprintln!(
                    "horsegirl import cargo: warning: skipping member `{}`: cannot read `{rel}`: {why}",
                    pkg.name
                );
                continue;
            }
        };
        let dependencies = pkg
            .dependencies
            .iter()
            .filter_map(|dep| {
                let kind = match dep.kind.as_deref() {
                    None => DependencyKind::Normal,
                    Some("dev") => DependencyKind::Dev,
                    Some("build") => DependencyKind::Build,
                    Some(_) => return None,
                };
                Some(Dependency {
                    name: dep.name.clone(),
                    rename: dep.rename.clone(),
                    kind,
                    has_path: dep.path.is_some(),
                })
            })
            .collect();
        members.push(Member {
            name: pkg.name.clone(),
            manifest_path: rel,
            manifest: manifest_text,
            dependencies,
        });
    }
    Ok(Workspace { members })
}

fn write_or_check_import(into_path: &Path, check: bool, region: &str) -> ExitCode {
    if check {
        let existing = match std::fs::read_to_string(into_path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!(
                    "horsegirl import cargo: cannot read {}: {error}",
                    into_path.display()
                );
                return ExitCode::FAILURE;
            }
        };
        let expected = match splice_region(&existing, "cargo", region) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("horsegirl import cargo: {}: {error}", into_path.display());
                return ExitCode::FAILURE;
            }
        };
        if let Some((line, actual, want)) = first_diff_line(&existing, &expected) {
            // A text holds its line end only when nothing else differs.
            let line_ends = actual.zip(want).filter(|(_, want)| want.ends_with('\n'));
            eprintln!(
                "horsegirl import cargo: {} differs at line {line}",
                into_path.display()
            );
            if let Some((actual, want)) = line_ends {
                eprintln!(
                    "  only the line end differs: the file has {}, the import writes {}",
                    line_end(actual),
                    line_end(want)
                );
                return ExitCode::FAILURE;
            }
            if let Some(actual) = actual {
                eprintln!("  file:   {actual}");
            }
            if let Some(want) = want {
                eprintln!("  import: {want}");
            }
            return ExitCode::FAILURE;
        }
        return ExitCode::SUCCESS;
    }

    let (existing, existed) = match std::fs::read_to_string(into_path) {
        Ok(text) => (text, true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (String::new(), false),
        Err(error) => {
            eprintln!(
                "horsegirl import cargo: cannot read {}: {error}",
                into_path.display()
            );
            return ExitCode::FAILURE;
        }
    };
    let updated = match splice_region(&existing, "cargo", region) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("horsegirl import cargo: {}: {error}", into_path.display());
            return ExitCode::FAILURE;
        }
    };
    if (!existed || updated != existing)
        && let Err(error) = std::fs::write(into_path, &updated)
    {
        eprintln!(
            "horsegirl import cargo: cannot write {}: {error}",
            into_path.display()
        );
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}

/// The line end of `line`, as a message names it.
fn line_end(line: &str) -> &'static str {
    if line.ends_with("\r\n") {
        "\\r\\n"
    } else if line.ends_with('\n') {
        "\\n"
    } else {
        "no line end"
    }
}

/// The root that `import` uses for citations: `--root DIR`; else the nearest
/// folder above `--into FILE` that holds `.git`; else the nearest such folder
/// above the current folder; else the current folder.
fn import_root(given: Option<&str>, into: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(root) = given {
        return repository_root_of(Some(root), None);
    }
    if let Some(into) = into {
        let start = into
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        if let Some(existing) = start.ancestors().find(|dir| dir.exists())
            && let Ok(real) = std::fs::canonicalize(existing)
            && let Some(git_root) = real.ancestors().find(|dir| dir.join(".git").exists())
        {
            return Ok(git_root.to_path_buf());
        }
    }
    repository_root_of(None, None)
}

/// Returns `path` relative to `root` with `/` separators, keeping the final
/// component unresolved so `read_cited` catches a symbolic link out of `root`.
fn relative_to_root(root: &Path, path: &Path) -> Option<String> {
    if let Ok(rel) = path.strip_prefix(root) {
        return slash_path(rel);
    }
    let file_name = path.file_name()?;
    let parent = path.parent()?.canonicalize().ok()?;
    let rel_parent = parent.strip_prefix(root).ok()?;
    slash_path(&rel_parent.join(file_name))
}

fn slash_path(rel: &Path) -> Option<String> {
    let mut parts = Vec::new();
    for component in rel.components() {
        match component {
            std::path::Component::Normal(part) => parts.push(part.to_str()?),
            std::path::Component::CurDir => {}
            _ => return None,
        }
    }
    Some(parts.join("/"))
}

fn theme_command(args: &[String]) -> ExitCode {
    let usage_error = |message: &str| {
        eprintln!("horsegirl theme: {message}\n\n{THEME_USAGE}");
        ExitCode::from(2)
    };
    let name = match args {
        [help] if help == "--help" || help == "-h" => {
            println!("{THEME_USAGE}");
            return ExitCode::SUCCESS;
        }
        [check, name] if check == "check" => name,
        [check] if check == "check" => return usage_error("`check` needs a THEME"),
        [] => return usage_error("name a subcommand: check"),
        [other, ..] if other != "check" => {
            return usage_error(&format!(
                "unknown subcommand `{other}`; the one subcommand is check"
            ));
        }
        _ => return usage_error("check one theme at a time"),
    };
    let theme = match load_theme(name) {
        Ok(theme) => theme,
        Err(message) => {
            eprintln!("horsegirl theme check: {message}");
            return ExitCode::from(2);
        }
    };
    let checks = theme::check(&theme);
    let failed: Vec<_> = checks.iter().filter(|c| !c.passes()).collect();
    for c in &failed {
        println!("{name}: {} is {}. {}", c.what, c.shown, c.hint);
    }
    let separator = if failed.is_empty() { "" } else { "\n" };
    println!(
        "{separator}{name}: {} measures, {} failed",
        checks.len(),
        failed.len()
    );
    if failed.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::why;
    use std::io::ErrorKind;

    #[test]
    fn an_io_error_reads_the_same_on_every_machine() {
        assert_eq!(why(ErrorKind::NotFound), "no file is there");
        assert_eq!(why(ErrorKind::PermissionDenied), "permission is denied");
        assert_eq!(why(ErrorKind::InvalidData), "the file cannot be read");
        assert_eq!(why(ErrorKind::Other), "the file cannot be read");
    }
}
