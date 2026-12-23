//! The weight lens: the area of each box is a number that the file states.
//!
//! A thing that holds nothing states its number in a fact. A group is the sum
//! of its parts. A link says nothing about size, so the picture draws none.

use super::fold;
use crate::layout::nested;
use crate::model::{Fact, Model, ThingId};
use crate::scene::{self, Area, Placement, Rect, Role, Scene, Shape, Unit};
use crate::sort;
use crate::text::Style;

/// The key of the fact that sizes a box when the `show` line names no other.
pub const SIZE: &str = "size";

/// The least room between a text and the side of its box.
const SIDE: f64 = 4.0;
/// The least room between a text and the top or bottom of its box.
const EDGE: f64 = 2.0;

/// The largest number that sizes a box. A sum of whole numbers this size
/// stays finite and close to exact.
pub const LARGEST: f64 = 1e15;

/// The number that a fact value states, when it can size a box: digits, with
/// at most one point, and [`LARGEST`] at the most.
#[must_use]
pub fn amount(value: &str) -> Option<f64> {
    digits(value).filter(|&number| number <= LARGEST)
}

/// The value of digits with at most one point. This is not `parse::<f64>`, so
/// that the WebAssembly package, which holds no float parser, draws what the
/// command line draws.
pub(crate) fn digits(value: &str) -> Option<f64> {
    let mut number = 0.0;
    let mut scale = 1.0;
    let (mut digits, mut point) = (0, false);
    for c in value.trim().chars() {
        if c == '.' && !point && digits > 0 {
            point = true;
            digits = 0;
        } else {
            number = number * 10.0 + f64::from(c.to_digit(10)?);
            digits += 1;
            if point {
                scale *= 10.0;
            }
        }
    }
    let number = number / scale;
    (digits > 0 && !number.is_nan()).then_some(number)
}

/// A number as the picture writes it: two decimals at most, and every digit
/// of a number that two decimals would write as 0.
#[must_use]
pub(crate) fn written(value: f64) -> String {
    let short = scene::number(value);
    if short == "0" && value > 0.0 {
        value.to_string()
    } else {
        short
    }
}

/// The value of the fact `key` that `thing` states.
pub(crate) fn stated<'a>(model: &'a Model, thing: ThingId, key: &str) -> Option<&'a str> {
    let facts = &model.things[thing].facts;
    let fact = facts.iter().find(|fact| fact.key == key)?;
    Some(&fact.value)
}

/// Takes out of `selection` each group of `model` that keeps no thing with a
/// number: a `where` clause that drops its parts leaves no sum, and the number
/// that the group states itself is never read. A weight picture draws no link,
/// so the links, the rules and the stories go too.
pub(super) fn prune(selection: &mut Model, model: &Model) {
    // By name, because the selection numbers its things anew. A search of
    // the model for each thing would read every thing each time.
    let mut groups: Vec<&str> = (model.groups().into_iter())
        .map(|group| model.things[group].name.as_str())
        .collect();
    sort::by(&mut groups, Ord::cmp);
    let group = |name: &str| groups.binary_search(&name).is_ok();
    let mut keep: Vec<bool> = selection.things.iter().map(|t| !group(&t.name)).collect();
    for leaf in 0..keep.len() {
        if !keep[leaf] || group(&selection.things[leaf].name) {
            continue;
        }
        let mut at = selection.things[leaf].parent;
        while let Some(holder) = at {
            keep[holder] = true;
            at = selection.things[holder].parent;
        }
    }
    let mut index = Vec::with_capacity(keep.len());
    let mut kept = 0;
    for &stays in &keep {
        index.push(kept);
        kept += usize::from(stays);
    }
    let mut stays = keep.iter();
    selection
        .things
        .retain(|_| stays.next().copied().unwrap_or(false));
    for thing in &mut selection.things {
        thing.parent = thing.parent.map(|parent| index[parent]);
    }
    selection.links.clear();
    selection.rules.clear();
    selection.stories.clear();
}

/// The number of each thing: the one it states when it holds nothing, and the
/// sum of its parts when it is a group. `None` when there is no number.
fn areas(model: &Model, key: &str) -> Vec<Option<f64>> {
    let group = model.holding();
    let mut areas: Vec<Option<f64>> = vec![None; model.things.len()];
    for leaf in (0..model.things.len()).filter(|&thing| !group[thing]) {
        let Some(number) = stated(model, leaf, key).and_then(amount) else {
            continue;
        };
        let chain = std::iter::successors(Some(leaf), |&at| model.things[at].parent);
        for at in chain {
            areas[at] = Some((areas[at].unwrap_or(0.0) + number).min(f64::MAX));
        }
    }
    areas
}

/// The number of each group, and `None` for a thing that holds nothing: the
/// sum replaces any number that a group states itself.
fn sums(model: &Model, areas: &[Option<f64>]) -> Vec<Option<f64>> {
    let mut sums = vec![None; model.things.len()];
    for thing in &model.things {
        if let Some(group) = thing.parent {
            sums[group] = areas[group];
        }
    }
    sums
}

/// The picture of the nested solver, and the worst error of an area in it
/// (see [`nested::Layout::error`]).
///
/// A box keeps its exact area, however thin. A name or a number that does not
/// fit its box is left out of the picture, and the check says which.
pub(crate) fn picture(model: &Model, key: &str, folded: &[ThingId], style: Style) -> (Scene, f64) {
    let areas = areas(model, key);
    let hidden = |thing: ThingId| {
        std::iter::successors(model.things[thing].parent, |&p| model.things[p].parent)
            .any(|at| folded.contains(&at))
    };
    // `fold` keeps the things that are not hidden, in order.
    let kept = |values: Vec<Option<f64>>| -> Vec<Option<f64>> {
        let kept = (0..model.things.len()).filter(|&thing| !hidden(thing));
        kept.map(|thing| values[thing]).collect()
    };
    let sums = kept(sums(model, &areas));
    let areas = kept(areas);
    let mut model = fold(model, folded);
    let items: Vec<nested::Item> = model
        .things
        .iter()
        .zip(&areas)
        .map(|(thing, area)| nested::Item {
            parent: thing.parent,
            weight: area.unwrap_or(0.0),
        })
        .collect();
    let layout = nested::layout(&items, &nested::Options::PIXELS);
    let inside = model
        .things
        .iter()
        .filter_map(|thing| {
            let holder = &model.things[thing.parent?].name;
            Some((thing.name.clone(), holder.clone()))
        })
        .collect();
    for (thing, sum) in model.things.iter_mut().zip(sums) {
        if let Some(sum) = sum {
            thing.facts.retain(|fact| fact.key != key);
            thing.facts.push(Fact {
                key: key.to_owned(),
                value: written(sum),
            });
        }
    }
    let placement = Placement {
        things: layout.rects,
        ..Placement::default()
    };
    let mut scene = scene::build(&model, &placement, style);
    fit(&mut scene, key, Unit::Px(style));
    scene.area = Some(Area {
        by: key.to_owned(),
        inside,
    });
    (scene, layout.error)
}

/// Leaves out each name that does not fit its box, and writes the number of a
/// thing under its name where both fit.
fn fit(scene: &mut Scene, key: &str, unit: Unit) {
    let mut boxes: Vec<Shape> = scene
        .shapes
        .iter()
        .filter(|s| matches!(s.role, Role::Thing | Role::Group))
        .cloned()
        .collect();
    // By name, so that each label finds its box without reading every box.
    sort::by(&mut boxes, |a, b| a.of.cmp(&b.of));
    let holds = |room: Rect, text: &str| {
        let size = unit.measure(text);
        size.width + 2.0 * SIDE <= room.width && size.height + 2.0 * EDGE <= room.height
    };
    let mut numbers = Vec::new();
    scene.shapes.retain_mut(|label| {
        if label.role != Role::Label {
            return true;
        }
        let found = boxes.binary_search_by(|shape| shape.of.cmp(&label.of));
        let Some(of) = found.ok().map(|at| &boxes[at]) else {
            return false;
        };
        let line = label.rect.height;
        if of.role == Role::Group {
            // The name is at the top-left corner, with this room on each side.
            let used = label.rect.x - of.rect.x + label.rect.width;
            return used + SIDE <= of.rect.width;
        }
        if !holds(of.rect, &label.text) {
            return false;
        }
        let number = of.facts.iter().find(|fact| fact.key == key);
        if let Some(number) = number.map(|fact| fact.value.trim()) {
            let mut two = of.rect;
            two.height -= line;
            if holds(two, number) {
                let mut under = label.clone();
                number.clone_into(&mut under.text);
                under.rect.width = unit.measure(number).width;
                under.rect.x = of.rect.x + (of.rect.width - under.rect.width) / 2.0;
                under.rect.y += line / 2.0;
                label.rect.y -= line / 2.0;
                numbers.push(under);
            }
        }
        true
    });
    scene.shapes.extend(numbers);
}
