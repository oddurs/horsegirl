//! The read-back: a picture as text, for an agent that cannot see it.
//!
//! [`describe`] reads a scene, as a backend does, so it states what the lens
//! drew and not what the file says. A link that the lens leaves out is not in
//! the text. The SVG backend writes the same text into the `desc` of the
//! document, so a picture carries its own read-back.

use crate::sort;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::diff::{Changes, Named};
use crate::format;
use crate::lens::weight;
use crate::overlap;
use crate::scene::{Area, Rect, Role, Scene, Shape, number};

/// A picture, counted and read back.
#[derive(Clone, Debug, PartialEq)]
pub struct Description {
    /// The things that hold nothing, the groups and the links that the
    /// picture draws. A thing counts once, though a lanes picture draws a
    /// box for each step that reaches it.
    pub things: usize,
    pub groups: usize,
    pub links: usize,
    /// The names along the longest chain of links, from its start to its end.
    /// Empty when the picture has no link.
    pub deepest: Vec<String>,
    /// The thing with the most links, and how many it has.
    pub busiest: Option<(String, usize)>,
    /// Each link whose two ends have different `owner` values.
    pub handoffs: Vec<Handoff>,
    /// The size of the picture in pixels, without the margin of a backend.
    pub width: f64,
    pub height: f64,
    /// How many collisions [`overlap::overlaps`] finds.
    pub overlaps: usize,
    /// How many points two links cross at, from [`overlap::crossings`].
    pub crossings: usize,
    /// What a picture of a story adds: `None` for a flow.
    pub story: Option<StoryRead>,
    /// What a rings picture adds: `None` for every other lens.
    pub rings: Option<RingsRead>,
    /// What a seams picture adds: `None` for every other lens.
    pub seams: Option<SeamsRead>,
    /// What a matrix picture adds: `None` for every other lens.
    pub matrix: Option<MatrixRead>,
    /// What changed between the two versions that the picture draws. `None`
    /// for a picture of one file.
    pub changes: Option<Changes>,
    /// What a weight picture adds: `None` for every other lens.
    pub weight: Option<WeightRead>,
}

/// A weight picture, read back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeightRead {
    /// The key of the fact whose number sets each area, such as `size`.
    pub by: String,
    /// The sum of the numbers of the boxes that no group holds.
    pub total: String,
    /// Each box, the largest first, and in the order of the scene among equal
    /// numbers.
    pub boxes: Vec<WeightBox>,
}

/// One box of a weight picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeightBox {
    pub name: String,
    /// The number of the box: what the thing states, or the sum of a group.
    pub value: String,
    /// The group that holds the box, or `None` at the top level.
    pub inside: Option<String>,
}

/// A matrix picture, read back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatrixRead {
    /// The names of the rows and columns, in the order of the grid.
    pub order: Vec<String>,
    /// Each marked cell, in the order of the scene: row (`from`) to column (`to`).
    pub marks: Vec<MatrixMark>,
    /// Each cell that a `-x` rule keeps empty, in the same form.
    pub rules: Vec<MatrixMark>,
}

/// One marked cell of a matrix picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatrixMark {
    pub from: String,
    pub to: String,
    /// The file states the link or the rule as a guess.
    pub guess: bool,
}

/// A seams picture, read back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeamsRead {
    /// The key of the fact that each box is a value of, such as `owner`.
    pub by: String,
    /// Each box: its value and the number of things it stands for, in sort
    /// order of the values.
    pub owners: Vec<(String, usize)>,
    /// Each line from one box to another, the most links first, and in sort
    /// order of the two values among equal lines.
    pub seams: Vec<Seam>,
}

/// The links from the things of one owner to the things of another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seam {
    pub from: String,
    pub to: String,
    pub links: usize,
}

/// A rings picture, read back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingsRead {
    /// The thing at the centre.
    pub focus: String,
    /// The names on each ring, from the centre out, each ring in sort order.
    /// Ring `n` holds the things `n` links from the focus, so the first ring
    /// holds the focus alone.
    pub hops: Vec<Vec<String>>,
}

/// A picture of a story, read back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryRead {
    /// The name of the story.
    pub name: String,
    /// The steps that the picture draws, replies included.
    pub steps: usize,
    /// The steps that answer an open call.
    pub replies: usize,
    /// The names of the head boxes, from left to right. Empty for lanes and
    /// for a storyline.
    pub columns: Vec<String>,
    /// The owner of each lane, from top to bottom. Empty for a sequence and
    /// for a storyline.
    pub lanes: Vec<String>,
    /// The names of the tracks of a storyline, from top to bottom at the
    /// left. Empty for a sequence and for lanes.
    pub tracks: Vec<String>,
}

/// A link from a thing of one owner to a thing of another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handoff {
    pub from: String,
    pub to: String,
    pub from_owner: String,
    pub to_owner: String,
    /// The number of the step that hands off, in a picture of a story.
    pub step: Option<usize>,
}

/// Reads `scene` back.
///
/// The deepest path is the longest chain of links with no thing on it twice.
/// A link that closes a loop with the links before it is left out of the
/// chains, as the flow lens turns it. A group stands for the things inside
/// it, so a link can close a loop through a group. Of two chains of one length, the first
/// in the sort order of their names wins. The busiest thing has the most
/// links, and a tie goes to the first name in sort order.
#[must_use]
pub fn describe(scene: &Scene) -> Description {
    let count = |role: Role| scene.shapes.iter().filter(|s| s.role == role).count();
    let is_matrix = (scene.shapes.iter()).any(|s| matches!(s.role, Role::Mark | Role::Rule))
        // A matrix of things with no link has names and guides only.
        || (!scene.shapes.is_empty()
            && (scene.shapes.iter())
                .filter(|s| s.role != Role::Guide)
                .all(|s| s.role == Role::Label && s.of.len() == 1));
    let drawn: Vec<(&str, &str, Option<usize>)> = scene
        .shapes
        .iter()
        .filter(|s| matches!(s.role, Role::Link | Role::Mark))
        .filter_map(|s| match s.of.as_slice() {
            [from, to] => Some((from.as_str(), to.as_str(), s.step.map(|step| step.number))),
            _ => None,
        })
        .collect();
    let links: Vec<(&str, &str)> = drawn.iter().map(|&(from, to, _)| (from, to)).collect();
    // A lanes picture puts a thing with no owner in a lane of its own, so a
    // step to it hands off too.
    let lanes = scene.shapes.iter().any(|s| s.role == Role::Lane);
    let carries_owner = |role: Role| {
        matches!(role, Role::Thing | Role::Group) || (is_matrix && role == Role::Label)
    };
    let none = crate::lens::no_value_lane(
        "owner",
        scene
            .shapes
            .iter()
            .filter(|s| carries_owner(s.role))
            .flat_map(|s| &s.facts)
            .filter(|fact| fact.key == "owner")
            .map(|fact| fact.value.as_str()),
    );
    let owner = |name: &str| {
        let shape = scene
            .shapes
            .iter()
            .find(|s| carries_owner(s.role) && s.of == [name]);
        let facts = shape.into_iter().flat_map(|s| &s.facts);
        let stated = facts
            .filter(|fact| fact.key == "owner")
            .map(|fact| fact.value.clone())
            .next();
        stated.or_else(|| lanes.then(|| none.clone()))
    };
    let handoffs = drawn
        .iter()
        .filter_map(|&(from, to, step)| match (owner(from), owner(to)) {
            (Some(from_owner), Some(to_owner)) if from_owner != to_owner => Some(Handoff {
                from: from.to_owned(),
                to: to.to_owned(),
                from_owner,
                to_owner,
                step,
            }),
            _ => None,
        })
        .collect();
    let matrix = is_matrix.then(|| matrix_read(scene));
    let things = if let Some(matrix) = &matrix {
        matrix.order.len()
    } else {
        // A lanes picture draws a box for each step, so a thing can have
        // several boxes. Each thing counts once.
        scene
            .shapes
            .iter()
            .filter(|s| matches!(s.role, Role::Thing | Role::Track))
            .map(|s| &s.of)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    };
    Description {
        things,
        groups: count(Role::Group),
        links: count(Role::Link) + count(Role::Mark),
        deepest: deepest(&links, &held(scene))
            .into_iter()
            .map(str::to_owned)
            .collect(),
        busiest: busiest(&links).map(|(name, n)| (name.to_owned(), n)),
        handoffs,
        width: scene.width,
        height: scene.height,
        overlaps: overlap::overlaps(scene).len(),
        crossings: overlap::crossings(scene),
        story: scene.story.as_ref().map(|name| story(scene, name)),
        rings: scene.focus.as_ref().map(|focus| RingsRead {
            focus: focus.clone(),
            hops: rings(&links, focus),
        }),
        seams: scene.by.as_ref().map(|key| seams(scene, key)),
        matrix,
        changes: scene.changes.clone(),
        weight: scene.area.as_ref().map(|area| weight(scene, area)),
    }
}

/// The boxes of a weight picture.
fn weight(scene: &Scene, area: &Area) -> WeightRead {
    let key = &area.by;
    let boxes = || (scene.shapes.iter()).filter(|s| matches!(s.role, Role::Thing | Role::Group));
    let number = |shape: &Shape| {
        let fact = shape.facts.iter().find(|fact| fact.key == *key);
        // The sum of a group can pass the largest number of one thing.
        fact.and_then(|fact| weight::digits(&fact.value))
            .unwrap_or(0.0)
    };
    let holders: BTreeMap<&str, &str> = (area.inside.iter())
        .map(|(part, group)| (part.as_str(), group.as_str()))
        .collect();
    let mut found: Vec<(f64, WeightBox)> = boxes()
        .map(|shape| {
            let value = number(shape);
            let read = WeightBox {
                name: shape.of.join(", "),
                value: weight::written(value),
                inside: (shape.of.first())
                    .and_then(|name| holders.get(name.as_str()))
                    .map(|&group| group.to_owned()),
            };
            (value, read)
        })
        .collect();
    sort::by(&mut found, |a, b| b.0.total_cmp(&a.0));
    let top = found.iter().filter(|(_, read)| read.inside.is_none());
    WeightRead {
        by: key.clone(),
        total: weight::written(top.map(|(value, _)| value).sum()),
        boxes: found.into_iter().map(|(_, read)| read).collect(),
    }
}

/// The `weight` field of [`Description::to_json`].
fn weight_json(weight: &WeightRead) -> String {
    let each: Vec<String> = (weight.boxes.iter())
        .map(|read| {
            let inside = read
                .inside
                .as_ref()
                .map_or_else(|| "null".to_owned(), |group| json_string(group));
            format!(
                "{{\"name\":{},\"value\":{},\"inside\":{inside}}}",
                json_string(&read.name),
                read.value
            )
        })
        .collect();
    format!(
        ",\"weight\":{{\"by\":{},\"total\":{},\"boxes\":[{}]}}",
        json_string(&weight.by),
        weight.total,
        each.join(",")
    )
}

/// The rows, columns and marks of a matrix picture. Each thing has a column
/// header and a row header in the order of the grid, so keeping the first
/// mention of each header name gives the grid order.
fn matrix_read(scene: &Scene) -> MatrixRead {
    let mut order: Vec<String> = Vec::new();
    let mut marks: Vec<MatrixMark> = Vec::new();
    let mut rules: Vec<MatrixMark> = Vec::new();
    for shape in &scene.shapes {
        match (shape.role, shape.of.as_slice()) {
            (Role::Label, [name]) if !order.contains(name) => {
                order.push(name.clone());
            }
            (role @ (Role::Mark | Role::Rule), [from, to]) => {
                let cells = if role == Role::Mark {
                    &mut marks
                } else {
                    &mut rules
                };
                cells.push(MatrixMark {
                    from: from.clone(),
                    to: to.clone(),
                    guess: shape.guess,
                });
            }
            _ => {}
        }
    }
    MatrixRead {
        order,
        marks,
        rules,
    }
}

/// The whole number of the fact `key` of a seams shape. The seams lens
/// writes a count on each box and line; a scene built by hand may have
/// none, and reads as 0.
fn count(shape: &Shape, key: &str) -> usize {
    let fact = shape.facts.iter().find(|fact| fact.key == key);
    fact.and_then(|fact| fact.value.parse().ok()).unwrap_or(0)
}

/// The boxes and the lines of a seams picture, each with the count of the
/// things or the links that it stands for.
///
/// Each list is sorted by insertion: a picture has few boxes, and a slice
/// sort of a new type adds kilobytes to the WebAssembly package.
fn seams(scene: &Scene, key: &str) -> SeamsRead {
    let mut owners: Vec<(String, usize)> = Vec::new();
    let mut seams: Vec<Seam> = Vec::new();
    for shape in &scene.shapes {
        match (shape.role, shape.of.as_slice()) {
            (Role::Thing, [name]) => {
                let at = owners.iter().position(|(other, _)| other > name);
                let things = count(shape, crate::lens::THINGS);
                owners.insert(at.unwrap_or(owners.len()), (name.clone(), things));
            }
            (Role::Link, [from, to]) => {
                let links = count(shape, crate::lens::LINKS);
                let after = |seam: &Seam| {
                    (std::cmp::Reverse(seam.links), &seam.from, &seam.to)
                        > (std::cmp::Reverse(links), from, to)
                };
                let at = seams.iter().position(after).unwrap_or(seams.len());
                let seam = Seam {
                    from: from.clone(),
                    to: to.clone(),
                    links,
                };
                seams.insert(at, seam);
            }
            _ => {}
        }
    }
    SeamsRead {
        by: key.to_owned(),
        owners,
        seams,
    }
}

/// The names of each ring around `focus`: the hops along `links`, in either
/// direction, as the rings lens counts them. The lens draws each link between
/// the things that it reaches, so the drawn links give the same hops.
fn rings(links: &[(&str, &str)], focus: &str) -> Vec<Vec<String>> {
    let mut seen: BTreeSet<&str> = BTreeSet::from([focus]);
    let mut rings: Vec<BTreeSet<&str>> = vec![BTreeSet::from([focus])];
    while let Some(ring) = rings.last() {
        let mut next = BTreeSet::new();
        for &(from, to) in links {
            for (here, there) in [(from, to), (to, from)] {
                if ring.contains(here) && seen.insert(there) {
                    next.insert(there);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        rings.push(next);
    }
    rings
        .into_iter()
        .map(|ring| ring.into_iter().map(str::to_owned).collect())
        .collect()
}

/// The story that `scene` draws: its steps, its replies, and its columns,
/// its lanes or its tracks.
fn story(scene: &Scene, name: &str) -> StoryRead {
    let mut tracks: Vec<&crate::scene::Shape> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Track)
        .collect();
    sort::by(&mut tracks, |a, b| {
        let top = |s: &crate::scene::Shape| s.points.first().map_or(0.0, |p| p.y);
        top(a).total_cmp(&top(b))
    });
    // A storyline draws no link for a step from a thing to itself, so its
    // steps are counted by their labels. Every other story picture draws a
    // link for each step.
    let each = if tracks.is_empty() {
        Role::Link
    } else {
        Role::Label
    };
    let steps = scene
        .shapes
        .iter()
        .filter(|s| s.role == each)
        .filter_map(|s| s.step);
    let (steps, replies) = steps.fold((0, 0), |(n, r), step| (n + 1, r + usize::from(step.reply)));
    let mut heads: Vec<&crate::scene::Shape> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Thing)
        .collect();
    sort::by(&mut heads, |a, b| a.rect.x.total_cmp(&b.rect.x));
    let lanes: Vec<String> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Lane)
        .filter_map(|s| s.of.first().cloned())
        .collect();
    // A lanes picture draws a box for each step, so its boxes are no columns.
    let columns = if lanes.is_empty() {
        heads.iter().filter_map(|s| s.of.first().cloned()).collect()
    } else {
        Vec::new()
    };
    StoryRead {
        name: name.to_owned(),
        steps,
        replies,
        columns,
        lanes,
        tracks: tracks
            .iter()
            .filter_map(|s| s.of.first().cloned())
            .collect(),
    }
}

/// The things inside each group of `scene`, at any depth. A group draws
/// round the things it holds, so the boxes tell which those are.
fn held(scene: &Scene) -> BTreeMap<&str, Vec<&str>> {
    let inside = |a: &Rect, b: &Rect| {
        a.x >= b.x
            && a.y >= b.y
            && a.x + a.width <= b.x + b.width
            && a.y + a.height <= b.y + b.height
    };
    let mut held = BTreeMap::new();
    for group in scene.shapes.iter().filter(|s| s.role == Role::Group) {
        let things: Vec<&str> = scene
            .shapes
            .iter()
            .filter(|s| s.role == Role::Thing && inside(&s.rect, &group.rect))
            .filter_map(|s| s.of.first().map(String::as_str))
            .collect();
        if let (Some(name), false) = (group.of.first(), things.is_empty()) {
            held.insert(name.as_str(), things);
        }
    }
    held
}

/// The longest chain of `links`, as the names along it. `held` gives the
/// things inside each group.
///
/// The links turn as `layout::orient` turns them: each end stands for the
/// things it holds, and a link turns when a thing of its second end reaches
/// a thing of its first end. A turned link is left out of the chains.
fn deepest<'a>(
    links: &[(&'a str, &'a str)],
    held: &BTreeMap<&'a str, Vec<&'a str>>,
) -> Vec<&'a str> {
    // The names in sort order, so a lower index is a name first in order.
    let names: Vec<&str> = links
        .iter()
        .flat_map(|&(from, to)| [from, to])
        .chain(held.values().flatten().copied())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let index = |name: &str| names.binary_search(&name).expect("every name is listed");
    let ends = |name: &str| {
        held.get(name).map_or_else(
            || vec![index(name)],
            |things| things.iter().map(|&thing| index(thing)).collect(),
        )
    };
    // `between` holds the links between things, turned ones included, as the
    // layout ranks them. `onward` holds the kept links between names.
    let mut between: Vec<Vec<usize>> = vec![Vec::new(); names.len()];
    let mut onward: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); names.len()];
    for &(from, to) in links {
        let (first, second) = (ends(from), ends(to));
        if first == second {
            continue;
        }
        let back = second
            .iter()
            .any(|&b| first.iter().any(|&a| reaches(&between, b, a)));
        let (first, second) = if back {
            (second, first)
        } else {
            (first, second)
        };
        for &a in &first {
            for &b in &second {
                if !reaches(&between, b, a) {
                    between[a].push(b);
                }
            }
        }
        if !back {
            onward[index(from)].insert(index(to));
        }
    }
    let order = topological(&onward);
    // For each name, the number of links in the longest chain from it and the
    // next name on that chain. Two tails of one length start with different
    // names, so the first name in sort order decides the tie.
    let mut length = vec![0_usize; names.len()];
    let mut next: Vec<Option<usize>> = vec![None; names.len()];
    for &name in order.iter().rev() {
        for &to in &onward[name] {
            if next[name].is_none() || length[to] + 1 > length[name] {
                length[name] = length[to] + 1;
                next[name] = Some(to);
            }
        }
    }
    let start = (0..names.len()).filter(|&name| next[name].is_some()).fold(
        None,
        |best: Option<usize>, name| match best {
            Some(best) if length[best] >= length[name] => Some(best),
            _ => Some(name),
        },
    );
    std::iter::successors(start, |&name| next[name])
        .map(|name| names[name])
        .collect()
}

/// The names in an order where each link leads to a later name. The kept
/// links hold no loop, so the order holds every name.
fn topological(onward: &[BTreeSet<usize>]) -> Vec<usize> {
    let mut into = vec![0_usize; onward.len()];
    for &to in onward.iter().flatten() {
        into[to] += 1;
    }
    let mut open: Vec<usize> = (0..onward.len()).filter(|&name| into[name] == 0).collect();
    let mut order = Vec::with_capacity(onward.len());
    while let Some(name) = open.pop() {
        order.push(name);
        for &to in &onward[name] {
            into[to] -= 1;
            if into[to] == 0 {
                open.push(to);
            }
        }
    }
    order
}

/// A chain of links in `between` leads from `from` to `to`.
fn reaches(between: &[Vec<usize>], from: usize, to: usize) -> bool {
    let mut seen = BTreeSet::new();
    let mut open = vec![from];
    while let Some(name) = open.pop() {
        if name == to {
            return true;
        }
        if seen.insert(name) {
            open.extend(&between[name]);
        }
    }
    false
}

/// The name with the most links, and how many. A link from a thing to itself
/// counts once.
fn busiest<'a>(links: &[(&'a str, &'a str)]) -> Option<(&'a str, usize)> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for &(from, to) in links {
        *counts.entry(from).or_default() += 1;
        if to != from {
            *counts.entry(to).or_default() += 1;
        }
    }
    // The map is in sort order, and only a higher count replaces the first.
    let mut found: Option<(&str, usize)> = None;
    for (name, n) in counts {
        if found.is_none_or(|(_, most)| n > most) {
            found = Some((name, n));
        }
    }
    found
}

/// A name as a file writes it: in quotes when a bare name would read as
/// something else, so a name such as `Hub, main` stays one name in the text.
pub(crate) fn written(name: &str) -> String {
    if format::bare(name) {
        name.to_owned()
    } else {
        format!("\"{name}\"")
    }
}

fn noun(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// What a picture of two versions adds: a line for what the later version
/// adds, one for what it removes, and one for each other kind of change that
/// there is.
fn changes_text(out: &mut String, changes: &Changes) {
    let list = |named: &Named| -> String {
        let things = named.things.iter().map(|name| written(name));
        let links =
            (named.links.iter()).map(|(from, to)| format!("{} -> {}", written(from), written(to)));
        let all: Vec<String> = things.chain(links).collect();
        if all.is_empty() {
            "nothing".to_owned()
        } else {
            all.join(", ")
        }
    };
    let mut lines = vec![
        format!("Added: {}.", list(&changes.added)),
        format!("Removed: {}.", list(&changes.removed)),
    ];
    if !changes.changed.is_empty() {
        lines.push(format!("Changed: {}.", list(&changes.changed)));
    }
    if !changes.stories.is_empty() {
        let names: Vec<String> = changes.stories.iter().map(|name| written(name)).collect();
        lines.push(format!("Changed stories: {}.", names.join(", ")));
    }
    // The text has no line break at its end.
    out.push('\n');
    out.push_str(&lines.join("\n"));
}

impl Description {
    /// The read-back as lines of text, with no newline after the last. Each
    /// name is written as a file writes it.
    ///
    /// A picture of a story reads as its story: the steps, the things in
    /// column order and the replies, in place of the paths and the handoffs
    /// of a flow.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = self.picture_text();
        if let Some(changes) = &self.changes {
            changes_text(&mut out, changes);
        }
        out
    }

    fn picture_text(&self) -> String {
        if let Some(story) = &self.story {
            return self.story_text(story);
        }
        if let Some(rings) = &self.rings {
            return self.rings_text(rings);
        }
        if let Some(seams) = &self.seams {
            return self.seams_text(seams);
        }
        if let Some(matrix) = &self.matrix {
            return self.matrix_text(matrix);
        }
        if let Some(weight) = &self.weight {
            return self.weight_text(weight);
        }
        let mut out = format!(
            "{}, {} and {}.\n",
            noun(self.things, "thing", "things"),
            noun(self.groups, "group", "groups"),
            noun(self.links, "link", "links"),
        );
        let write = |out: &mut String, line: String| {
            out.push_str(&line);
            out.push('\n');
        };
        if self.deepest.is_empty() {
            write(&mut out, "Deepest path: none.".to_owned());
        } else {
            let length = noun(self.deepest.len() - 1, "link", "links");
            let names: Vec<String> = self.deepest.iter().map(|n| written(n)).collect();
            write(
                &mut out,
                format!("Deepest path: {}, {length}.", names.join(" -> ")),
            );
        }
        match &self.busiest {
            None => write(&mut out, "Busiest thing: none.".to_owned()),
            Some((name, n)) => write(
                &mut out,
                format!(
                    "Busiest thing: {}, {}.",
                    written(name),
                    noun(*n, "link", "links")
                ),
            ),
        }
        self.handoffs_text(&mut out);
        self.size_text(&mut out);
        out
    }

    /// The handoffs of a flow or of rings on one line.
    fn handoffs_text(&self, out: &mut String) {
        let handoffs = noun(self.handoffs.len(), "handoff", "handoffs");
        if self.handoffs.is_empty() {
            writeln!(out, "{handoffs}.").expect("a String takes any write");
        } else {
            let each: Vec<String> = self
                .handoffs
                .iter()
                .map(|h| {
                    format!(
                        "{} -> {} ({} to {})",
                        written(&h.from),
                        written(&h.to),
                        written(&h.from_owner),
                        written(&h.to_owner)
                    )
                })
                .collect();
            writeln!(out, "{handoffs}: {}.", each.join(", ")).expect("a String takes any write");
        }
    }

    /// A rings picture: the focus, then the things of each ring, nearest
    /// first, and the handoffs between owners.
    fn rings_text(&self, rings: &RingsRead) -> String {
        let far = rings.hops.len().saturating_sub(1);
        let mut out = format!(
            "Rings from {}: {} within {}, {}.\n",
            written(&rings.focus),
            noun(self.things, "thing", "things"),
            noun(far, "hop", "hops"),
            noun(self.links, "link", "links"),
        );
        for (n, ring) in rings.hops.iter().enumerate().skip(1) {
            let names: Vec<String> = ring.iter().map(|name| written(name)).collect();
            writeln!(out, "{}: {}.", noun(n, "hop", "hops"), names.join(", "))
                .expect("a String takes any write");
        }
        self.handoffs_text(&mut out);
        self.size_text(&mut out);
        out
    }

    /// A seams picture: each owner with the things it owns, then each seam
    /// with its links, the most first.
    fn seams_text(&self, seams: &SeamsRead) -> String {
        let crossing: usize = seams.seams.iter().map(|seam| seam.links).sum();
        let mut out = format!(
            "Seams by {}: {}, {}, {}.\n",
            written(&seams.by),
            noun(seams.owners.len(), "box", "boxes"),
            noun(seams.seams.len(), "seam", "seams"),
            noun(crossing, "crossing link", "crossing links"),
        );
        let owners: Vec<String> = seams
            .owners
            .iter()
            .map(|(name, n)| format!("{} ({})", written(name), noun(*n, "thing", "things")))
            .collect();
        writeln!(out, "Boxes: {}.", owners.join(", ")).expect("a String takes any write");
        let each: Vec<String> = seams
            .seams
            .iter()
            .map(|seam| {
                format!(
                    "{} -> {} ({})",
                    written(&seam.from),
                    written(&seam.to),
                    noun(seam.links, "link", "links")
                )
            })
            .collect();
        if each.is_empty() {
            writeln!(out, "Seams: none.").expect("a String takes any write");
        } else {
            writeln!(out, "Seams: {}.", each.join(", ")).expect("a String takes any write");
        }
        self.size_text(&mut out);
        out
    }

    /// A matrix picture: the things in row and column order, then each marked
    /// cell, then each cell that a rule keeps empty.
    fn matrix_text(&self, matrix: &MatrixRead) -> String {
        let things = noun(matrix.order.len(), "thing", "things");
        let marks = noun(matrix.marks.len(), "mark", "marks");
        let mut out = if matrix.rules.is_empty() {
            format!("Matrix: {things} and {marks}.\n")
        } else {
            let rules = noun(matrix.rules.len(), "rule", "rules");
            format!("Matrix: {things}, {marks} and {rules}.\n")
        };
        let cells = |cells: &[MatrixMark], arrow: &str| {
            let each: Vec<String> = (cells.iter())
                .map(|cell| {
                    let guess = if cell.guess { " ?" } else { "" };
                    let (from, to) = (written(&cell.from), written(&cell.to));
                    format!("{from} {arrow} {to}{guess}")
                })
                .collect();
            each.join(", ")
        };
        if !matrix.order.is_empty() {
            let names: Vec<String> = matrix.order.iter().map(|name| written(name)).collect();
            writeln!(out, "Order: {}.", names.join(", ")).expect("a String takes any write");
        }
        if matrix.marks.is_empty() {
            writeln!(out, "Marks: none.").expect("a String takes any write");
        } else {
            writeln!(out, "Marks: {}.", cells(&matrix.marks, "->"))
                .expect("a String takes any write");
        }
        if !matrix.rules.is_empty() {
            writeln!(out, "Rules: {}.", cells(&matrix.rules, "-x"))
                .expect("a String takes any write");
        }
        self.size_text(&mut out);
        out
    }

    /// A weight picture: the boxes that no group holds, then the parts of
    /// each group, the largest first, each with its part of the total.
    fn weight_text(&self, weight: &WeightRead) -> String {
        // A picture of two versions draws what was removed too, so its boxes
        // and its total hold it.
        let removed = |name: &str| {
            let changes = self.changes.as_ref();
            changes.is_some_and(|c| c.removed.things.iter().any(|thing| thing == name))
        };
        let gone = weight.boxes.iter().any(|read| removed(&read.name));
        let total = weight::digits(&weight.total).unwrap_or(0.0);
        let each = |group: Option<&str>| {
            let parts: Vec<String> = (weight.boxes.iter())
                .filter(|read| read.inside.as_deref() == group)
                .map(|read| {
                    let value = weight::digits(&read.value).unwrap_or(0.0);
                    let percent = (value / total * 100.0).round();
                    let percent = if percent >= 1.0 {
                        format!("{}%", number(percent))
                    } else {
                        "under 1%".to_owned()
                    };
                    let mark = if removed(&read.name) { ", removed" } else { "" };
                    format!("{} {} ({percent}{mark})", written(&read.name), read.value)
                })
                .collect();
            parts.join(", ")
        };
        let mut out = format!(
            "Weight by {}: {} in {}, total {}{}.\n",
            written(&weight.by),
            noun(self.things, "thing", "things"),
            noun(self.groups, "group", "groups"),
            weight.total,
            if gone { " with what was removed" } else { "" },
        );
        if !weight.boxes.is_empty() {
            writeln!(out, "Largest first: {}.", each(None)).expect("a String takes any write");
        }
        for group in &weight.boxes {
            let parts = each(Some(&group.name));
            if !parts.is_empty() {
                writeln!(out, "In {}: {parts}.", written(&group.name))
                    .expect("a String takes any write");
            }
        }
        self.size_text(&mut out);
        out
    }

    fn story_text(&self, story: &StoryRead) -> String {
        if !story.lanes.is_empty() {
            return self.lanes_text(story);
        }
        if !story.tracks.is_empty() {
            return self.storyline_text(story);
        }
        let columns: Vec<String> = story.columns.iter().map(|n| written(n)).collect();
        let mut out = format!(
            "Sequence of {}: {} between {}.\n",
            written(&story.name),
            noun(story.steps, "step", "steps"),
            noun(story.columns.len(), "thing", "things"),
        );
        // A story with no step has no column, and the check gives E0301 or
        // E0304 for it, so the read-back leaves the line out.
        if !columns.is_empty() {
            writeln!(out, "Columns: {}.", columns.join(", ")).expect("a String takes any write");
        }
        // Each reply closes one call, and the pair is one bar.
        writeln!(
            out,
            "{} and {}.",
            noun(story.replies, "reply", "replies"),
            noun(story.replies, "activation bar", "activation bars")
        )
        .expect("a String takes any write");
        self.size_text(&mut out);
        out
    }

    /// A storyline picture: the steps, then the tracks in the order that
    /// they start in.
    fn storyline_text(&self, story: &StoryRead) -> String {
        let tracks: Vec<String> = story.tracks.iter().map(|n| written(n)).collect();
        let mut out = format!(
            "Storyline of {}: {} between {}.\n",
            written(&story.name),
            noun(story.steps, "step", "steps"),
            noun(story.tracks.len(), "thing", "things"),
        );
        writeln!(out, "Tracks: {}.", tracks.join(", ")).expect("a String takes any write");
        self.size_text(&mut out);
        out
    }

    /// A lanes picture: the steps, the owners and the handoffs between them,
    /// each with the number of its step, so a reader finds it in the picture.
    fn lanes_text(&self, story: &StoryRead) -> String {
        let lanes: Vec<String> = story.lanes.iter().map(|n| written(n)).collect();
        let mut out = format!(
            "Lanes of {}: {} across {}. {}.\n",
            written(&story.name),
            noun(story.steps, "step", "steps"),
            noun(story.lanes.len(), "owner", "owners"),
            noun(self.handoffs.len(), "handoff", "handoffs"),
        );
        writeln!(out, "Lanes: {}.", lanes.join(", ")).expect("a String takes any write");
        if !self.handoffs.is_empty() {
            let each: Vec<String> = self
                .handoffs
                .iter()
                .map(|h| {
                    let number = h.step.map_or_else(String::new, |n| format!("{n}. "));
                    format!(
                        "{number}{} -> {} ({} to {})",
                        written(&h.from),
                        written(&h.to),
                        written(&h.from_owner),
                        written(&h.to_owner)
                    )
                })
                .collect();
            writeln!(out, "Handoffs: {}.", each.join(", ")).expect("a String takes any write");
        }
        self.size_text(&mut out);
        out
    }

    /// The last two lines of each read-back: the size and the collisions.
    fn size_text(&self, out: &mut String) {
        writeln!(
            out,
            "Drawn size: {} by {} pixels.",
            number(self.width),
            number(self.height)
        )
        .expect("a String takes any write");
        write!(
            out,
            "{} and {}.",
            noun(self.overlaps, "overlap", "overlaps"),
            noun(self.crossings, "crossing", "crossings"),
        )
        .expect("a String takes any write");
    }

    /// The read-back as one JSON object on one line. The fields come in a
    /// fixed order, so the bytes are the same on every machine.
    #[must_use]
    pub fn to_json(&self) -> String {
        let strings = |names: &[String]| {
            let quoted: Vec<String> = names.iter().map(|n| json_string(n)).collect();
            format!("[{}]", quoted.join(","))
        };
        let busiest = self.busiest.as_ref().map_or_else(
            || "null".to_owned(),
            |(name, n)| format!("{{\"name\":{},\"links\":{n}}}", json_string(name)),
        );
        let handoffs: Vec<String> = self
            .handoffs
            .iter()
            .map(|h| {
                // A flow has no step, so its JSON keeps the fields it had.
                let step = h
                    .step
                    .map_or_else(String::new, |n| format!(",\"step\":{n}"));
                format!(
                    "{{\"from\":{},\"to\":{},\"from_owner\":{},\"to_owner\":{}{step}}}",
                    json_string(&h.from),
                    json_string(&h.to),
                    json_string(&h.from_owner),
                    json_string(&h.to_owner)
                )
            })
            .collect();
        // A flow keeps the fields it had before stories.
        let story = self.story.as_ref().map_or_else(String::new, |story| {
            // A sequence keeps the fields it had before lanes.
            let list = |key: &str, names: &[String]| {
                if names.is_empty() {
                    String::new()
                } else {
                    format!(",\"{key}\":{}", strings(names))
                }
            };
            let lanes = list("lanes", &story.lanes) + &list("tracks", &story.tracks);
            format!(
                ",\"story\":{{\"name\":{},\"steps\":{},\"replies\":{},\"columns\":{}{lanes}}}",
                json_string(&story.name),
                story.steps,
                story.replies,
                strings(&story.columns)
            )
        });
        // Every other lens keeps the fields it had before rings.
        let rings = self.rings.as_ref().map_or_else(String::new, |rings| {
            let hops: Vec<String> = rings.hops.iter().map(|ring| strings(ring)).collect();
            format!(
                ",\"rings\":{{\"focus\":{},\"hops\":[{}]}}",
                json_string(&rings.focus),
                hops.join(",")
            )
        });
        // Every other lens keeps the fields it had before seams.
        let seams = self.seams.as_ref().map_or_else(String::new, |seams| {
            let owners: Vec<String> = seams
                .owners
                .iter()
                .map(|(name, n)| format!("{{\"name\":{},\"things\":{n}}}", json_string(name)))
                .collect();
            let each: Vec<String> = seams
                .seams
                .iter()
                .map(|seam| {
                    format!(
                        "{{\"from\":{},\"to\":{},\"links\":{}}}",
                        json_string(&seam.from),
                        json_string(&seam.to),
                        seam.links
                    )
                })
                .collect();
            format!(
                ",\"seams\":{{\"by\":{},\"owners\":[{}],\"seams\":[{}]}}",
                json_string(&seams.by),
                owners.join(","),
                each.join(",")
            )
        });
        // Every other lens keeps the fields it had before matrix.
        let matrix = self
            .matrix
            .as_ref()
            .map_or_else(String::new, |matrix| matrix_json(matrix, strings));
        // A picture of one file keeps the fields it had before diff.
        let changes = (self.changes.as_ref())
            .map_or_else(String::new, |changes| changes_json(changes, strings));
        let weight = self.weight.as_ref().map_or_else(String::new, weight_json);
        format!(
            "{{\"things\":{},\"groups\":{},\"links\":{},\"deepest_path\":{},\"busiest\":{busiest},\
             \"handoffs\":[{}],\"width\":{},\"height\":{},\"overlaps\":{},\"crossings\":{}{story}{rings}{seams}{matrix}{changes}{weight}}}",
            self.things,
            self.groups,
            self.links,
            strings(&self.deepest),
            handoffs.join(","),
            number(self.width),
            number(self.height),
            self.overlaps,
            self.crossings,
        )
    }
}

fn changes_json(changes: &Changes, strings: impl Fn(&[String]) -> String) -> String {
    let named = |named: &Named| {
        let links: Vec<String> = (named.links.iter())
            .map(|(from, to)| {
                let (from, to) = (json_string(from), json_string(to));
                format!("{{\"from\":{from},\"to\":{to}}}")
            })
            .collect();
        let things = strings(&named.things);
        format!("{{\"things\":{things},\"links\":[{}]}}", links.join(","))
    };
    format!(
        ",\"changes\":{{\"added\":{},\"removed\":{},\"changed\":{},\"stories\":{}}}",
        named(&changes.added),
        named(&changes.removed),
        named(&changes.changed),
        strings(&changes.stories)
    )
}

/// The `matrix` field of [`Description::to_json`].
fn matrix_json(matrix: &MatrixRead, strings: impl Fn(&[String]) -> String) -> String {
    let cells = |cells: &[MatrixMark]| {
        let each: Vec<String> = (cells.iter())
            .map(|cell| {
                format!(
                    "{{\"from\":{},\"to\":{},\"guess\":{}}}",
                    json_string(&cell.from),
                    json_string(&cell.to),
                    cell.guess
                )
            })
            .collect();
        each.join(",")
    };
    format!(
        ",\"matrix\":{{\"order\":{},\"marks\":[{}],\"rules\":[{}]}}",
        strings(&matrix.order),
        cells(&matrix.marks),
        cells(&matrix.rules)
    )
}

/// A JSON string.
fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                write!(out, "\\u{:04x}", u32::from(c)).expect("a String takes any write");
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{busiest, deepest};

    fn chain<'a>(links: &[(&'a str, &'a str)]) -> Vec<&'a str> {
        deepest(links, &BTreeMap::new())
    }

    #[test]
    fn the_deepest_path_is_the_longest_chain_and_the_first_in_sort_order() {
        let links = [("a", "b"), ("b", "c"), ("x", "y"), ("y", "z")];
        assert_eq!(chain(&links), ["a", "b", "c"]);
        assert_eq!(chain(&[("a", "b"), ("b", "c"), ("c", "d")]).len(), 4);
        assert_eq!(chain(&[]), [] as [&str; 0]);
    }

    #[test]
    fn a_link_that_closes_a_loop_is_left_out_of_the_chains() {
        assert_eq!(
            chain(&[("a", "b"), ("b", "c"), ("c", "a")]),
            ["a", "b", "c"]
        );
        assert_eq!(chain(&[("a", "a")]), Vec::<&str>::new());
    }

    #[test]
    fn a_link_that_closes_a_loop_through_a_group_is_left_out_of_the_chains() {
        let held = BTreeMap::from([("g", vec!["a", "b"])]);
        let links = [("a", "c"), ("c", "g"), ("g", "d")];
        assert_eq!(deepest(&links, &held), ["a", "c"]);
    }

    #[test]
    fn a_long_chain_is_read_without_a_deep_walk() {
        let names: Vec<String> = (0..100_000).map(|n| format!("n{n:06}")).collect();
        let links: Vec<(&str, &str)> = names
            .windows(2)
            .map(|pair| (pair[0].as_str(), pair[1].as_str()))
            .collect();
        let found = chain(&links);
        assert_eq!(found.len(), names.len());
        assert_eq!(found.first(), Some(&"n000000"));
        assert_eq!(found.last(), Some(&"n099999"));
    }

    #[test]
    fn a_tie_for_the_busiest_thing_goes_to_the_first_name() {
        assert_eq!(busiest(&[("b", "a"), ("c", "d")]), Some(("a", 1)));
        assert_eq!(busiest(&[("b", "a"), ("b", "c")]), Some(("b", 2)));
        assert_eq!(busiest(&[("a", "a")]), Some(("a", 1)));
        assert_eq!(busiest(&[]), None);
    }
}
