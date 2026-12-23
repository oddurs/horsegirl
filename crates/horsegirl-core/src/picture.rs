//! The pictures of a file: one SVG, or one text, for each `show` line.
//!
//! The command line, the MCP server and the WebAssembly package all draw SVG
//! through [`pictures_with`], so the three give the same bytes. The command
//! line draws text through [`texts_with`]. Each takes the tables that the
//! file loads, as [`data::files`] reads them.

use crate::check::THICKNESS;
use crate::data::{self, Files};
use crate::diagnostic::Diagnostic;
use crate::diff::{self, Changes};
use crate::lens::{self, Lens, NamedSeed, Solver};
use crate::model::{Model, Show, lower};
use crate::scene::{Scene, Unit};
use crate::svg;
use crate::syntax::parse;
use crate::terminal;
use crate::text::Style;
use crate::theme::{self, Theme};

/// The size of the text of a picture, in pixels.
pub const STYLE: Style = Style { size: 14.0 };

/// One picture of a file: the SVG of one `show` line.
pub struct Picture {
    /// The lens name, and `-2`, `-3` after it when an earlier `show` line has
    /// the same lens. It is the part of the file name after the file stem.
    pub label: String,
    pub scene: Scene,
    pub svg: String,
    /// The places of this picture, for the next draw. `None` for a lens that
    /// has none, and for a picture of a diff.
    pub seed: Option<NamedSeed>,
}

/// The pictures of `source`, a file with no error: one for each `show` line,
/// in the order of the lines, or one flow picture when it has none.
///
/// # Errors
///
/// E0302: a `show` line names a lens that this version does not draw. Its
/// message says what to write instead.
pub fn pictures(source: &str, title: &str, theme: &Theme) -> Result<Vec<Picture>, Diagnostic> {
    pictures_with(source, title, theme, data::NONE)
}

/// [`pictures`], with the facts of the tables in `files` joined to the
/// model, and each link of a `show flow { thickness: field }` picture as
/// wide as its number.
///
/// # Errors
///
/// As [`pictures`].
pub fn pictures_with(
    source: &str,
    title: &str,
    theme: &Theme,
    files: &Files,
) -> Result<Vec<Picture>, Diagnostic> {
    pictures_seeded(source, title, theme, files, |_| None)
}

/// A picture that can start from an earlier one, as [`pictures_seeded`] asks
/// about it.
pub struct Wanted<'a> {
    /// The label of the [`Picture`].
    pub label: &'a str,
    /// The file has this one `show` line, or none.
    pub alone: bool,
    /// The name of the lens.
    pub lens: &'static str,
    /// The things of the file, as this picture shows them. Every rank of a
    /// seed is below it.
    pub things: usize,
    /// The lens has places. When it has none, a seed changes nothing, and the
    /// answer is not used.
    pub takes_seed: bool,
}

/// [`pictures_with`], with each picture that has a seed laid out from the one
/// that `earlier` gives. Each such SVG holds its own seed in a `<metadata>`
/// element. The same source, theme, tables and seeds give the same bytes.
///
/// `earlier` gives the seed of the picture that a reader saw before, when
/// there is one. It is generic, not a trait object, so that a build that gives
/// no seed, such as the WebAssembly package, leaves out the seeded layout.
///
/// # Errors
///
/// As [`pictures`].
pub fn pictures_seeded(
    source: &str,
    title: &str,
    theme: &Theme,
    files: &Files,
    mut earlier: impl FnMut(&Wanted) -> Option<NamedSeed>,
) -> Result<Vec<Picture>, Diagnostic> {
    let mut model = lower(&parse(source).tree);
    // The checks report the diagnostics of the tables, and a host checks a
    // file before it draws it.
    let _ = data::join(&mut model, files);
    model.inherit_owners();
    let found = shows(&model)?;
    let alone = found.len() == 1;
    let pictures = found.into_iter().map(|(label, show, lens)| {
        let depth = show.and_then(|show| show.depth);
        let unit = Unit::Px(STYLE);
        let shown = lens::shown(&model, show);
        let seed = ask(&mut earlier, &label, alone, lens, &shown);
        let (mut scene, next) =
            lens::draw_in(&shown, lens, depth, arg(show, lens), unit, seed.as_ref());
        // The seams lens binds thickness itself, and its line has no braces.
        if let Some(field) = thickness(show, lens) {
            scene.thickness = Some(field);
        }
        let mut svg = svg::draw_with(&scene, title, theme, theme::MARGIN);
        // A storyline has a seed too, which only `diff` passes on: the text
        // form holds none of it.
        if let Some(next) = next.as_ref().filter(|_| lens.takes_seed()) {
            svg.insert_str(svg.len() - "</svg>\n".len(), &next.metadata());
        }
        Picture {
            label,
            scene,
            svg,
            seed: next,
        }
    });
    Ok(pictures.collect())
}

/// The seed that `earlier` gives for the picture of `lens`, when that lens has
/// one. `earlier` hears of every picture, so that it can say that a seed it
/// was given changes nothing.
fn ask(
    earlier: &mut impl FnMut(&Wanted) -> Option<NamedSeed>,
    label: &str,
    alone: bool,
    lens: &Lens,
    shown: &Model,
) -> Option<NamedSeed> {
    let seed = earlier(&Wanted {
        label,
        alone,
        lens: lens.name,
        things: shown.things.len(),
        takes_seed: lens.takes_seed(),
    });
    seed.filter(|_| lens.takes_seed())
}

/// One version of a file, with the tables that it loads.
#[derive(Clone, Copy)]
pub struct Version<'a> {
    pub source: &'a str,
    pub files: &'a Files,
}

impl Version<'_> {
    fn model(self) -> Model {
        let mut model = lower(&parse(self.source).tree);
        // As in `pictures_with`: a host checks a file before it draws it.
        let _ = data::join(&mut model, self.files);
        model.inherit_owners();
        model
    }
}

/// The pictures of what changed from `before` to `after`, two files with no
/// error: one for each `show` line of `after`, as [`pictures`] gives them.
///
/// A picture draws what either version states. What `after` adds has the
/// accent colour and what it removes is dotted, so no other thing has a
/// colour. A flow is laid out from the picture of `before`: a thing of it
/// moves only where the change needs the room, and a group that its picture
/// folds stays folded unless the change is inside. When nothing changed, the
/// pictures are those of `after`.
///
/// # Errors
///
/// As [`pictures`], with the span in `after`.
pub fn diffs(
    before: Version,
    after: Version,
    title: &str,
    theme: &Theme,
) -> Result<Vec<Picture>, Diagnostic> {
    diffs_seeded(before, after, title, theme, |_| None)
}

/// [`diffs`], with the picture of `before` laid out from the one that
/// `earlier` gives. `things` of a [`Wanted`] counts the things of `before`.
///
/// # Errors
///
/// As [`pictures`], with the span in `after`.
pub fn diffs_seeded(
    before: Version,
    after: Version,
    title: &str,
    theme: &Theme,
    mut earlier: impl FnMut(&Wanted) -> Option<NamedSeed>,
) -> Result<Vec<Picture>, Diagnostic> {
    let (was, now) = (before.model(), after.model());
    let union = diff::union(&was, &now);
    if union.changes.is_empty() {
        let mut pictures = pictures_seeded(after.source, title, theme, after.files, earlier)?;
        for picture in &mut pictures {
            // For the read-back alone: the SVG stays the plain one.
            picture.scene.changes = Some(Changes::default());
        }
        return Ok(pictures);
    }
    let unit = Unit::Px(STYLE);
    let found = shows(&union.model)?;
    let alone = found.len() == 1;
    let pictures = found.into_iter().map(|(label, show, lens)| {
        let depth = show.and_then(|show| show.depth);
        let key =
            (lens.solver == Solver::Nested).then(|| arg(show, lens).unwrap_or(lens::weight::SIZE));
        let weighed = key.map(|key| union.weighed(key));
        let model = weighed.as_ref().unwrap_or(&union.model);
        let (was, both) = (lens::shown(&was, show), lens::shown(model, show));
        let start = ask(&mut earlier, &label, alone, lens, &was);
        let (_, seed) = lens::draw_in(&was, lens, depth, arg(show, lens), unit, start.as_ref());
        let seed = seed.map(|seed| NamedSeed { keep: true, ..seed });
        let folded = union.folds(&both, &was, lens, depth);
        let both = match key {
            Some(key) => union.sized(both, &folded, key),
            None => both,
        };
        let (mut scene, _) =
            lens::draw_folded(&both, lens, &folded, arg(show, lens), unit, seed.as_ref());
        if let Some(field) = thickness(show, lens) {
            scene.thickness = Some(field);
        }
        union.mark(&mut scene, &both);
        // The first colour of a theme is the accent, which marks a change.
        scene.colour = None;
        scene.changes = Some(union.changes.clone());
        let svg = svg::draw_with(&scene, title, theme, theme::MARGIN);
        Picture {
            label,
            scene,
            svg,
            seed: None,
        }
    });
    Ok(pictures.collect())
}

/// The pictures of `source` for a terminal, as [`pictures`] gives them, each
/// with its label: the flow drawn down on character cells.
///
/// # Errors
///
/// E0302, as [`pictures`], and for a lens that draws in px only, such as
/// `sequence`, `lanes`, `matrix`, `rings` and `seams`. E0306: a picture is wider than `options.width`.
/// Its message names the width and the limit, and no picture is given.
pub fn texts(
    source: &str,
    options: terminal::Options,
) -> Result<Vec<(String, String)>, Diagnostic> {
    texts_with(source, options, data::NONE)
}

/// [`texts`], with the facts of the tables in `files` joined to the model.
/// A text picture draws every link one cell wide, so it shows no thickness.
///
/// # Errors
///
/// As [`texts`].
pub fn texts_with(
    source: &str,
    options: terminal::Options,
    files: &Files,
) -> Result<Vec<(String, String)>, Diagnostic> {
    let mut model = lower(&parse(source).tree);
    // The checks report the diagnostics of the tables, and a host checks a
    // file before it draws it.
    let _ = data::join(&mut model, files);
    model.inherit_owners();
    let mut texts = Vec::new();
    for (label, show, lens) in shows(&model)? {
        if !lens.draws_cells() {
            // Mermaid has a sequence diagram, and no form for lanes.
            let (forms, instead) = if lens.solver == Solver::Sequence {
                (
                    "as SVG and as Mermaid",
                    "without `--to text`, or with `--to mermaid`",
                )
            } else {
                ("as SVG only", "without `--to text`")
            };
            return Err(Diagnostic {
                code: "E0302",
                span: show.map_or(0..0, |show| show.span.clone()),
                message: format!(
                    "`show {}` draws {forms}, and not as text. Draw it {instead}.",
                    lens.name
                ),
                fix: None,
            });
        }
        let depth = show.and_then(|show| show.depth);
        let (scene, _) = lens::draw_in(
            &lens::shown(&model, show),
            lens,
            depth,
            arg(show, lens),
            Unit::Cell,
            None,
        );
        match terminal::draw(&scene, options) {
            Ok(text) => texts.push((label, text)),
            Err(wide) => {
                let (line, part) = show.map_or_else(
                    || {
                        (
                            "The flow of the file".to_owned(),
                            "add `show flow at depth N` or `show flow where ...`",
                        )
                    },
                    |_| {
                        (
                            format!("The picture of `show {}`", lens.name),
                            "add `at depth` or `where` on its `show` line",
                        )
                    },
                );
                return Err(Diagnostic {
                    code: "E0306",
                    span: show.map_or(0..0, |show| show.span.clone()),
                    message: format!(
                        "{line} is {} columns wide, and the limit is {}. Give a larger limit with --width {}, draw it as SVG, or draw a part of it: {part}.",
                        wide.width, wide.limit, wide.width
                    ),
                    fix: None,
                });
            }
        }
    }
    Ok(texts)
}

/// The name after `of`, `from` or `by` on a `show` line: the focus of a
/// rings picture, or the key of a seams picture. A weight picture takes the
/// key that `{ area: ... }` names instead.
fn arg<'a>(show: Option<&'a Show>, lens: &Lens) -> Option<&'a str> {
    if lens.solver == Solver::Nested {
        return crate::check::area(show?);
    }
    show.and_then(|show| show.arg.as_ref())
        .map(|(_, name)| name.as_str())
}

/// The field that the `show` line binds to `thickness`, when its lens draws
/// it. The checks report a binding that the lens cannot draw.
fn thickness(show: Option<&Show>, lens: &Lens) -> Option<String> {
    let dials = show.map_or(&[][..], |show| show.dials.as_slice());
    let dial = dials.iter().find(|dial| dial.channel == THICKNESS);
    dial.filter(|_| lens.name == "flow")
        .map(|dial| dial.field.clone())
}

/// One picture of a file: its label, its `show` line and its lens.
type Shown<'a> = (String, Option<&'a Show>, &'static Lens);

/// Each picture of `model`, in the order of the lines, or one flow when the
/// file has no `show` line.
fn shows(model: &Model) -> Result<Vec<Shown<'_>>, Diagnostic> {
    let shows: Vec<Option<&Show>> = if model.shows.is_empty() {
        vec![None]
    } else {
        model.shows.iter().map(Some).collect()
    };
    let mut found: Vec<Shown<'_>> = Vec::new();
    for show in shows {
        let name = show.map_or("flow", |show| show.lens.as_str());
        let span = show.map_or(0..0, |show| show.span.clone());
        // The checks accept every lens of the language card; this version
        // draws fewer, so a file can be clean and still name a lens with no
        // solver.
        let Some(lens) = lens::find(name) else {
            let drawn: Vec<&str> = lens::DRAWN.iter().map(|lens| lens.name).collect();
            return Err(Diagnostic {
                code: "E0302",
                span,
                message: format!(
                    "`show {name}` names a lens that this version does not draw. It draws: {}. Change that `show` line to one of those.",
                    drawn.join(", ")
                ),
                fix: None,
            });
        };
        let same = found
            .iter()
            .filter(|(label, _, _)| label.split('-').next() == Some(name))
            .count();
        let label = if same == 0 {
            name.to_owned()
        } else {
            format!("{name}-{}", same + 1)
        };
        found.push((label, show, lens));
    }
    Ok(found)
}
