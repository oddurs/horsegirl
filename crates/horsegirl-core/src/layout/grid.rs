//! The grid solver: a row and a column for each thing, a mark in the cell
//! of each link and of each rule, and a guide on both sides of each row and
//! each column.
//!
//! Nothing is searched. Row `i` and column `i` both hold thing `i` of the
//! model, so the rows run down and the columns run across in model order. A
//! link from `a` to `b` marks the cell in the row of `a` and the column of
//! `b`, and a rule `a -x b` marks the same cell. A thing that holds other things is a row and a column like any other
//! thing: the grid draws no group.
//!
//! Each column is as wide as the widest name and `NAME_PAD` on each side, so
//! the name above a column fits in it. The names of the rows stand in a band
//! left of the grid, right-aligned, and the names of the columns in a band
//! above it, so no name meets a mark or another name. `model::lower` makes
//! one link of each pair of ends, so no two links share a cell. Two rules with
//! different reasons can have the same ends: the first has the cell. A link
//! that breaks a rule has the cell alone. That file has the error `E0500`, so
//! only a caller that places it all the same sees this.
//!
//! A guide is a line between two rows or two columns, and at the two edges
//! of the grid. It runs through the band of names too, so it ties a name to
//! its cells. A guide of the rows starts left of the widest row name and lies
//! below the band of column names. A guide of the columns starts above the
//! column names and lies right of the band of row names. A mark sits in the
//! middle of its cell. So no guide meets a name or a mark.
//!
//! The no-overlap argument depends on `BOX_HEIGHT` being at least the line
//! height at the fixed style size of 14: 36 px against about 15.6 px. A row
//! lower than one line would let the names of two rows meet.

use crate::lens::{BOX_HEIGHT, NAME_PAD};
use crate::model::{Model, Rule, ThingId};
use crate::scene::{Placement, Point, Rect};
use crate::text::{self, Style};

/// The room between the band of names and the grid, on each of the two
/// sides with names.
const GAP: f64 = 12.0;
/// The side of the square mark of a link or a rule.
const MARK: f64 = 12.0;

/// Places `model` as a grid: the name of each thing at the head of its row
/// and of its column, and a mark in the cell of each link and each rule. A
/// model with no thing places nothing.
#[must_use]
pub fn place(model: &Model, style: Style) -> Placement {
    let widths: Vec<f64> = (model.things.iter())
        .map(|thing| text::measure(&thing.name, style).width)
        .collect();
    let widest = widths.iter().copied().fold(0.0, f64::max);
    let line = text::measure("", style).height;
    let column = widest + 2.0 * NAME_PAD;
    // The centres come from a running sum, not from a product with an index,
    // so the code has no cast and each centre is the sum of the sizes before it.
    let centres = |start: f64, size: f64| {
        let mut at = start + size / 2.0;
        widths.iter().map(move |_| {
            let centre = at;
            at += size;
            centre
        })
    };
    let across: Vec<f64> = centres(widest + GAP, column).collect();
    let down: Vec<f64> = centres(line + GAP, BOX_HEIGHT).collect();

    let columns = across.iter().map(|&x| Point { x, y: line / 2.0 });
    let rows = widths.iter().zip(&down).map(|(&width, &y)| Point {
        x: widest - width / 2.0,
        y,
    });
    let edges = |start: f64, size: f64| {
        let after = widths.iter().scan(start, move |at, _| {
            *at += size;
            Some(*at)
        });
        let first = (!widths.is_empty()).then_some(start);
        first.into_iter().chain(after).collect::<Vec<f64>>()
    };
    let (lefts, tops) = (edges(widest + GAP, column), edges(line + GAP, BOX_HEIGHT));
    let right = lefts.last().copied().unwrap_or_default();
    let bottom = tops.last().copied().unwrap_or_default();
    let level = tops
        .iter()
        .map(|&y| [Point { x: 0.0, y }, Point { x: right, y }]);
    let upright = (lefts.iter()).map(|&x| [Point { x, y: 0.0 }, Point { x, y: bottom }]);
    let cell = |from: ThingId, to: ThingId| Rect {
        x: across[to] - MARK / 2.0,
        y: down[from] - MARK / 2.0,
        width: MARK,
        height: MARK,
    };
    let taken = |index: usize, rule: &Rule| {
        let ends = (rule.from, rule.to);
        model.links.iter().any(|link| (link.from, link.to) == ends)
            || model.rules[..index].iter().any(|r| (r.from, r.to) == ends)
    };
    Placement {
        headers: columns.enumerate().chain(rows.enumerate()).collect(),
        marks: (model.links.iter())
            .map(|link| cell(link.from, link.to))
            .collect(),
        rules: (model.rules.iter().enumerate())
            .map(|(index, rule)| (!taken(index, rule)).then(|| cell(rule.from, rule.to)))
            .collect(),
        guides: level.chain(upright).collect(),
        ..Placement::default()
    }
}
