//! The pictures of a file: one SVG for each `show` line.
//!
//! The command line, the MCP server and the WebAssembly package all draw
//! through this one function, so the three give the same bytes.

use std::ops::Range;

use crate::diagnostic::Diagnostic;
use crate::lens;
use crate::model::lower;
use crate::scene::Scene;
use crate::svg;
use crate::syntax::parse;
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
}

/// The pictures of `source`, a file with no error: one for each `show` line,
/// in the order of the lines, or one flow picture when it has none.
///
/// # Errors
///
/// E0302: a `show` line names a lens that this version does not draw. Its
/// message says what to write instead.
pub fn pictures(source: &str, title: &str, theme: &Theme) -> Result<Vec<Picture>, Diagnostic> {
    let model = lower(&parse(source).tree);
    let names: Vec<(&str, Option<usize>, Range<usize>)> = if model.shows.is_empty() {
        vec![("flow", None, 0..0)]
    } else {
        model
            .shows
            .iter()
            .map(|show| (show.lens.as_str(), show.depth, show.span.clone()))
            .collect()
    };
    let mut pictures: Vec<Picture> = Vec::new();
    for (name, depth, span) in names {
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
        let same = pictures
            .iter()
            .filter(|picture| picture.label.split('-').next() == Some(name))
            .count();
        let label = if same == 0 {
            name.to_owned()
        } else {
            format!("{name}-{}", same + 1)
        };
        let scene = lens::draw(&model, lens, depth, STYLE);
        let svg = svg::draw_with(&scene, title, theme, theme::MARGIN);
        pictures.push(Picture { label, scene, svg });
    }
    Ok(pictures)
}
