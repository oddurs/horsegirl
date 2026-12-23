//! The overlap detector: what collides in a scene.
//!
//! A picture is wrong when one shape covers another. The detector reads a
//! scene, as a backend does, and reports each pair of shapes that collide.
//! It knows no layout, so it holds every lens and every solver to one rule.
//!
//! A lane is a box behind the things of its owner. A link that passes through
//! a lane is no collision: a handoff between two lanes that are not
//! neighbours must cross the lanes between them. A lifeline is held to the
//! boxes of things as a link is. An activation bar sits on its lifeline, so
//! no link is held to it. A label of a step is held to every lifeline and
//! every bar. The mark of a link in a grid is held to every rule of the box
//! of a thing.
//!
//! A guide of a grid is behind every shape and states nothing, so a mark or a
//! name on a guide is no collision, and the detector does not read guides.
//! The grid solver keeps its guides clear of both all the same.
//!
//! A track is the line of a thing across a storyline. Two tracks can cross,
//! as two lines of a storyline do when the order of the things changes. No
//! label touches a track: a step label sits above its track, and the name
//! of a thing sits left of the start of its track. The label of a step from
//! a thing to itself has no link of its own, so it is on its link when it
//! is on the track of its thing.

use std::collections::BTreeMap;

use crate::scene::{LABEL_CUT, Point, Rect, Role, Scene, Shape};

/// Two shapes collide when they share more than this many pixels. A path
/// ends on the border of a box, and a sum of sizes can lose its last bits, so
/// a border is not a collision.
const SLACK: f64 = 0.01;

/// How two shapes collide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Two boxes overlap, and neither is a group that holds the other. A lane
    /// is a box too: it holds the things in it, and two lanes overlap when
    /// they share room. The mark of a link in a grid is a box too.
    Boxes,
    /// A link crosses the box of a thing or a mark, or a lifeline crosses
    /// the box of another thing.
    LinkOnThing,
    /// A link crosses a group that holds neither of its ends.
    LinkThroughGroup,
    /// A link crosses the border of a group that holds one of its ends more
    /// than once, or leaves a group that holds both of its ends.
    LinkOnGroup,
    /// Two links lie on each other, so that the picture shows a link that the
    /// file does not state, or one line for two links. Two links with one end
    /// in common can share the line at that end, but two links between the
    /// same two things cannot: `a -> b` and `b -> a` on one line read as one
    /// link.
    Links,
    /// A label overlaps the box of a thing or a mark that it does not name.
    LabelOnThing,
    /// A label lies across the border of a group. A label inside a group is
    /// no collision, and the name of a group is not held to its own border.
    LabelOnGroup,
    /// The label of a link is not on its link. A flow label is on its link
    /// when its centre is. The label of a step is on its link when its box,
    /// grown by [`LABEL_CUT`] on each side, meets the link: a sequence puts a
    /// label above its arrow and a loop label beside its loop, that far
    /// from the line.
    LabelOffLink,
    /// Two labels overlap.
    Labels,
    /// A link crosses the label of another link. A part of the link that
    /// lies on the link of the label is not across it: that is
    /// [`Kind::LabelOnSharedLine`].
    LinkOnLabel,
    /// The label of a link sits on a part of the line that another link uses
    /// too, such as the line that two links from one thing leave on. A reader
    /// cannot tell which of the two links the label names.
    LabelOnSharedLine,
    /// The label of a step lies across a lifeline, or shares room with an
    /// activation bar. A label whose box only touches a lifeline is no
    /// collision, as a border is not.
    LabelOnLifeline,
    /// A label touches a track. A label that only touches it is a
    /// collision too, unlike a border.
    LabelOnTrack,
}

/// One collision in a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Overlap {
    pub kind: Kind,
    /// The index in [`Scene::shapes`] of each of the two shapes. For
    /// [`Kind::LabelOffLink`] they are the label and its link, and a label
    /// with no link is there twice.
    pub shapes: [usize; 2],
}

impl Overlap {
    /// The collision in words, with the names of both shapes.
    #[must_use]
    pub fn describe(&self, scene: &Scene) -> String {
        let name = |index: usize| {
            let shape = &scene.shapes[index];
            format!("{} `{}`", shape.role.as_str(), shape.of.join(" -> "))
        };
        let [first, second] = self.shapes.map(name);
        match self.kind {
            Kind::Boxes => format!("{first} overlaps {second}"),
            Kind::LinkOnThing | Kind::LinkOnLabel => format!("{first} crosses {second}"),
            Kind::LinkThroughGroup => format!("{first} passes through {second}"),
            Kind::LinkOnGroup => format!("{first} crosses the border of {second} too often"),
            Kind::Links => format!("{first} lies on {second}"),
            Kind::LabelOnThing | Kind::Labels => format!("{first} covers {second}"),
            Kind::LabelOnGroup => format!("{first} lies across the border of {second}"),
            Kind::LabelOffLink => format!("{first} is not on {second}"),
            Kind::LabelOnSharedLine => format!("{first} sits on a line that {second} uses too"),
            Kind::LabelOnLifeline => format!("{first} lies across {second}"),
            Kind::LabelOnTrack => format!("{first} touches {second}"),
        }
    }
}

/// Every collision in `scene`, in the order of [`Kind`] and then of the
/// shapes.
#[must_use]
pub fn overlaps(scene: &Scene) -> Vec<Overlap> {
    let of_role = |role: Role| {
        let shapes = scene.shapes.iter().enumerate();
        shapes.filter(move |(_, shape)| shape.role == role)
    };
    let cells = || of_role(Role::Mark).chain(of_role(Role::Rule));
    let boxes: Vec<(usize, &Shape)> = of_role(Role::Group)
        .chain(of_role(Role::Thing))
        .chain(of_role(Role::Lane))
        .chain(cells())
        .collect();
    let things: Vec<(usize, &Shape)> = of_role(Role::Thing).chain(cells()).collect();
    let links: Vec<(usize, &Shape)> = of_role(Role::Link).collect();
    let strokes: Vec<(usize, &Shape)> = (scene.shapes.iter().enumerate())
        .filter(|(_, shape)| matches!(shape.role, Role::Link | Role::Lifeline))
        .collect();
    let labels: Vec<(usize, &Shape)> = of_role(Role::Label).collect();
    let tracks: Vec<(usize, &Shape)> = of_role(Role::Track).collect();

    let mut found = Vec::new();
    let mut report = |kind: Kind, first: usize, second: usize| {
        found.push(Overlap {
            kind,
            shapes: [first, second],
        });
    };
    for (index, &(i, a)) in boxes.iter().enumerate() {
        for &(j, b) in &boxes[index + 1..] {
            let nested = contains(a, b) || contains(b, a);
            if share(&a.rect, &b.rect) && !nested {
                report(Kind::Boxes, i, j);
            }
        }
    }
    for (i, j) in on_things(&strokes, &things) {
        report(Kind::LinkOnThing, i, j);
    }
    for kind in [Kind::LinkThroughGroup, Kind::LinkOnGroup] {
        for &(i, link) in &links {
            for (j, group) in of_role(Role::Group) {
                let (ends, crossings) = border(&link.points, &group.rect);
                // A link with one end inside crosses the border once.
                let through = ends == 0 && crossings > 0;
                let often = ends > 0 && crossings > ends % 2;
                if (kind == Kind::LinkThroughGroup && through)
                    || (kind == Kind::LinkOnGroup && often)
                {
                    report(kind, i, j);
                }
            }
        }
    }
    for (index, &(i, a)) in links.iter().enumerate() {
        for &(j, b) in &links[index + 1..] {
            let apart = a.of.iter().all(|name| !b.of.contains(name));
            let same = a.of == b.of || a.of.iter().rev().eq(b.of.iter());
            let on = |(p, q): (Point, Point)| parts(&b.points).any(|part| lie_on((p, q), part));
            if (apart || same) && parts(&a.points).any(on) {
                report(Kind::Links, i, j);
            }
        }
    }
    for &(i, label) in &labels {
        for &(j, thing) in &things {
            if label.of != thing.of && share(&label.rect, &thing.rect) {
                report(Kind::LabelOnThing, i, j);
            }
        }
    }
    for &(i, label) in &labels {
        for (j, group) in of_role(Role::Group) {
            let across = share(&label.rect, &group.rect) && !holds(&group.rect, &label.rect);
            if label.of != group.of && across {
                report(Kind::LabelOnGroup, i, j);
            }
        }
    }
    for (i, j) in off_links(&labels, &links, &tracks) {
        report(Kind::LabelOffLink, i, j);
    }
    for (i, j) in on_labels(&labels) {
        report(Kind::Labels, i, j);
    }
    let (across, along) = links_on_labels(&links, &labels);
    for (i, j) in across {
        report(Kind::LinkOnLabel, i, j);
    }
    for (i, j) in along {
        report(Kind::LabelOnSharedLine, i, j);
    }
    for (i, j) in on_lifelines(scene, &labels) {
        report(Kind::LabelOnLifeline, i, j);
    }
    for &(i, label) in &labels {
        for &(j, track) in &tracks {
            if parts(&track.points).any(|(a, b)| meets(a, b, &label.rect)) {
                report(Kind::LabelOnTrack, i, j);
            }
        }
    }
    found
}

/// Each label of a link that is not on its link, and its first link or
/// itself, as [`Kind::LabelOffLink`] reports them. A label with two names is
/// the label of the link between them. A step from a thing to itself with no
/// link of its own has its label on the track of its thing.
fn off_links(
    labels: &[(usize, &Shape)],
    links: &[(usize, &Shape)],
    tracks: &[(usize, &Shape)],
) -> Pairs {
    let mut found = Vec::new();
    for &(i, label) in labels.iter().filter(|(_, label)| label.of.len() == 2) {
        let own: Vec<(usize, &Shape)> = links
            .iter()
            .copied()
            .filter(|(_, link)| names(link, label))
            .collect();
        let on_track = || {
            let mut own = tracks
                .iter()
                .filter(|(_, track)| track.of[..] == label.of[..1]);
            own.any(|(_, track)| on_link(label, track))
        };
        let to_itself = label.of[0] == label.of[1];
        let on = own.iter().any(|(_, link)| on_link(label, link));
        if !(on || own.is_empty() && to_itself && on_track()) {
            found.push((i, own.first().map_or(i, |&(j, _)| j)));
        }
    }
    found
}

/// Each two labels that overlap, as [`Kind::Labels`] reports them.
fn on_labels(labels: &[(usize, &Shape)]) -> Pairs {
    let mut found = Vec::new();
    for (index, &(i, a)) in labels.iter().enumerate() {
        for &(j, b) in &labels[index + 1..] {
            if share(&a.rect, &b.rect) {
                found.push((i, j));
            }
        }
    }
    found
}

/// Each label of a step and the lifeline or bar that it lies across, as
/// [`Kind::LabelOnLifeline`] reports them.
fn on_lifelines(scene: &Scene, labels: &[(usize, &Shape)]) -> Pairs {
    let shapes = scene.shapes.iter().enumerate();
    let mut found = Vec::new();
    for &(i, label) in labels.iter().filter(|(_, label)| label.step.is_some()) {
        for (j, shape) in shapes.clone() {
            let across = match shape.role {
                Role::Lifeline => across_lifeline(&label.rect, &shape.points),
                Role::Activation => share(&label.rect, &shape.rect),
                _ => false,
            };
            if across {
                found.push((i, j));
            }
        }
    }
    found
}

/// A vertical lifeline runs through the inside of `label` and shares height
/// with it.
fn across_lifeline(label: &Rect, points: &[Point]) -> bool {
    let (Some(top), Some(bottom)) = (points.first(), points.last()) else {
        return false;
    };
    let beside = label.x + SLACK < top.x && top.x < label.x + label.width - SLACK;
    let level = top.y < label.y + label.height - SLACK && label.y + SLACK < bottom.y;
    beside && level
}

/// How many points two links of `scene` cross at, or two tracks of a
/// storyline. A link and a track are not counted: a step joins two tracks
/// that are neighbours.
///
/// Two straight parts cross when each has its ends on the two sides of the
/// line of the other, with neither end on that line. So two links that meet
/// at a thing, or share the line that leaves it, do not cross. A part of a
/// link does not cross another part of the same link.
#[must_use]
pub fn crossings(scene: &Scene) -> usize {
    let lines: Vec<(Role, Vec<(Point, Point)>)> = scene
        .shapes
        .iter()
        .filter(|shape| matches!(shape.role, Role::Link | Role::Track))
        .map(|line| (line.role, parts(&line.points).collect()))
        .collect();
    let mut count = 0;
    for (index, (role, a)) in lines.iter().enumerate() {
        for (_, b) in lines[index + 1..].iter().filter(|(other, _)| other == role) {
            for &p in a {
                count += b.iter().filter(|&&q| cross(p, q)).count();
            }
        }
    }
    count
}

/// Two straight lines cross at one point inside both.
pub(crate) fn cross(p: (Point, Point), q: (Point, Point)) -> bool {
    // The sign of the turn from the line to the point: which side it is on.
    let side = |(a, b): (Point, Point), c: Point| {
        let turn = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        if turn > 0.0 {
            1
        } else if turn < 0.0 {
            -1
        } else {
            0
        }
    };
    let apart = |line: (Point, Point), other: (Point, Point)| {
        side(line, other.0) * side(line, other.1) == -1
    };
    apart(p, q) && apart(q, p)
}

/// Two indices in [`Scene::shapes`] for each collision of one kind.
type Pairs = Vec<(usize, usize)>;

/// Each link or lifeline and the box of a thing that it crosses, as
/// [`Kind::LinkOnThing`] reports them. A lifeline starts at the box of its
/// own thing, so it is held only to the boxes of other things.
fn on_things(strokes: &[(usize, &Shape)], things: &[(usize, &Shape)]) -> Pairs {
    let mut found = Vec::new();
    for &(i, line) in strokes {
        let others = things
            .iter()
            .filter(|(_, thing)| line.role == Role::Link || thing.of != line.of);
        for &(j, thing) in others {
            if parts(&line.points).any(|(a, b)| inside(a, b, &thing.rect).is_some()) {
                found.push((i, j));
            }
        }
    }
    found
}

/// Each link and label of another link that the link crosses, as two
/// indices in [`Scene::shapes`], and each label and link of another link that
/// lies on the line of the label there, label first, as
/// [`Kind::LabelOnSharedLine`] reports them.
fn links_on_labels(links: &[(usize, &Shape)], labels: &[(usize, &Shape)]) -> (Pairs, Pairs) {
    let by_ends = parts_by_ends(links.iter().map(|&(_, link)| link));
    let (mut across, mut along) = (Vec::new(), Vec::new());
    for &(i, link) in links {
        for &(j, label) in labels.iter().filter(|(_, label)| label.of.len() == 2) {
            if names(link, label) {
                continue;
            }
            match meet(link, label, &by_ends) {
                Meet::Across => across.push((i, j)),
                Meet::Along => along.push((j, i)),
                Meet::Apart => {}
            }
        }
    }
    along.sort_unstable();
    (across, along)
}

/// How a link meets the label of another link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Meet {
    /// No part of the link is inside the box of the label.
    Apart,
    /// Each part of the link inside the box lies on the link that the label
    /// names. Two links from one thing share the line that leaves it, and a
    /// label on that line is on both links. The detector reports it as
    /// [`Kind::LabelOnSharedLine`], and the SVG backend stops the line of both
    /// links at the label, so no line goes through the text.
    Along,
    /// A part of the link inside the box does not lie on the link that the
    /// label names.
    Across,
}

/// How `link` meets the box of `label`. `by_ends` holds the parts of the
/// links of the scene, from [`parts_by_ends`]. The detector and the SVG
/// backend both decide with this one function, so a line that the backend
/// draws through the text of a label is always a collision.
pub(crate) fn meet(link: &Shape, label: &Shape, by_ends: &ByEnds) -> Meet {
    let mut meet = Meet::Apart;
    let mut own: Option<&[(Point, Point)]> = None;
    for (a, b) in parts(&link.points) {
        let Some((first, last)) = inside(a, b, &label.rect) else {
            continue;
        };
        // Most links miss most labels, so the link of the label is looked up
        // only for a link that enters the box.
        let own =
            *own.get_or_insert_with(|| by_ends.get(&key(label)).map_or(&[][..], Vec::as_slice));
        let at = |t: f64| Point {
            x: a.x + t * (b.x - a.x),
            y: a.y + t * (b.y - a.y),
        };
        let (p, q) = (at(first), at(last));
        let on =
            |&(c, d): &(Point, Point)| distance(p, c, d) <= SLACK && distance(q, c, d) <= SLACK;
        if !own.iter().any(on) {
            return Meet::Across;
        }
        meet = Meet::Along;
    }
    meet
}

/// The parts of the links of a scene, by the names of their ends and the
/// number of their step.
pub(crate) type ByEnds<'a> = BTreeMap<(&'a [String], Option<usize>), Vec<(Point, Point)>>;

/// The names of the ends of a link or of its label, and the number of its
/// step. Two steps of one link are two lines, so each has its own key.
fn key(shape: &Shape) -> (&[String], Option<usize>) {
    (shape.of.as_slice(), shape.step.map(|step| step.number))
}

/// `label` is the label of `link`: it names the same two ends and the same
/// step. Every shape of a flow has no step, so a flow label names each link
/// between its two ends.
pub(crate) fn names(link: &Shape, label: &Shape) -> bool {
    link.of == label.of && link.step == label.step
}

/// The parts of the links between each two ends, by [`key`].
pub(crate) fn parts_by_ends<'a>(links: impl Iterator<Item = &'a Shape>) -> ByEnds<'a> {
    let mut by_ends: ByEnds = BTreeMap::new();
    for link in links {
        by_ends
            .entry(key(link))
            .or_default()
            .extend(parts(&link.points));
    }
    by_ends
}

/// `label` is on `link`, as [`Kind::LabelOffLink`] reads it. The rule
/// compares with [`meets`], so a label that sits exactly `LABEL_CUT` from its
/// line is on it.
fn on_link(label: &Shape, link: &Shape) -> bool {
    let centre = Point {
        x: label.rect.x + label.rect.width / 2.0,
        y: label.rect.y + label.rect.height / 2.0,
    };
    let grown = grow(&label.rect, LABEL_CUT + SLACK);
    parts(&link.points).any(|(a, b)| {
        if label.step.is_some() {
            meets(a, b, &grown)
        } else {
            distance(centre, a, b) <= SLACK
        }
    })
}

/// `outer` holds `inner` as a group holds its parts or a lane its things.
/// Two lanes never hold each other: each is its own band.
fn contains(outer: &Shape, inner: &Shape) -> bool {
    let holder = match outer.role {
        Role::Group => true,
        Role::Lane => inner.role != Role::Lane,
        _ => false,
    };
    holder && holds(&outer.rect, &inner.rect)
}

/// `r` with `by` more room on each side.
fn grow(r: &Rect, by: f64) -> Rect {
    Rect {
        x: r.x - by,
        y: r.y - by,
        width: r.width + 2.0 * by,
        height: r.height + 2.0 * by,
    }
}

/// The line from `a` to `b` meets `r`: a line that only touches its border
/// meets it too, unlike [`inside`].
pub(crate) fn meets(a: Point, b: Point, r: &Rect) -> bool {
    let (mut first, mut last) = (0.0_f64, 1.0_f64);
    let axes = [
        (a.x, b.x - a.x, r.x, r.x + r.width),
        (a.y, b.y - a.y, r.y, r.y + r.height),
    ];
    for (start, length, low, high) in axes {
        if length == 0.0 {
            if start < low || start > high {
                return false;
            }
        } else {
            let (one, other) = ((low - start) / length, (high - start) / length);
            first = first.max(one.min(other));
            last = last.min(one.max(other));
        }
    }
    first <= last
}

/// Two boxes share room on both axes.
pub(crate) fn share(a: &Rect, b: &Rect) -> bool {
    let wide = f64::min(a.x + a.width, b.x + b.width) - f64::max(a.x, b.x);
    let high = f64::min(a.y + a.height, b.y + b.height) - f64::max(a.y, b.y);
    wide > SLACK && high > SLACK
}

pub(crate) fn holds(outer: &Rect, inner: &Rect) -> bool {
    outer.x - SLACK <= inner.x
        && outer.y - SLACK <= inner.y
        && inner.x + inner.width <= outer.x + outer.width + SLACK
        && inner.y + inner.height <= outer.y + outer.height + SLACK
}

/// Each straight part of a path.
fn parts(points: &[Point]) -> impl Iterator<Item = (Point, Point)> {
    points.windows(2).map(|pair| (pair[0], pair[1]))
}

/// The part of the line from `a` to `b` that is inside `r`, as two fractions
/// of the line. A line along the border is not inside.
pub(crate) fn inside(a: Point, b: Point, r: &Rect) -> Option<(f64, f64)> {
    let (mut first, mut last) = (0.0_f64, 1.0_f64);
    let axes = [
        (a.x, b.x - a.x, r.x + SLACK, r.x + r.width - SLACK),
        (a.y, b.y - a.y, r.y + SLACK, r.y + r.height - SLACK),
    ];
    for (start, length, low, high) in axes {
        if length == 0.0 {
            if start <= low || start >= high {
                return None;
            }
        } else {
            let (one, other) = ((low - start) / length, (high - start) / length);
            first = first.max(one.min(other));
            last = last.min(one.max(other));
        }
    }
    (first < last).then_some((first, last))
}

/// How many of the two ends of a path are inside a box, and how often the
/// path crosses the border of the box.
fn border(points: &[Point], r: &Rect) -> (usize, usize) {
    let within = |p: &Point| usize::from(inside(*p, *p, r).is_some());
    let ends = points.first().map_or(0, within) + points.last().map_or(0, within);
    let crossings = parts(points)
        .filter_map(|(a, b)| inside(a, b, r))
        .map(|(first, last)| usize::from(first > 0.0) + usize::from(last < 1.0))
        .sum();
    (ends, crossings)
}

/// Two lines run along each other: they are level with each other and share
/// a part of their length.
pub(crate) fn lie_on(p: (Point, Point), q: (Point, Point)) -> bool {
    let (dx, dy) = (p.1.x - p.0.x, p.1.y - p.0.y);
    let length = (dx * dx + dy * dy).sqrt();
    if length == 0.0 {
        return false;
    }
    let along = |point: Point| ((point.x - p.0.x) * dx + (point.y - p.0.y) * dy) / length;
    let beside = |point: Point| ((point.x - p.0.x) * dy - (point.y - p.0.y) * dx).abs() / length;
    let (start, end) = (along(q.0).min(along(q.1)), along(q.0).max(along(q.1)));
    beside(q.0) <= SLACK && beside(q.1) <= SLACK && end.min(length) - start.max(0.0) > SLACK
}

/// The distance from `p` to the line from `a` to `b`.
pub(crate) fn distance(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = dx * dx + dy * dy;
    let along = if length == 0.0 {
        0.0
    } else {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / length).clamp(0.0, 1.0)
    };
    let (off_x, off_y) = (p.x - (a.x + along * dx), p.y - (a.y + along * dy));
    (off_x * off_x + off_y * off_y).sqrt()
}
