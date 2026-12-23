//! `horsegirl mcp`: the commands `spec`, `check`, `fix`, `fmt`, `add`, `draw`,
//! `describe`, `suggest` and `query` as MCP tools over stdio.
//!
//! SPIKE-21 chose the library and the shapes, and `docs/mcp.md` states them. A
//! tool takes the whole text of a file, not a path, so a call has no file
//! system state, and `fmt` and `add` return the new text. A diagnostic is a result, not a failure: `isError` is true
//! only when a tool cannot run.

use std::process::ExitCode;

use horsegirl_core::check::fix_all_with;
use horsegirl_core::data::{self, Files};
use horsegirl_core::diagnostic::{self, LineIndex};
use horsegirl_core::lens::{self, NamedSeed, SeedUnit};
use horsegirl_core::picture::{Picture, Wanted};
use horsegirl_core::suggest::State;
use horsegirl_core::terminal::{self, Charset};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::schemars::{self, JsonSchema, Schema, SchemaGenerator, json_schema};
use rmcp::{ServerHandler, ServiceExt, tool, tool_handler, tool_router, transport::stdio};
use serde::{Deserialize, Serialize};

const MCP_USAGE: &str = "\
Usage: horsegirl mcp [--config]

Serves the tools spec, check, fix, fmt, add, draw, describe, suggest and
query over MCP on standard input and standard output, until the client
closes standard input. An MCP client starts this command; a person does not
run it. docs/mcp.md states the shape of each tool.

  --config  Print the JSON that adds this server to an MCP client.";

pub fn main(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        None => serve(),
        Some("--config") if args.len() == 1 => config(),
        Some("--help" | "-h") => {
            println!("{MCP_USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("horsegirl mcp: unexpected `{other}`\n\n{MCP_USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Prints the `mcpServers` entry that starts this binary. It names the path
/// of the running binary, so the entry works when `horsegirl` is not on the
/// `PATH` of the client.
fn config() -> ExitCode {
    let path = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("horsegirl mcp: cannot find the path of this binary: {error}");
            return ExitCode::from(2);
        }
    };
    let entry = serde_json::json!({
        "mcpServers": {
            "horsegirl": { "command": path.to_string_lossy(), "args": ["mcp"] }
        }
    });
    match serde_json::to_string_pretty(&entry) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("horsegirl mcp: cannot write the configuration: {error}");
            ExitCode::from(2)
        }
    }
}

fn serve() -> ExitCode {
    // One client talks to one process, so one thread serves it.
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("horsegirl mcp: cannot start: {error}");
            return ExitCode::from(2);
        }
    };
    let served = runtime.block_on(async {
        let service = Horsegirl.serve(stdio()).await?;
        service.waiting().await?;
        Ok::<(), Box<dyn std::error::Error>>(())
    });
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("horsegirl mcp: {error}");
            ExitCode::FAILURE
        }
    }
}

// schemars marks an unsigned integer with a `format` such as "uint", which is
// not a JSON Schema format, and a client's validator warns on it. These state
// the range instead.
fn one_based(_: &mut SchemaGenerator) -> Schema {
    json_schema!({ "type": "integer", "minimum": 1 })
}

fn count(_: &mut SchemaGenerator) -> Schema {
    json_schema!({ "type": "integer", "minimum": 0 })
}

// schemars gives an `f64` the format `double`, which JSON Schema does not
// define.
fn amount(_: &mut SchemaGenerator) -> Schema {
    json_schema!({ "type": "number", "minimum": 0 })
}

// schemars writes `"type": ["string", "null"]`. A client that maps a schema
// onto one `type` per value rejects that, so each branch names one type.
fn text_or_null(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "anyOf": [{ "type": "string" }, { "type": "null" }],
        "description": "The picture, or `null` when the file has an error or the other format was asked."
    })
}

fn columns(_: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [{ "type": "integer", "minimum": 1 }, { "type": "null" }] })
}

fn line_or_null(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "anyOf": [{ "type": "integer", "minimum": 1 }, { "type": "null" }],
        "description": "The line, counted from 1, or `null` when no one line states it."
    })
}

fn answer_or_null(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "anyOf": [{ "type": "string" }, { "type": "null" }],
        "description": "The answer, one line for each path or owner, or `null` when the file has an error."
    })
}

fn seed(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "anyOf": [{ "type": "string" }, { "type": "null" }],
        "description": "The text of an SVG picture that a reader saw before. The new picture keeps its places."
    })
}

fn formatted_or_null(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "anyOf": [{ "type": "string" }, { "type": "null" }],
        "description": "The file in its one canonical form, or `null` when it has an error that stops the formatter."
    })
}

// A size is a number with at most two decimals, as `describe --json` writes
// it; schemars gives an `f64` the format "double", which is not a JSON Schema
// format.
fn pixels(_: &mut SchemaGenerator) -> Schema {
    json_schema!({ "type": "number", "minimum": 0 })
}

#[derive(Debug, Deserialize, JsonSchema)]
struct Source {
    /// The whole text of one horsegirl file.
    source: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct DescribeArguments {
    /// The whole text of one horsegirl file.
    source: String,
    /// The text of an SVG picture that a reader saw before. The read-back is
    /// of the picture that keeps its places.
    #[serde(default)]
    #[schemars(schema_with = "seed")]
    seed: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct AddArguments {
    /// The whole text of one horsegirl file.
    source: String,
    /// One or more statements to append, such as `Orders -> Postgres`.
    fact: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct QueryArguments {
    /// The whole text of one horsegirl file.
    source: String,
    /// `paths A to B`, `reaches X`, `from X` or `owners of S`. A name is
    /// written as a file writes it, in double quotes when it holds the word
    /// `to` or a `"`.
    question: String,
}

/// The `structuredContent` of a `fmt` result.
#[derive(Debug, Serialize, JsonSchema)]
struct FmtResult {
    #[schemars(schema_with = "formatted_or_null")]
    source: Option<String>,
    /// Every diagnostic of the file as it was given.
    diagnostics: Vec<Diagnostic>,
    #[schemars(schema_with = "count")]
    errors: usize,
    #[schemars(schema_with = "count")]
    warnings: usize,
    #[schemars(schema_with = "count")]
    notes: usize,
}

/// The `structuredContent` of an `add` result.
#[derive(Debug, Serialize, JsonSchema)]
struct AddResult {
    /// The file with each new line at its end, and every old byte before
    /// them. The file as it was given when `refusal` is not `null`.
    source: String,
    /// Each line that was appended.
    added: Vec<AddedLine>,
    /// Each statement of the fact that the file states already.
    present: Vec<PresentLine>,
    /// Why nothing was added, or `null` when the fact was added.
    refusal: Option<AddRefusal>,
}

#[derive(Debug, Serialize, JsonSchema)]
struct AddedLine {
    /// The number of the line in the new `source`, counted from 1.
    #[schemars(schema_with = "one_based")]
    line: usize,
    text: String,
}

#[derive(Debug, Serialize, JsonSchema)]
struct PresentLine {
    /// Where the file states it.
    #[schemars(schema_with = "line_or_null")]
    line: Option<usize>,
    /// The statement, in canonical form.
    text: String,
}

#[derive(Debug, Serialize, JsonSchema)]
struct AddRefusal {
    /// What went wrong and what to do next.
    message: String,
    /// The errors that caused it, if any.
    diagnostics: Vec<Diagnostic>,
    /// The text that the spans of `diagnostics` point into: the file, the
    /// fact, or the file with the fact appended. Empty when no diagnostic
    /// caused the refusal.
    checked: String,
}

/// The `structuredContent` of a `describe` result.
#[derive(Debug, Serialize, JsonSchema)]
struct DescribeResult {
    /// One read-back for each picture that `draw` draws, in the same order.
    /// Empty when the file has an error.
    pictures: Vec<DescribedPicture>,
    /// Every diagnostic of the file.
    diagnostics: Vec<Diagnostic>,
    #[schemars(schema_with = "count")]
    errors: usize,
    #[schemars(schema_with = "count")]
    warnings: usize,
    #[schemars(schema_with = "count")]
    notes: usize,
}

/// What one picture shows.
#[derive(Debug, Serialize, JsonSchema)]
struct DescribedPicture {
    /// The label of the picture, as `draw` gives it.
    label: String,
    /// The read-back as lines of text, as `horsegirl describe` prints it.
    text: String,
    #[serde(flatten)]
    facts: Description,
}

// Read from the `--json` line of `horsegirl describe`, so the two cannot
// differ in a field or in the digits of a size.
/// The counts and the measures of one picture.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct Description {
    /// The things that hold nothing.
    #[schemars(schema_with = "count")]
    things: usize,
    #[schemars(schema_with = "count")]
    groups: usize,
    #[schemars(schema_with = "count")]
    links: usize,
    /// The names on the longest chain of links, first to last. Empty when the
    /// picture has no link.
    deepest_path: Vec<String>,
    /// The thing with the most links and how many it has, or `null` when the
    /// picture has no link.
    busiest: Option<Busiest>,
    /// Each link whose two ends have different `owner` values.
    handoffs: Vec<Handoff>,
    /// The width of the picture in pixels, without the margin of a backend.
    #[schemars(schema_with = "pixels")]
    width: serde_json::Number,
    /// The height of the picture in pixels, without the margin of a backend.
    #[schemars(schema_with = "pixels")]
    height: serde_json::Number,
    /// How many collisions the overlap check finds. A good picture has 0.
    #[schemars(schema_with = "count")]
    overlaps: usize,
    /// How many points two links cross at.
    #[schemars(schema_with = "count")]
    crossings: usize,
    /// The story that a sequence or lanes picture draws. Absent for a flow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    story: Option<StoryRead>,
    /// The rings around the focus of a rings picture. Absent for every other lens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rings: Option<RingsRead>,
    /// The owners and the seams of a seams picture. Absent for every other lens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seams: Option<SeamsRead>,
    /// The rows, columns and marks of a matrix picture. Absent for every other lens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    matrix: Option<MatrixRead>,
    /// The boxes of a weight picture. Absent for every other lens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    weight: Option<WeightRead>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct WeightRead {
    /// The key of the fact whose number sets each area.
    by: String,
    /// The sum of the numbers of the boxes that no group holds.
    #[schemars(schema_with = "amount")]
    total: f64,
    /// Each box, the largest first.
    boxes: Vec<WeightBox>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct WeightBox {
    name: String,
    /// The number of the thing, or the sum of the parts of a group.
    #[schemars(schema_with = "amount")]
    value: f64,
    /// The group that holds the box, or null at the top level.
    #[schemars(schema_with = "text_or_null")]
    inside: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct MatrixRead {
    /// The names of the rows and columns, in the order of the grid.
    order: Vec<String>,
    /// Each marked cell: row (`from`) to column (`to`).
    marks: Vec<MatrixMark>,
    /// Each cell that a `-x` rule keeps empty, in the same form.
    rules: Vec<MatrixMark>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct MatrixMark {
    from: String,
    to: String,
    /// The file states the link or the rule as a guess, with a final `?`.
    guess: bool,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct SeamsRead {
    /// The key of the fact that each box is a value of, such as `owner`.
    by: String,
    /// Each box, in sort order of its value.
    owners: Vec<SeamsOwner>,
    /// Each line from one box to another, the most links first.
    seams: Vec<Seam>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct SeamsOwner {
    /// The value of the key, or `no owner` for the things that state none.
    name: String,
    /// The things in the box.
    #[schemars(schema_with = "count")]
    things: usize,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct Seam {
    from: String,
    to: String,
    /// The links from the things of `from` to the things of `to`.
    #[schemars(schema_with = "count")]
    links: usize,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct RingsRead {
    /// The thing at the centre.
    focus: String,
    /// The names on each ring, from the centre out, each in sort order. Ring
    /// `n` holds the things `n` links from the focus, in either direction.
    hops: Vec<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct StoryRead {
    name: String,
    /// The steps that the picture draws, replies included.
    #[schemars(schema_with = "count")]
    steps: usize,
    /// The steps that answer an open call. Each gives an activation bar.
    #[schemars(schema_with = "count")]
    replies: usize,
    /// The names of the things, from the left column to the right. Empty for
    /// lanes and for a storyline.
    columns: Vec<String>,
    /// The owner of each lane, from top to bottom. Absent for a sequence and
    /// for a storyline.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lanes: Vec<String>,
    /// The names of the tracks of a storyline, from top to bottom at the left.
    /// Absent for a sequence and for lanes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tracks: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct Busiest {
    name: String,
    #[schemars(schema_with = "count")]
    links: usize,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct Handoff {
    from: String,
    to: String,
    from_owner: String,
    to_owner: String,
    /// The number of the step that hands off. Absent for a flow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "count")]
    step: Option<usize>,
}

/// The `structuredContent` of a `suggest` result.
#[derive(Debug, Serialize, JsonSchema)]
struct SuggestResult {
    /// One entry for each lens on the language card, in the order of the card.
    lenses: Vec<LensState>,
}

#[derive(Debug, Serialize, JsonSchema)]
struct LensState {
    lens: String,
    /// The question that the lens answers.
    question: String,
    state: LensUse,
    /// Each fact that the lens needs and the file does not state. Empty
    /// unless `state` is `missing`.
    missing: Vec<Need>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum LensUse {
    /// `show <lens>` draws a picture.
    Drawn,
    /// The lens needs facts that the file does not state.
    Missing,
    /// This version does not draw the lens, whatever the facts.
    NotDrawn,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum Need {
    /// A link, written with `->`.
    Links,
    /// A story, written as `story <name> { ... }`.
    Story,
    /// A thing at the centre, named after `from`.
    Focus,
    /// An `owner` on at least two things, as in `Orders { owner: Commerce }`.
    Owner,
    /// A number on a thing, as in `Orders { size: 120 }`.
    Size,
}

/// The `structuredContent` of a `query` result.
#[derive(Debug, Serialize, JsonSchema)]
struct QueryResult {
    #[schemars(schema_with = "answer_or_null")]
    answer: Option<String>,
    /// Every diagnostic of the file.
    diagnostics: Vec<Diagnostic>,
    #[schemars(schema_with = "count")]
    errors: usize,
    #[schemars(schema_with = "count")]
    warnings: usize,
    #[schemars(schema_with = "count")]
    notes: usize,
}

/// The `structuredContent` of a `check` result.
#[derive(Debug, Serialize, JsonSchema)]
struct CheckResult {
    /// Every diagnostic, sorted by start position, then by code.
    diagnostics: Vec<Diagnostic>,
    #[schemars(schema_with = "count")]
    errors: usize,
    #[schemars(schema_with = "count")]
    warnings: usize,
    #[schemars(schema_with = "count")]
    notes: usize,
}

impl CheckResult {
    fn of(source: &str, diagnostics: &[diagnostic::Diagnostic]) -> CheckResult {
        let lines = LineIndex::new(source);
        let count = |severity: diagnostic::Severity| {
            let found = diagnostics.iter().filter(|d| d.severity() == severity);
            found.count()
        };
        CheckResult {
            diagnostics: diagnostics
                .iter()
                .map(|d| Diagnostic::of(&lines, d))
                .collect(),
            errors: count(diagnostic::Severity::Error),
            warnings: count(diagnostic::Severity::Warning),
            notes: count(diagnostic::Severity::Note),
        }
    }
}

/// The `structuredContent` of a `fix` result.
#[derive(Debug, Serialize, JsonSchema)]
struct FixResult {
    /// The file with every safe fix made, and no other byte changed.
    source: String,
    /// How many safe fixes were made.
    #[schemars(schema_with = "count")]
    applied: usize,
    /// Every diagnostic that is left in `source`.
    diagnostics: Vec<Diagnostic>,
    #[schemars(schema_with = "count")]
    errors: usize,
    #[schemars(schema_with = "count")]
    warnings: usize,
    #[schemars(schema_with = "count")]
    notes: usize,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct DrawArguments {
    /// The whole text of one horsegirl file.
    source: String,
    /// `svg` (the default) or `text`: the flow drawn on character cells, as
    /// `horsegirl draw --to text` draws it.
    #[serde(default)]
    format: DrawFormat,
    /// Text only: the most columns, a whole number above 0. The default is
    /// 100. A wider picture gives E0306 and no picture.
    #[serde(default)]
    #[schemars(schema_with = "columns")]
    width: Option<usize>,
    /// Text only: `ascii` (the default), or `boxes` for box-drawing glyphs.
    #[serde(default)]
    chars: Option<DrawChars>,
    /// SVG only: the earlier SVG picture of the file. A thing moves only where
    /// a change needs the room.
    #[serde(default)]
    #[schemars(schema_with = "seed")]
    seed: Option<String>,
}

#[derive(Debug, Default, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum DrawFormat {
    /// SVG in `svg` of each picture.
    #[default]
    Svg,
    /// Text in `text` of each picture.
    Text,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum DrawChars {
    /// `+`, `-` and `|`.
    Ascii,
    /// Box-drawing glyphs.
    Boxes,
}

/// The picture of one `show` line.
#[derive(Debug, Serialize, JsonSchema)]
struct DrawnPicture {
    /// The lens name, and `-2`, `-3` after it for a repeated lens. The command
    /// line names its file `<stem>-<label>.svg`, or `.txt` for text.
    label: String,
    /// The SVG, or `null` when `format` is `text`.
    #[schemars(schema_with = "text_or_null")]
    svg: Option<String>,
    /// The text picture, or `null` when `format` is `svg`.
    #[schemars(schema_with = "text_or_null")]
    text: Option<String>,
}

/// The `structuredContent` of a `draw` result.
#[derive(Debug, Serialize, JsonSchema)]
struct DrawResult {
    /// The SVG of the first `show` line, as before `pictures` existed. `null`
    /// when `format` is `text`.
    #[schemars(schema_with = "text_or_null")]
    svg: Option<String>,
    /// The text of the first `show` line when `format` is `text`, else `null`.
    #[schemars(schema_with = "text_or_null")]
    text: Option<String>,
    /// One picture for each `show` line, in the order of the lines. Empty when
    /// the file has an error.
    pictures: Vec<DrawnPicture>,
    /// Every diagnostic of the file.
    diagnostics: Vec<Diagnostic>,
    #[schemars(schema_with = "count")]
    errors: usize,
    #[schemars(schema_with = "count")]
    warnings: usize,
    #[schemars(schema_with = "count")]
    notes: usize,
}

// A test holds the bytes of this shape to the `--json` line of the command
// line, as `docs/diagnostics.md` promises.
/// What is wrong in the source, where, and the fix when one exists.
#[derive(Debug, Serialize, JsonSchema)]
struct Diagnostic {
    /// `E`, `W` or `N` and four digits. Stable across releases.
    code: String,
    severity: Severity,
    /// Names the cause and says what to do next.
    message: String,
    span: Span,
    /// The replacement. Always present; `null` when there is none.
    fix: Option<Fix>,
}

impl Diagnostic {
    fn of(lines: &LineIndex<'_>, d: &diagnostic::Diagnostic) -> Diagnostic {
        Diagnostic {
            code: d.code.to_owned(),
            severity: match d.severity() {
                diagnostic::Severity::Error => Severity::Error,
                diagnostic::Severity::Warning => Severity::Warning,
                diagnostic::Severity::Note => Severity::Note,
            },
            message: d.message.clone(),
            span: Span::of(lines, &d.span),
            fix: d.fix.as_ref().map(|fix| Fix {
                confidence: match fix.confidence {
                    diagnostic::Confidence::Safe => Confidence::Safe,
                    diagnostic::Confidence::Suggested => Confidence::Suggested,
                },
                description: fix.description.clone(),
                edits: fix
                    .edits
                    .iter()
                    .map(|edit| Edit {
                        span: Span::of(lines, &edit.span),
                        text: edit.text.clone(),
                    })
                    .collect(),
            }),
        }
    }
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum Severity {
    Error,
    Warning,
    Note,
}

/// A range in the source. `end` is exclusive.
#[derive(Debug, Serialize, JsonSchema)]
struct Span {
    start: Position,
    end: Position,
}

impl Span {
    fn of(lines: &LineIndex<'_>, span: &std::ops::Range<usize>) -> Span {
        let at = |offset| {
            let position = lines.position(offset);
            Position {
                line: position.line,
                column: position.column,
            }
        };
        Span {
            start: at(span.start),
            end: at(span.end),
        }
    }
}

/// Lines and columns start at 1. A column counts Unicode scalar values.
#[derive(Debug, Serialize, JsonSchema)]
struct Position {
    #[schemars(schema_with = "one_based")]
    line: usize,
    #[schemars(schema_with = "one_based")]
    column: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Fix {
    confidence: Confidence,
    /// What the fix does, in one sentence.
    description: String,
    /// Edits against the original source. They do not overlap and are sorted.
    edits: Vec<Edit>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum Confidence {
    /// `fix` applies it with no question.
    Safe,
    /// An agent decides.
    Suggested,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Edit {
    span: Span,
    /// Replaces the text in `span`. An empty text deletes it.
    text: String,
}

#[derive(Clone)]
struct Horsegirl;

#[tool_router]
#[expect(
    clippy::unused_self,
    reason = "rmcp calls each tool as a method; the server holds no state"
)]
impl Horsegirl {
    #[tool(
        description = "Return the language card: the whole horsegirl language on one page. Read it before you write a file."
    )]
    fn spec(&self) -> String {
        horsegirl_core::SPEC.to_owned()
    }

    #[tool(
        description = "Check the text of a horsegirl file. Returns every diagnostic with its code, span, message and fix, and the count of each severity."
    )]
    fn check(&self, Parameters(Source { source }): Parameters<Source>) -> Json<CheckResult> {
        Json(CheckResult::of(&source, &checked(&source)))
    }

    #[tool(
        description = "Make every safe fix in the text of a horsegirl file, until none is left. Returns the fixed text, how many fixes were made, and every diagnostic that is left. A suggested fix is left for you to decide."
    )]
    fn fix(&self, Parameters(Source { source }): Parameters<Source>) -> Json<FixResult> {
        let fixed = fix_all_with(&source, &Files::new());
        let left = CheckResult::of(&fixed.text, &checked(&fixed.text));
        Json(FixResult {
            source: fixed.text,
            applied: fixed.applied,
            diagnostics: left.diagnostics,
            errors: left.errors,
            warnings: left.warnings,
            notes: left.notes,
        })
    }

    #[tool(
        description = "Draw the text of a horsegirl file as SVG, or with format text as text, with one picture for each show line in pictures, or one flow picture when it has none. svg, or text, is the first picture. A file with an error gives no picture: svg and text are null, pictures is empty, and the diagnostics say what to fix. A text picture wider than width gives E0306 in the diagnostics and no picture."
    )]
    fn draw(
        &self,
        Parameters(DrawArguments {
            source,
            format,
            width,
            chars,
            seed,
        }): Parameters<DrawArguments>,
    ) -> Result<Json<DrawResult>, String> {
        let text = format == DrawFormat::Text;
        if !text && (width.is_some() || chars.is_some()) {
            return Err(
                "`width` and `chars` set a text picture; add `format` text, or remove them"
                    .to_owned(),
            );
        }
        if text && seed.is_some() {
            return Err(
                "text pictures take no seed; remove `seed`, or remove `format` text".to_owned(),
            );
        }
        let (checked, drawn) = if text {
            let options = terminal::Options {
                charset: match chars {
                    Some(DrawChars::Boxes) => Charset::Boxes,
                    _ => Charset::Ascii,
                },
                width: width.unwrap_or(terminal::WIDTH),
            };
            drawn_text(&source, options)?
        } else {
            let (checked, pictures) = drawn(&source, seed.as_deref())?;
            let pictures = pictures.into_iter();
            (
                checked,
                pictures.map(|p| (p.label, Some(p.svg), None)).collect(),
            )
        };
        let pictures: Vec<DrawnPicture> = drawn
            .into_iter()
            .map(|(label, svg, text)| DrawnPicture { label, svg, text })
            .collect();
        Ok(Json(DrawResult {
            svg: pictures.first().and_then(|p| p.svg.clone()),
            text: pictures.first().and_then(|p| p.text.clone()),
            pictures,
            diagnostics: checked.diagnostics,
            errors: checked.errors,
            warnings: checked.warnings,
            notes: checked.notes,
        }))
    }

    #[tool(
        description = "Print the text of a horsegirl file in its one canonical form. Returns the formatted text as source, or null when the file has an error that stops the formatter, and every diagnostic of the file."
    )]
    fn fmt(
        &self,
        Parameters(Source { source }): Parameters<Source>,
    ) -> Result<Json<FmtResult>, String> {
        let formatted = horsegirl_core::format::format(&source).ok();
        // The formatter returns such a file as it is, which would read as a
        // file already in canonical form.
        if formatted.is_some()
            && let Some(name) = horsegirl_core::format::unquotable_name(&source)
        {
            return Err(format!(
                "The file has no canonical form: the name `{name}` needs quotes, and quotes cannot hold a `\"`. Rename it without the `\"`."
            ));
        }
        let checked = CheckResult::of(&source, &checked(&source));
        Ok(Json(FmtResult {
            source: formatted,
            diagnostics: checked.diagnostics,
            errors: checked.errors,
            warnings: checked.warnings,
            notes: checked.notes,
        }))
    }

    #[tool(
        description = "Append a fact to the text of a horsegirl file, and change no byte before it. The fact is fixed and written in canonical form. Returns the new text as source, each line added, and each statement the file states already. A fact that contradicts the file, or a file with an error, gives a refusal and the text as it was."
    )]
    fn add(
        &self,
        Parameters(AddArguments { source, fact }): Parameters<AddArguments>,
    ) -> Json<AddResult> {
        Json(
            match horsegirl_core::add::add_with(&source, &fact, &Files::new()) {
                Ok(added) => AddResult {
                    source: added.text,
                    added: added
                        .added
                        .into_iter()
                        .map(|(line, text)| AddedLine { line, text })
                        .collect(),
                    present: added
                        .present
                        .into_iter()
                        .map(|(text, line)| PresentLine { line, text })
                        .collect(),
                    refusal: None,
                },
                Err(refusal) => {
                    let lines = LineIndex::new(&refusal.source);
                    let diagnostics = refusal.diagnostics.iter();
                    AddResult {
                        source,
                        added: Vec::new(),
                        present: Vec::new(),
                        refusal: Some(AddRefusal {
                            message: refusal.message,
                            diagnostics: diagnostics.map(|d| Diagnostic::of(&lines, d)).collect(),
                            checked: refusal.source,
                        }),
                    }
                }
            },
        )
    }

    #[tool(
        description = "Read back what each picture of a horsegirl file shows, as draw would draw it: the count of things, groups and links, the deepest path, the busiest thing, each handoff between two owners, the drawn size, and the number of overlaps and crossings. A good picture has 0 overlaps. A file with an error gives no picture, and the diagnostics say what to fix."
    )]
    fn describe(
        &self,
        Parameters(DescribeArguments { source, seed }): Parameters<DescribeArguments>,
    ) -> Result<Json<DescribeResult>, String> {
        let (checked, drawn) = drawn(&source, seed.as_deref())?;
        let mut pictures = Vec::with_capacity(drawn.len());
        for picture in drawn {
            let read = horsegirl_core::describe::describe(&picture.scene);
            let facts = serde_json::from_str(&read.to_json())
                .map_err(|error| format!("cannot read the description back: {error}"))?;
            pictures.push(DescribedPicture {
                label: picture.label,
                text: read.text(),
                facts,
            });
        }
        Ok(Json(DescribeResult {
            pictures,
            diagnostics: checked.diagnostics,
            errors: checked.errors,
            warnings: checked.warnings,
            notes: checked.notes,
        }))
    }

    #[tool(
        description = "List each lens on the language card and whether show <lens> draws from the facts of a horsegirl file: drawn, missing with the facts to add, or not-drawn by this version. Reads the facts that parse, so it works on a file that is not finished."
    )]
    fn suggest(&self, Parameters(Source { source }): Parameters<Source>) -> Json<SuggestResult> {
        let tree = horsegirl_core::syntax::parse(&source).tree;
        let mut model = horsegirl_core::model::lower(&tree);
        model.inherit_owners();
        let lenses = horsegirl_core::suggest::suggest(&model)
            .into_iter()
            .map(|suggestion| {
                let (state, missing) = match suggestion.state {
                    State::Drawn => (LensUse::Drawn, Vec::new()),
                    State::NotDrawn => (LensUse::NotDrawn, Vec::new()),
                    State::Missing(needs) => (LensUse::Missing, needs),
                };
                LensState {
                    lens: suggestion.lens.to_owned(),
                    question: suggestion.question.to_owned(),
                    state,
                    missing: missing
                        .into_iter()
                        .map(|need| match need {
                            lens::Need::Links => Need::Links,
                            lens::Need::Story => Need::Story,
                            lens::Need::Focus => Need::Focus,
                            lens::Need::Owner => Need::Owner,
                            lens::Need::Size => Need::Size,
                        })
                        .collect(),
                }
            })
            .collect();
        Json(SuggestResult { lenses })
    }

    #[tool(
        description = "Answer a question about the paths and the owners of a horsegirl file: paths A to B, reaches X, from X, or owners of S. A path follows links, never a -x rule, and holds no thing twice. An answer lists at most 100 paths. A file with an error gives no answer, and the diagnostics say what to fix."
    )]
    fn query(
        &self,
        Parameters(QueryArguments { source, question }): Parameters<QueryArguments>,
    ) -> Result<Json<QueryResult>, String> {
        let question = horsegirl_core::query::parse(&question)?;
        let checked = CheckResult::of(&source, &self::checked(&source));
        let answer = if checked.errors == 0 {
            let tree = horsegirl_core::syntax::parse(&source).tree;
            let mut model = horsegirl_core::model::lower(&tree);
            model.inherit_owners();
            Some(horsegirl_core::query::answer(&model, &question)?)
        } else {
            None
        };
        Ok(Json(QueryResult {
            answer,
            diagnostics: checked.diagnostics,
            errors: checked.errors,
            warnings: checked.warnings,
            notes: checked.notes,
        }))
    }
}

/// The diagnostics of `source` for `check`, `fix`, `draw`, `describe` and
/// `query`, as `add` gives them too. The server
/// reads no file, so each `load` line is `E0800`: a tool takes the text of
/// one file and nothing else.
fn checked(source: &str) -> Vec<diagnostic::Diagnostic> {
    data::check(source, &Files::new())
}

/// The diagnostics of `source`, and its pictures when it has no error.
///
/// # Errors
///
/// The reason, when a clean file names a lens that this version does not draw.
fn drawn(source: &str, seed: Option<&str>) -> Result<(CheckResult, Vec<Picture>), String> {
    let mut found = self::checked(source);
    let checked = CheckResult::of(source, &found);
    if checked.errors > 0 {
        return Ok((checked, Vec::new()));
    }
    let mut notes = Vec::new();
    let mut last = None;
    let pictures = horsegirl_core::picture::pictures_seeded(
        source,
        "diagram",
        &horsegirl_core::theme::Theme::plain(),
        &Files::new(),
        |wanted: &Wanted| earlier(seed?, wanted, &mut last, &mut notes),
    )
    .map_err(|d| d.message)?;
    found.append(&mut notes);
    found.sort_by(|a, b| (a.span.start, a.code).cmp(&(b.span.start, b.code)));
    Ok((CheckResult::of(source, &found), pictures))
}

/// The seed of `svg` for the picture that `wanted` asks about, with a note
/// when it is not used in full. Each note is there once, whatever the count of
/// `show` lines. `last` keeps the last seed that is read, with its lens and
/// count of things, so that equal `show` lines parse the text once. Only one is
/// kept, because a file can ask for many, and each can be as large as the text.
fn earlier(
    svg: &str,
    wanted: &Wanted,
    last: &mut Option<((&'static str, usize), Option<NamedSeed>)>,
    notes: &mut Vec<diagnostic::Diagnostic>,
) -> Option<NamedSeed> {
    let asked = (wanted.lens, wanted.things);
    if let Some((last, seed)) = last
        && *last == asked
    {
        return seed.clone();
    }
    let (found, message) = if wanted.takes_seed {
        let (found, why) = NamedSeed::read(svg, wanted.lens, SeedUnit::Px, wanted.things);
        let message = why.map(|why| format!("The `seed` is not used in full: {why}."));
        (found, message)
    } else {
        let lens = wanted.lens;
        let message =
            format!("`show {lens}` has no places, so the `seed` does not change its picture.");
        (None, Some(message))
    };
    if let Some(message) = message
        && notes.iter().all(|note| note.message != message)
    {
        notes.push(diagnostic::Diagnostic {
            code: "N0900",
            span: 0..0,
            message,
            fix: None,
        });
    }
    *last = Some((asked, found.clone()));
    found
}

/// One drawn picture: its label, its SVG and its text. One of the two is set.
type Drawn = (String, Option<String>, Option<String>);

/// The diagnostics of `source`, and its text pictures when it has no error and
/// each fits `options.width`. A picture that is too wide gives E0306 as a
/// diagnostic and no picture.
///
/// # Errors
///
/// The reason, when a clean file names a lens that has no text form.
fn drawn_text(
    source: &str,
    options: terminal::Options,
) -> Result<(CheckResult, Vec<Drawn>), String> {
    let mut found = checked(source);
    if found
        .iter()
        .any(|d| d.severity() == diagnostic::Severity::Error)
    {
        return Ok((CheckResult::of(source, &found), Vec::new()));
    }
    let pictures = match horsegirl_core::picture::texts(source, options) {
        Ok(texts) => texts
            .into_iter()
            .map(|(label, text)| (label, None, Some(text)))
            .collect(),
        Err(d) if d.code == "E0306" => {
            found.push(d);
            Vec::new()
        }
        Err(d) => return Err(d.message),
    };
    Ok((CheckResult::of(source, &found), pictures))
}

// The generated `get_info` answers at once; rmcp's trait makes it async.
#[expect(clippy::unused_async_trait_impl, reason = "the code is generated")]
#[tool_handler(
    name = "horsegirl",
    instructions = "horsegirl is a diagram language. Call spec first and read the card. Then write a file, call check, apply the fixes (fix makes every safe one), and call draw for the SVG, or with format text for a picture of text. Call describe to read the picture back as text, add to append a fact, fmt for the canonical form, suggest for the lenses the facts support, and query for paths and owners."
)]
impl ServerHandler for Horsegirl {}

#[cfg(test)]
mod tests {
    use super::*;
    use horsegirl_core::check::check;

    /// The MCP shape and the `--json` line of the command line are the same
    /// bytes, as `docs/diagnostics.md` promises.
    #[test]
    fn a_diagnostic_is_the_same_bytes_as_its_json_line() {
        let source = "Café --> Payments\nOrders -> Payments\nC -> API@v2\nA {\n";
        let diagnostics = check(source);
        // Both arms of `fix`, and a column past a two-byte letter.
        assert!(
            diagnostics.iter().any(|d| d.fix.is_some()),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics.iter().any(|d| d.fix.is_none()),
            "{diagnostics:?}"
        );
        let lines = LineIndex::new(source);
        for d in &diagnostics {
            let value = serde_json::to_value(Diagnostic::of(&lines, d)).unwrap();
            assert_eq!(serde_json::to_string(&value).unwrap(), d.to_json(&lines));
        }
    }
}
