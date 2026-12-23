//! The radial solver: rings around a centre.
//!
//! A field of the lens gives each node a ring, such as the hops from a focus.
//! The solver chooses the radius of each ring and the angle of each node.
//!
//! The radius follows from the sizes. A ring is far enough from the ring
//! inside it that no two boxes of the two rings overlap and the widest label
//! fits between them. A ring is long enough that its nodes stand at equal
//! angles with no two boxes overlapping. A ring of one node with no ring
//! inside it is the centre.
//!
//! The angle keeps linked nodes close. Each ring first takes a chain order:
//! each next node is the one with the most links to the node before it. Then
//! the rings are swept out, in and out again. In a sweep, each node wants the
//! mean angle of its neighbours on the side that the sweep comes from, the
//! ring sorts by that angle, and the ring turns to where the nodes want to
//! be. The centre gives no angle, so it is no neighbour in a sweep.
//!
//! A link is a path of straight parts between the borders of its two boxes.
//! It is a single straight line when that line crosses no box. Two or more
//! links between the same two nodes, such as `a -> b` and `b -> a`, bend
//! once each, to opposite sides of the line, far enough apart for their
//! labels. A link from a node to itself is a loop on the outer side of its
//! box, inside the free band around its ring. Three loops of one node nest
//! apart; a fourth is drawn on the third.
//!
//! The free band between two rings is at least the ring gap wide, and no box
//! comes into it. Its middle circle is the corridor of the ring inside. A
//! link whose line would cross a box first tries a path that bends once on a
//! corridor. When none is clean, it follows a route: along its radius out of
//! the box to a corridor, round the corridor, through the middle of the gap
//! between two neighbouring boxes of each ring it crosses, and along the
//! radius of the other end into its box. The rule of equal angles keeps half
//! the node gap free on each side of the middle of a gap, so a route crosses
//! no box. A route can run in one of five lanes beside the middle, so that
//! routes do not lie on each other.
//!
//! A label is centred on its path, at the place of a fixed list that covers
//! the fewest boxes, earlier labels and other lines. When a label of that
//! picture lies on one of them, the solver places the labels again with finer
//! fractions along the paths, and then with wider rings. A picture with no
//! such label stays as the fixed list gives it. A label whose place has less
//! than the full pad around it is in [`Layout::crowded`], so a lens can tell.
//!
//! The solver promises that no two boxes overlap. It also promises that no
//! line crosses a box while every box is at least 20 px wide and 20 px high,
//! twice the widest lane. A box of a lens is always larger: it is the name
//! and [`NAME_PAD`](crate::lens::NAME_PAD) on each side wide, and
//! [`BOX_HEIGHT`](crate::lens::BOX_HEIGHT) high. The tests hold both
//! promises on random graphs. A smaller box can leave a link with no path
//! that crosses no box, and the link then crosses one.
//!
//! The tests also find no two links with no end in common on one line, and
//! no two links between the same two nodes on one line when there are at
//! most six of them. Nothing in the solver forbids it: when every path of a
//! link lies on another line, the link takes the first path that crosses no
//! box. A group of seven or more links between two nodes can lie on one
//! line, and so can a fourth loop of one node.
//!
//! A label can be crowded, and more so as the graph grows: a link that bends
//! round a box runs near other links. Lines can cross each other. The time
//! grows faster than the square of the number of links on a dense graph
//! whose links skip rings, because each path that the solver tries is held
//! against every line drawn so far.
//!
//! The solver uses sums, products, quotients and square roots only. The sine
//! and the cosine are series of sums and products, because the platform
//! functions can differ in the last bit, so the same graph gives the same
//! bits on every machine. The solver iterates no hash map and searches a
//! fixed number of times.

use crate::sort;
use std::cmp::Reverse;
use std::f64::consts::TAU;

use super::real;
use crate::overlap::{cross, distance, inside, lie_on, meets, share};
use crate::scene::{Point, Rect};
use crate::text::Size;

/// The most links of a graph whose rings are widened to clear its labels.
/// Each width routes every link again. With 600 links that took 0.5 s and
/// left labels covered at every width.
const WIDENED: usize = 200;

/// The least room between two boxes of one ring.
const NODE_GAP: f64 = 24.0;
/// The least room between the boxes of two neighbouring rings. A wide label
/// makes it larger.
const RING_GAP: f64 = 48.0;
/// The room that a label keeps from a box, another label and another line.
const LABEL_PAD: f64 = 4.0;
/// The places of a label on its line, as fractions of the line from its
/// start, in the order that the solver tries them.
const PLACES: [f64; 7] = [0.5, 0.375, 0.625, 0.25, 0.75, 0.125, 0.875];

/// What the radial solver places: boxes on rings, and links.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graph {
    pub nodes: Vec<Node>,
    /// Each link, as the index of the node it starts at and of the node it
    /// ends at.
    pub links: Vec<(usize, usize)>,
    /// The size of the label of each link, in the order of `links`. A link
    /// with `None` or with no entry has no label.
    pub labels: Vec<Option<Size>>,
}

/// A box of a known size on a ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub width: f64,
    pub height: f64,
    /// A higher ring is further out. Only the order of the rings counts: a
    /// ring that holds no node takes no room.
    pub ring: usize,
}

/// Where everything is. Each list has the order of its list in the [`Graph`].
///
/// The top left corner of the boxes is at `0, 0`. A label, a loop or a route
/// round the outer ring can pass that corner.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// The point that every ring is around.
    pub centre: Point,
    /// Each ring that holds a node, with its radius, innermost first.
    pub radii: Vec<(usize, f64)>,
    /// The box of each node. The centre of a box is on the circle of its ring.
    pub nodes: Vec<Rect>,
    /// The path of each link, from the border of its first box to the border
    /// of its second box, as the points where it turns. A straight line has
    /// two points. A link from a node to itself is a loop of four points.
    pub paths: Vec<Vec<Point>>,
    /// The centre of the label of each link that has a label and a path. It
    /// is on the path.
    pub labels: Vec<Option<Point>>,
    /// Each link, in order, whose label covers a box, an earlier label or
    /// another line, with a little room around the label, at every place
    /// that the solver tries.
    pub crowded: Vec<usize>,
}

/// A direction of a sweep: which neighbours a node takes its angle from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sweep {
    /// From the neighbours on rings inside its own.
    Out,
    /// From the neighbours on rings outside its own.
    In,
}

/// Places every node of `graph` on its ring, and draws every link.
///
/// # Panics
///
/// When a link names a node that is not in the graph.
#[must_use]
pub fn layout(graph: &Graph) -> Layout {
    let count = graph.nodes.len();
    let (numbers, level) = levels(graph);
    let rings = rings(&level, numbers.len());
    let neighbours = neighbours(graph);
    let gap = gap(graph);
    let (base_radii, halves): (Vec<f64>, Vec<f64>) = radii(graph, &rings, gap).into_iter().unzip();

    // The angle of each node, in turns from the top, clockwise.
    let mut angle = vec![0.0; count];
    for members in &rings {
        let chain = chain(members, &neighbours);
        spread(&chain, &mut angle, 0.0);
    }
    for sweep in [Sweep::Out, Sweep::In, Sweep::Out] {
        let order: Vec<usize> = match sweep {
            Sweep::Out => (0..rings.len()).collect(),
            Sweep::In => (0..rings.len()).rev().collect(),
        };
        for r in order {
            if base_radii[r] > 0.0 {
                arrange(
                    &level,
                    &rings[r],
                    &neighbours,
                    &base_radii,
                    sweep,
                    &mut angle,
                );
            }
        }
    }

    let place = |scale: f64, fine: bool| {
        let radii: Vec<f64> = base_radii.iter().map(|&r| r * scale).collect();
        let mut nodes: Vec<Rect> = graph
            .nodes
            .iter()
            .zip(&angle)
            .zip(&level)
            .map(|((node, &t), &l)| {
                let (cos, sin) = turn(t);
                let radius = radii[l];
                Rect {
                    x: radius * sin - node.width / 2.0,
                    y: -radius * cos - node.height / 2.0,
                    width: node.width,
                    height: node.height,
                }
            })
            .collect();
        let left = nodes.iter().map(|r| r.x).fold(0.0, f64::min);
        let top = nodes.iter().map(|r| r.y).fold(0.0, f64::min);
        for rect in &mut nodes {
            rect.x -= left;
            rect.y -= top;
        }
        // `0.0 - 0.0` is `0.0`, so an empty graph has its centre at `0, 0` and
        // not at `-0, -0`.
        let centre = Point {
            x: 0.0 - left,
            y: 0.0 - top,
        };

        let plan = Plan {
            centre,
            radii: &radii,
            // The middle of the free band outside each ring.
            corridors: radii
                .iter()
                .zip(&halves)
                .map(|(radius, half)| radius + half + gap / 2.0)
                .collect(),
            rings: &rings,
            level: &level,
            angle: &angle,
            nodes: &nodes,
        };
        let paths = plan.paths(graph);
        let (labels, crowded, covered) = labels(graph, &nodes, &paths, fine);
        let picture = Layout {
            centre,
            radii: numbers.iter().copied().zip(radii).collect(),
            nodes,
            paths,
            labels,
            crowded,
        };
        (picture, covered)
    };

    clearest(graph.links.len(), place)
}

/// The picture whose labels cover the fewest things. `place` draws the graph
/// with the rings this many times as wide, with or without the finer places
/// of a label, and counts what the labels cover.
fn clearest(links: usize, place: impl Fn(f64, bool) -> (Layout, usize)) -> Layout {
    let (mut best, mut fewest) = place(1.0, false);
    for scale in [1.0, 1.3, 1.7, 2.2, 3.0] {
        if fewest == 0 || (scale > 1.0 && links > WIDENED) {
            break;
        }
        let (picture, covered) = place(scale, true);
        if covered < fewest {
            (best, fewest) = (picture, covered);
        }
    }
    best
}

/// Each ring that holds a node, innermost first, and the level of each node:
/// the place of its ring in that list. The solver works on levels, so the
/// room it takes follows the number of nodes and not the ring numbers.
fn levels(graph: &Graph) -> (Vec<usize>, Vec<usize>) {
    let mut numbers: Vec<usize> = graph.nodes.iter().map(|node| node.ring).collect();
    numbers.sort_unstable();
    numbers.dedup();
    let level = graph
        .nodes
        .iter()
        .map(|node| {
            numbers
                .binary_search(&node.ring)
                .expect("each ring of a node is in the list")
        })
        .collect();
    (numbers, level)
}

/// The nodes of each level, in the order of the graph.
fn rings(level: &[usize], count: usize) -> Vec<Vec<usize>> {
    let mut rings = vec![Vec::new(); count];
    for (index, &l) in level.iter().enumerate() {
        rings[l].push(index);
    }
    rings
}

/// The other end of each link of each node, once for each link, in the order
/// of the links. A link from a node to itself is no neighbour.
fn neighbours(graph: &Graph) -> Vec<Vec<usize>> {
    let mut neighbours = vec![Vec::new(); graph.nodes.len()];
    for &(a, b) in &graph.links {
        assert!(
            a < graph.nodes.len() && b < graph.nodes.len(),
            "a link names a node that is not in the graph"
        );
        if a != b {
            neighbours[a].push(b);
            neighbours[b].push(a);
        }
    }
    neighbours
}

/// The least room between the boxes of two neighbouring rings: the widest
/// label fits in it at any angle.
fn gap(graph: &Graph) -> f64 {
    let label = graph
        .labels
        .iter()
        .flatten()
        .map(|size| diagonal(size.width, size.height) + 2.0 * LABEL_PAD)
        .fold(0.0, f64::max);
    RING_GAP.max(label)
}

/// The radius of each ring, and the largest half diagonal of its boxes.
fn radii(graph: &Graph, rings: &[Vec<usize>], gap: f64) -> Vec<(f64, f64)> {
    let mut radii = Vec::with_capacity(rings.len());
    // The radius and the largest half diagonal of the ring inside.
    let mut inner: Option<(f64, f64)> = None;
    for members in rings {
        let half = members
            .iter()
            .map(|&i| diagonal(graph.nodes[i].width, graph.nodes[i].height) / 2.0)
            .fold(0.0, f64::max);
        // Two neighbouring centres at equal angles are a chord of
        // 2 r sin(π / n) apart. Boxes whose half diagonals and a gap fit in
        // that chord cannot overlap.
        let around = if members.len() < 2 {
            0.0
        } else {
            let (_, sin) = turn(0.5 / real(members.len()));
            (2.0 * half + NODE_GAP) / (2.0 * sin)
        };
        let out = inner.map_or(0.0, |(radius, inside)| radius + inside + half + gap);
        let radius = around.max(out);
        inner = Some((radius, half));
        radii.push((radius, half));
    }
    radii
}

/// The members of a ring in a chain: it starts at the node with the most
/// links, and each next node is the one with the most links to the node
/// before it, then the most links to the chain. A tie goes to the first node
/// in the graph.
fn chain(members: &[usize], neighbours: &[Vec<usize>]) -> Vec<usize> {
    let mut left = members.to_vec();
    let mut order: Vec<usize> = Vec::with_capacity(members.len());
    while !left.is_empty() {
        let links =
            |node: usize, to: &[usize]| neighbours[node].iter().filter(|n| to.contains(n)).count();
        let next = left
            .iter()
            .enumerate()
            .min_by_key(|&(position, &node)| {
                let key = match order.last() {
                    None => (neighbours[node].len(), 0),
                    Some(&last) => (links(node, &[last]), links(node, &order)),
                };
                (Reverse(key), position)
            })
            .map_or(0, |(position, _)| position);
        order.push(left.remove(next));
    }
    order
}

/// Sorts a ring by the angle that its nodes want, and turns it there.
///
/// A node wants the mean angle of its neighbours on the side that the sweep
/// comes from, and keeps its own angle when it has none there. A neighbour
/// at the centre has no angle.
fn arrange(
    level: &[usize],
    members: &[usize],
    neighbours: &[Vec<usize>],
    radii: &[f64],
    sweep: Sweep,
    angle: &mut [f64],
) {
    let ring = |node: usize| level[node];
    let want: Vec<(usize, f64)> = members
        .iter()
        .map(|&node| {
            let side: Vec<f64> = neighbours[node]
                .iter()
                .filter(|&&n| match sweep {
                    Sweep::Out => ring(n) < ring(node),
                    Sweep::In => ring(n) > ring(node),
                })
                .filter(|&&n| radii[ring(n)] > 0.0)
                .map(|&n| angle[n])
                .collect();
            (node, mean(&side).unwrap_or(angle[node]))
        })
        .collect();
    let mut sorted = want.clone();
    sort::by(&mut sorted, |(a, x), (b, y)| {
        x.total_cmp(y).then(angle[*a].total_cmp(&angle[*b]))
    });
    let order: Vec<usize> = sorted.iter().map(|&(node, _)| node).collect();
    // The turn of the ring that puts its nodes nearest, on the mean, to where
    // they want to be.
    let n = real(order.len());
    let offsets: Vec<f64> = sorted
        .iter()
        .enumerate()
        .map(|(k, &(_, want))| want - real(k) / n)
        .collect();
    spread(&order, angle, mean(&offsets).unwrap_or(0.0));
}

/// Gives the nodes of `order` equal angles, the first at `offset`.
fn spread(order: &[usize], angle: &mut [f64], offset: f64) {
    let n = real(order.len());
    for (k, &node) in order.iter().enumerate() {
        angle[node] = (offset + real(k) / n).rem_euclid(1.0);
    }
}

/// The mean of angles in turns: the first angle, moved by the mean of the
/// shortest way from it to each angle.
fn mean(turns: &[f64]) -> Option<f64> {
    let &first = turns.first()?;
    let sum: f64 = turns.iter().map(|&t| shortest(t - first)).sum();
    Some((first + sum / real(turns.len())).rem_euclid(1.0))
}

/// A difference of two angles as the shortest way round, from -1/2 to 1/2.
fn shortest(turns: f64) -> f64 {
    let t = turns.rem_euclid(1.0);
    if t > 0.5 { t - 1.0 } else { t }
}

/// The cosine and the sine of `t` turns.
///
/// The angle is brought to within an eighth of a turn of a quarter, where
/// ten terms of each series leave a truncation error far below the last bit
/// of an `f64`. A test holds the result within 1e-15 of the platform
/// functions.
fn turn(t: f64) -> (f64, f64) {
    let t = t.rem_euclid(1.0);
    let at = |quarter: f64| {
        let x = (t - quarter) * TAU;
        (series(x, 0), series(x, 1))
    };
    if t < 0.125 || t >= 0.875 {
        // A turn just below 1 is a turn just below 0.
        at(if t < 0.125 { 0.0 } else { 1.0 })
    } else if t < 0.375 {
        let (cos, sin) = at(0.25);
        (-sin, cos)
    } else if t < 0.625 {
        let (cos, sin) = at(0.5);
        (-cos, -sin)
    } else {
        let (cos, sin) = at(0.75);
        (sin, -cos)
    }
}

/// The Taylor series of the cosine (`first` 0) or the sine (`first` 1) at `x`.
fn series(x: f64, first: u32) -> f64 {
    let square = x * x;
    let mut term = if first == 0 { 1.0 } else { x };
    let mut sum = term;
    let mut n = first;
    for _ in 0..9 {
        term *= -square / f64::from((n + 1) * (n + 2));
        n += 2;
        sum += term;
    }
    sum
}

fn diagonal(width: f64, height: f64) -> f64 {
    (width * width + height * height).sqrt()
}

/// The centre of a box.
fn middle(r: &Rect) -> Point {
    Point {
        x: r.x + r.width / 2.0,
        y: r.y + r.height / 2.0,
    }
}

/// What the paths are drawn around: the rings, their corridors and the
/// boxes.
struct Plan<'a> {
    centre: Point,
    /// The radius of each level.
    radii: &'a [f64],
    /// The radius of the circle in the middle of the free band outside each
    /// level. No box of any ring comes nearer to it than half the ring gap.
    corridors: Vec<f64>,
    rings: &'a [Vec<usize>],
    level: &'a [usize],
    angle: &'a [f64],
    nodes: &'a [Rect],
}

/// A side of a ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Outside,
    Inside,
}

impl Plan<'_> {
    /// The path of each link, in the order of the links.
    ///
    /// A link to itself is a loop. Then each other link, in order, keeps its
    /// straight line when the line crosses no box and lies on no line that
    /// the overlap detector forbids. Last, each link that is left takes the
    /// cleanest path that bends once, or when no such path is clean, the
    /// cleanest route along the corridors. A path is clean when it crosses no
    /// box, lies on no other line and has no bend that touches another line,
    /// so that the link does not seem to start on another link. Of the clean
    /// paths, the link takes the one that crosses the fewest links drawn so
    /// far, and of those the first. When no path is clean, it takes the
    /// first that lies on no forbidden line, and then the first that crosses
    /// no box. When every path crosses a box, which only a box smaller than
    /// twice the widest lane allows, it takes the first path and crosses a
    /// box.
    fn paths(&self, graph: &Graph) -> Vec<Vec<Point>> {
        let mut paths: Vec<Option<Vec<Point>>> = vec![None; graph.links.len()];
        // The count of the loops of each node so far, and how far the last
        // of them reaches.
        let mut loops = vec![(0, 0.0); graph.nodes.len()];
        for (k, &(a, b)) in graph.links.iter().enumerate() {
            if a == b {
                let size = graph.labels.get(k).copied().flatten();
                let (nth, after) = loops[a];
                let (path, reach) = self.looped(a, nth, after, size);
                paths[k] = Some(path);
                loops[a] = (nth + 1, reach);
            }
        }
        // A box outside the bounds of a path or of one of its parts cannot
        // be crossed by it, so most pairs are skipped before the exact test.
        let crosses_none = |path: &Vec<Point>| {
            let around = bounds(path);
            let near: Vec<&Rect> = self
                .nodes
                .iter()
                .filter(|r| close(&around, r, 0.0))
                .collect();
            parts(path).all(|(p, q)| {
                let part = bounds(&[p, q]);
                near.iter()
                    .filter(|r| close(&part, r, 0.0))
                    .all(|r| inside(p, q, r).is_none())
            })
        };
        // The path of link `k` lies on no line of another link that is
        // drawn, or with `any` false, on no line that the detector forbids:
        // the line of a link with no end in common, or of a link between the
        // same two nodes.
        let free = |k: usize, path: &Vec<Point>, paths: &[Option<Vec<Point>>], any: bool| {
            let (a, b) = graph.links[k];
            let around = bounds(path);
            graph
                .links
                .iter()
                .zip(paths)
                .enumerate()
                .filter_map(|(j, (&ends, other))| Some((j, ends, other.as_ref()?)))
                .filter(|&(j, (c, d), _)| {
                    let same = (c, d) == (a, b) || (c, d) == (b, a);
                    let apart = c != a && c != b && d != a && d != b;
                    j != k && (any || same || apart)
                })
                // Two paths whose bounds are apart can neither touch nor lie
                // on each other.
                .filter(|&(_, _, other)| close(&around, &bounds(other), NEAR))
                .all(|(_, _, other)| {
                    // With `any`, no bend of the path touches another line
                    // either, where the two would seem to join.
                    let bends = &path[1..path.len() - 1];
                    let touches = || {
                        bends.iter().any(|&p| {
                            let at = bounds(&[p]);
                            parts(other).any(|(c, d)| {
                                close(&at, &bounds(&[c, d]), NEAR) && distance(p, c, d) < NEAR
                            })
                        })
                    };
                    !(lies_on(path, other) || any && touches())
                })
        };
        for k in 0..graph.links.len() {
            if paths[k].is_none() {
                let line = self.straight(graph, k);
                paths[k] = line.filter(|line| crosses_none(line) && free(k, line, &paths, false));
            }
        }
        for k in 0..graph.links.len() {
            if paths[k].is_some() {
                continue;
            }
            // Of the clean paths, the one that crosses the fewest drawn
            // links, and of those the first. A path that bends once comes
            // before a route, so the routes are made only when no bend is
            // clean.
            let crossings = |path: &Vec<Point>| {
                let around = bounds(path);
                let drawn = paths.iter().flatten();
                drawn
                    .filter(|other| close(&around, &bounds(other), 1.0))
                    .flat_map(|other| parts(other))
                    .filter(|&(c, d)| close(&around, &bounds(&[c, d]), 1.0))
                    .map(|q| parts(path).filter(|&p| cross(p, q)).count())
                    .sum::<usize>()
            };
            let cleanest = |candidates: &[Vec<Point>]| {
                candidates
                    .iter()
                    .enumerate()
                    .filter(|(_, path)| crosses_none(path) && free(k, path, &paths, true))
                    .min_by_key(|&(position, path)| (crossings(path), position))
                    .map(|(_, path)| path.clone())
            };
            let bends = self.bends(graph.links[k]);
            let mut chosen = cleanest(&bends);
            if chosen.is_none() {
                // No bend is clean, so the cleanest path is a route or the
                // straight line, if any is.
                let mut rest = self.routes(graph, k);
                rest.extend(self.straight(graph, k));
                chosen = cleanest(&rest).or_else(|| {
                    let mut candidates = bends;
                    candidates.extend(rest);
                    candidates
                        .iter()
                        .find(|path| crosses_none(path) && free(k, path, &paths, false))
                        .or_else(|| candidates.iter().find(|path| crosses_none(path)))
                        .or(candidates.first())
                        .cloned()
                });
            }
            paths[k] = chosen;
        }
        paths.into_iter().map(Option::unwrap_or_default).collect()
    }

    /// The paths of a link from `a` to `b` that bend once, on a corridor
    /// between or beside the rings of its two ends, near half way round from
    /// one end to the other either way, the shortest first. Nothing keeps
    /// such a path off a box, so [`Plan::paths`] tests each.
    fn bends(&self, (a, b): (usize, usize)) -> Vec<Vec<Point>> {
        let (from, to) = (
            self.level[a].min(self.level[b]),
            self.level[a].max(self.level[b]),
        );
        let own = |node: usize| {
            let other = if node == a { b } else { a };
            if self.radii[self.level[node]] > 0.0 {
                self.angle[node]
            } else {
                self.angle[other]
            }
        };
        let (start, end) = (own(a), own(b));
        let half = (start + shortest(end - start) / 2.0).rem_euclid(1.0);
        let (ca, cb) = (middle(&self.nodes[a]), middle(&self.nodes[b]));
        // Half way round either way, and the middle of the gap of each ring
        // beside the corridor that is nearest to either, so that a bend can
        // keep off a line along a radius.
        let corridors = from.saturating_sub(1)..=to;
        let mut bends: Vec<(f64, Vec<Point>)> = corridors
            .flat_map(|ring| {
                let mut angles = vec![half, (half + 0.5).rem_euclid(1.0)];
                for side in [ring, ring + 1] {
                    if side < self.rings.len() && self.radii[side] > 0.0 {
                        angles.push(self.gap(side, half));
                        angles.push(self.gap(side, half + 0.5));
                    }
                }
                angles.into_iter().map(move |t| (ring, t))
            })
            .map(|(ring, t)| {
                let bend = self.at(self.corridors[ring], t, 0.0);
                let towards = |p: Point| Point {
                    x: bend.x - p.x,
                    y: bend.y - p.y,
                };
                let path = vec![
                    leave(&self.nodes[a], ca, towards(ca)),
                    bend,
                    leave(&self.nodes[b], cb, towards(cb)),
                ];
                (length(&path), path)
            })
            .collect();
        sort::by(&mut bends, |x, y| x.0.total_cmp(&y.0));
        bends.into_iter().map(|(_, path)| path).collect()
    }

    /// The routes along the corridors that link `k` can take, the shortest
    /// first, each in every lane.
    fn routes(&self, graph: &Graph, k: usize) -> Vec<Vec<Point>> {
        let (a, b) = graph.links[k];
        // A route runs from the inner end out, so it is drawn from that end
        // and turned round when the link starts at the outer end.
        let (low, high) = if self.level[a] <= self.level[b] {
            (a, b)
        } else {
            (b, a)
        };
        let sides: &[Side] = if self.level[low] == self.level[high] && self.level[low] > 0 {
            &[Side::Outside, Side::Inside]
        } else {
            &[Side::Outside]
        };
        let mut routes: Vec<(f64, Vec<Vec<Point>>)> = sides
            .iter()
            .map(|&side| {
                let lanes: Vec<Vec<Point>> = LANES
                    .iter()
                    .filter_map(|&lane| self.route(low, high, side, lane))
                    .map(|mut path| {
                        if low != a {
                            path.reverse();
                        }
                        path
                    })
                    .collect();
                let length = lanes.first().map_or(f64::INFINITY, |path| length(path));
                (length, lanes)
            })
            .collect();
        sort::by(&mut routes, |x, y| x.0.total_cmp(&y.0));
        routes.into_iter().flat_map(|(_, lanes)| lanes).collect()
    }

    /// The straight line between the two boxes of link `k`. When other links
    /// join the same two nodes, each bends once, at a point beside the middle
    /// of the line, so that no two of them lie on one line. The bends are
    /// [`APART`] from each other, or further when a label needs the room to
    /// clear the next link.
    fn straight(&self, graph: &Graph, k: usize) -> Option<Vec<Point>> {
        let (a, b) = graph.links[k];
        let pair = |&(c, d): &(usize, usize)| (c.min(d), c.max(d));
        let (low, high) = pair(&(a, b));
        let group: Vec<usize> = (0..graph.links.len())
            .filter(|&l| pair(&graph.links[l]) == (low, high))
            .collect();
        let (from, to) = (middle(&self.nodes[low]), middle(&self.nodes[high]));
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let long = (dx * dx + dy * dy).sqrt();
        if long == 0.0 {
            return None;
        }
        let mut path = if group.len() < 2 {
            vec![
                leave(&self.nodes[low], from, Point { x: dx, y: dy }),
                leave(&self.nodes[high], to, Point { x: -dx, y: -dy }),
            ]
        } else {
            // The normal of the line from the lower node to the higher, so
            // that `a -> b` and `b -> a` bend to opposite sides.
            let normal = Point {
                x: -dy / long,
                y: dx / long,
            };
            let label = group
                .iter()
                .filter_map(|&l| graph.labels.get(l).copied().flatten())
                .map(|size| {
                    let r = Rect {
                        x: 0.0,
                        y: 0.0,
                        width: size.width,
                        height: size.height,
                    };
                    2.0 * (across(&r, normal) + LABEL_PAD)
                })
                .fold(0.0, f64::max);
            let rank = group.iter().position(|&l| l == k).unwrap_or(0);
            let shift = (real(rank) - real(group.len() - 1) / 2.0) * APART.max(label);
            let bend = Point {
                x: f64::midpoint(from.x, to.x) + shift * normal.x,
                y: f64::midpoint(from.y, to.y) + shift * normal.y,
            };
            let towards = |p: Point| Point {
                x: bend.x - p.x,
                y: bend.y - p.y,
            };
            vec![
                leave(&self.nodes[low], from, towards(from)),
                bend,
                leave(&self.nodes[high], to, towards(to)),
            ]
        };
        if low != a {
            path.reverse();
        }
        Some(path)
    }

    /// The route from node `low` to node `high`, on a level as far out or
    /// further, along the corridors of the rings, `lane` px to the side of
    /// the middle of each.
    ///
    /// The route leaves `low` along its radius to the corridor on `side` of
    /// its ring. Between two rings it follows a corridor, which no box comes
    /// near. It crosses each ring between `low` and `high` through the middle
    /// of the gap between two neighbouring boxes, where the rule of equal
    /// angles keeps half the node gap free on each side of the box. It meets
    /// `high` along its radius. `None` when the lane misses the box of an
    /// end.
    fn route(&self, low: usize, high: usize, side: Side, lane: f64) -> Option<Vec<Point>> {
        let (from, to) = (self.level[low], self.level[high]);
        let target = self.angle[high];
        // The angle at which the route crosses each ring past its start.
        let mut crossings: Vec<(usize, f64)> = (from + 1..to)
            .map(|ring| (ring, self.gap(ring, target)))
            .collect();
        crossings.push((to, target));
        // A node at the centre has no angle of its own: it leaves towards
        // the first ring that the route crosses.
        let start = if self.radii[from] > 0.0 {
            self.angle[low]
        } else {
            crossings[0].1
        };
        let corridor = |ring: usize| match side {
            Side::Outside => self.corridors[ring] + lane,
            Side::Inside => self.corridors[ring - 1] + lane,
        };

        let mut points = vec![self.end(low, start, lane, side)?];
        let mut at = start;
        let mut ring = from;
        for (next, towards) in crossings {
            let radius = corridor(ring);
            points.push(self.at(radius, at, lane));
            points.extend(arc(at, towards, radius).map(|t| self.at(radius, t, 0.0)));
            points.push(self.at(radius, towards, lane));
            at = towards;
            ring = next;
        }
        let back = match side {
            Side::Outside => Side::Inside,
            Side::Inside => Side::Outside,
        };
        // Within one ring, the route returns on the side it left on.
        let arrive = if from == to { side } else { back };
        points.push(self.end(high, target, lane, arrive)?);
        points.dedup();
        Some(points)
    }

    /// The point where a line along the radius at angle `t`, `lane` px to
    /// its side, leaves the box of `node` on `side`. `None` when the line
    /// misses the box.
    fn end(&self, node: usize, t: f64, lane: f64, side: Side) -> Option<Point> {
        let r = &self.nodes[node];
        let (cos, sin) = turn(t);
        let (out, aside) = (Point { x: sin, y: -cos }, Point { x: cos, y: sin });
        if lane.abs() >= across(r, aside) {
            return None;
        }
        let c = middle(r);
        let start = Point {
            x: c.x + lane * aside.x,
            y: c.y + lane * aside.y,
        };
        let direction = match side {
            Side::Outside => out,
            Side::Inside => Point {
                x: -out.x,
                y: -out.y,
            },
        };
        Some(leave(r, start, direction))
    }

    /// The point at `radius` from the centre at angle `t`, moved `lane` px
    /// to the side, clockwise.
    fn at(&self, radius: f64, t: f64, lane: f64) -> Point {
        let (cos, sin) = turn(t);
        Point {
            x: self.centre.x + radius * sin + lane * cos,
            y: self.centre.y - radius * cos + lane * sin,
        }
    }

    /// The angle of the middle of the gap of `ring` that is nearest to
    /// angle `t`. The nodes of a ring stand at equal angles, so each gap is
    /// half a step past a node. A tie goes to the first node in the ring.
    fn gap(&self, ring: usize, t: f64) -> f64 {
        let members = &self.rings[ring];
        let half = 0.5 / real(members.len());
        members
            .iter()
            .map(|&node| (self.angle[node] + half).rem_euclid(1.0))
            .min_by(|x, y| shortest(x - t).abs().total_cmp(&shortest(y - t).abs()))
            .unwrap_or(t)
    }

    /// The loop of `node` to itself with the number `nth`, and how far it
    /// reaches from the middle of the box: three sides of a rectangle on the
    /// outer side of the box, along its radius. Each next loop is wider, and
    /// reaches further than `after`, the reach of the loop before, so it is
    /// around that loop. The loop reaches far enough past the box for its
    /// label, and stops short of the next ring.
    fn looped(
        &self,
        node: usize,
        nth: usize,
        after: f64,
        label: Option<Size>,
    ) -> (Vec<Point>, f64) {
        let r = &self.nodes[node];
        let level = self.level[node];
        let radius = self.radii[level];
        let (cos, sin) = turn(if radius > 0.0 { self.angle[node] } else { 0.0 });
        let (out, aside) = (Point { x: sin, y: -cos }, Point { x: cos, y: sin });
        let c = middle(r);
        // A narrow box shares its width out among its loops, so that they
        // stay apart.
        let nth = nth.min(LOOPS - 1);
        let wide = (LOOP_WIDE + LOOP_STEP * real(nth))
            .min((across(r, aside) - 1.0) * real(nth + 1) / real(LOOPS))
            .max(0.0);
        let label = label.map_or(0.0, |size| {
            across(
                &Rect {
                    x: 0.0,
                    y: 0.0,
                    width: size.width,
                    height: size.height,
                },
                out,
            ) + LABEL_PAD
        });
        let mut reach = (across(r, out) + LOOP_REACH + label).max(after + LOOP_STEP);
        // The loop stays inside the corridor outside its ring, so that its
        // label, no larger than half the ring gap, stays clear of the next
        // ring. Each loop leaves room there for the wider loops after it, so
        // that no two tops lie on one line.
        if level + 1 < self.radii.len() {
            let corridor = self.corridors[level];
            let room = LOOP_STEP * real(LOOPS - 1 - nth);
            reach = reach.min((corridor * corridor - wide * wide).sqrt() - radius - room);
        }
        let point = |side: f64, far: f64| Point {
            x: c.x + side * wide * aside.x + far * out.x,
            y: c.y + side * wide * aside.y + far * out.y,
        };
        let path = vec![
            leave(r, point(-1.0, 0.0), out),
            point(-1.0, reach),
            point(1.0, reach),
            leave(r, point(1.0, 0.0), out),
        ];
        (path, reach)
    }
}

/// The lanes of a route: how far it runs to the side of the middle of each
/// corridor and each gap, in the order that a link tries them. The node gap
/// keeps half of itself free on each side of the middle of a gap, so a lane
/// stays under that.
const LANES: [f64; 5] = [0.0, 5.0, -5.0, 10.0, -10.0];
/// How near a bend of a route may come to another line before the two seem
/// to join.
const NEAR: f64 = 4.0;
/// The least distance between the bends of two links that join the same two
/// nodes.
const APART: f64 = 12.0;
/// The distance from the middle of a box to each side of its first loop. The
/// rule of equal angles keeps a line this far from the radius clear of the
/// other boxes of the ring while it is under half the node gap.
const LOOP_WIDE: f64 = 10.0;
/// How much wider each next loop of a node is, and how much further it
/// reaches.
const LOOP_STEP: f64 = 5.0;
/// How many loops of one node are drawn apart. A further loop is drawn on
/// the last of them.
const LOOPS: usize = 3;
/// How far a loop reaches past its box, besides the room for its label, so
/// that its sides show between the box and the label.
const LOOP_REACH: f64 = 12.0;

/// The angles between `from` and `to` the short way round, at steps short
/// enough that no chord of the circle of `radius` comes more than 4 px inside
/// it. Neither end is in the list.
fn arc(from: f64, to: f64, radius: f64) -> impl Iterator<Item = f64> {
    let turns = shortest(to - from);
    // The sagitta of a chord over `x` radians is at most r x² / 8.
    let most = (32.0 / radius.max(1.0)).sqrt();
    let mut steps = 1;
    while turns.abs() * TAU / real(steps) > most {
        steps += 1;
    }
    (1..steps).map(move |k| from + turns * real(k) / real(steps))
}

/// The distance from the middle of `r` to its border along `direction`, a
/// unit vector, or across it: half the width of `r` seen from the side.
fn across(r: &Rect, direction: Point) -> f64 {
    direction.x.abs() * r.width / 2.0 + direction.y.abs() * r.height / 2.0
}

/// The point where the line from `from`, inside `r`, along `direction`
/// leaves `r`.
fn leave(r: &Rect, from: Point, direction: Point) -> Point {
    let reach = |low: f64, high: f64, start: f64, d: f64| {
        if d > 0.0 {
            (high - start) / d
        } else if d < 0.0 {
            (low - start) / d
        } else {
            f64::INFINITY
        }
    };
    let s = reach(r.x, r.x + r.width, from.x, direction.x).min(reach(
        r.y,
        r.y + r.height,
        from.y,
        direction.y,
    ));
    Point {
        x: from.x + s * direction.x,
        y: from.y + s * direction.y,
    }
}

/// The least box that holds a path. A path with no point has an empty box
/// at the origin.
fn bounds(path: &[Point]) -> Rect {
    let Some(&first) = path.first() else {
        return Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        };
    };
    let (mut low, mut high) = (first, first);
    for p in path {
        low = Point {
            x: low.x.min(p.x),
            y: low.y.min(p.y),
        };
        high = Point {
            x: high.x.max(p.x),
            y: high.y.max(p.y),
        };
    }
    Rect {
        x: low.x,
        y: low.y,
        width: high.x - low.x,
        height: high.y - low.y,
    }
}

/// Two boxes come no further than `by` apart on either axis. A box of a
/// level or upright path has no height or no width, so this does not ask
/// for shared room as [`share`] does.
fn close(a: &Rect, b: &Rect, by: f64) -> bool {
    a.x <= b.x + b.width + by
        && b.x <= a.x + a.width + by
        && a.y <= b.y + b.height + by
        && b.y <= a.y + a.height + by
}

/// Each straight part of a path.
fn parts(path: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    path.windows(2).map(|pair| (pair[0], pair[1]))
}

/// A part of one path lies on a part of the other.
fn lies_on(one: &[Point], other: &[Point]) -> bool {
    // Two parts whose bounds are apart cannot lie on each other.
    parts(one).any(|p| {
        let around = bounds(&[p.0, p.1]);
        parts(other).any(|q| close(&around, &bounds(&[q.0, q.1]), 1.0) && lie_on(p, q))
    })
}

fn length(path: &[Point]) -> f64 {
    parts(path)
        .map(|(p, q)| diagonal(q.x - p.x, q.y - p.y))
        .sum()
}

/// The point at fraction `t` of the length of a path.
fn along(path: &[Point], t: f64) -> Point {
    let mut left = t * length(path);
    for (p, q) in parts(path) {
        let long = diagonal(q.x - p.x, q.y - p.y);
        if left <= long && long > 0.0 {
            let f = left / long;
            return Point {
                x: p.x + f * (q.x - p.x),
                y: p.y + f * (q.y - p.y),
            };
        }
        left -= long;
    }
    path.last().copied().unwrap_or(Point { x: 0.0, y: 0.0 })
}

/// The centre of the label of each link, at the first place on its line that
/// covers the fewest boxes, earlier labels and other lines, and each link
/// whose label covers one there.
///
/// With `fine`, a label that every entry of `PLACES` crowds gets the first
/// clear place of a finer list. The last number is how many boxes, labels and
/// lines the labels cover, with no pad: 0 when no label lies on anything.
fn labels(
    graph: &Graph,
    nodes: &[Rect],
    paths: &[Vec<Point>],
    fine: bool,
) -> (Vec<Option<Point>>, Vec<usize>, usize) {
    let mut placed: Vec<Rect> = Vec::new();
    let mut exact: Vec<Rect> = Vec::new();
    let mut crowded = Vec::new();
    let mut centres = Vec::with_capacity(paths.len());
    let reach: Vec<Rect> = paths.iter().map(|path| bounds(path)).collect();
    let mut covered = 0;
    // Finer fractions along a path, from the middle outward.
    let mut finer: Vec<usize> = (1..64).collect();
    finer.sort_by_key(|&k| (k.abs_diff(32), k));
    for (link, points) in paths.iter().enumerate() {
        let size = graph.labels.get(link).copied().flatten();
        let (Some(size), true) = (size, points.len() >= 2) else {
            centres.push(None);
            continue;
        };
        let at = |t: f64| along(points, t);
        let rect = |p: Point, pad: f64| Rect {
            x: p.x - size.width / 2.0 - pad,
            y: p.y - size.height / 2.0 - pad,
            width: size.width + 2.0 * pad,
            height: size.height + 2.0 * pad,
        };
        let cost = |p: Point, pad: f64, against: &[Rect]| {
            let around = rect(p, pad);
            let boxes = nodes.iter().filter(|r| share(&around, r)).count();
            let labels = against.iter().filter(|r| share(&around, r)).count();
            let lines = paths
                .iter()
                .zip(&reach)
                .enumerate()
                .filter(|&(other, (line, within))| {
                    other != link
                        && close(&around, within, 0.0)
                        && parts(line).any(|(p, q)| meets(p, q, &around))
                })
                .count();
            boxes + labels + lines
        };
        let (_, mut best, mut covers) = PLACES
            .iter()
            .enumerate()
            .map(|(k, &t)| {
                let p = at(t);
                (k, p, cost(p, LABEL_PAD, &placed))
            })
            .min_by_key(|&(k, _, covers)| (covers, k))
            .expect("the list of places is not empty");
        if fine && covers > 0 {
            for (pad, against) in [(LABEL_PAD, placed.as_slice()), (1.0, exact.as_slice())] {
                if let Some(clean) = finer
                    .iter()
                    .map(|&k| at(real(k) / 64.0))
                    .find(|&p| cost(p, pad, against) == 0)
                {
                    best = clean;
                    covers = 0;
                    break;
                }
            }
        }
        if covers > 0 {
            crowded.push(link);
        }
        covered += cost(best, 0.0, &exact);
        placed.push(rect(best, LABEL_PAD));
        exact.push(rect(best, 0.0));
        centres.push(Some(best));
    }
    (centres, crowded, covered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_runs_on_the_corridor_of_its_side() {
        // A hub and four nodes on a ring of radius 200 around it, at the
        // top, the right, the bottom and the left.
        let angle = vec![0.0, 0.0, 0.25, 0.5, 0.75];
        let nodes: Vec<Rect> = angle
            .iter()
            .enumerate()
            .map(|(i, &t)| {
                let radius = if i == 0 { 0.0 } else { 200.0 };
                let (cos, sin) = turn(t);
                Rect {
                    x: radius * sin - 40.0,
                    y: -radius * cos - 18.0,
                    width: 80.0,
                    height: 36.0,
                }
            })
            .collect();
        let (radii, rings, level) = (
            vec![0.0, 200.0],
            vec![vec![0], vec![1, 2, 3, 4]],
            vec![0, 1, 1, 1, 1],
        );
        let plan = Plan {
            centre: Point { x: 0.0, y: 0.0 },
            radii: &radii,
            corridors: vec![80.0, 300.0],
            rings: &rings,
            level: &level,
            angle: &angle,
            nodes: &nodes,
        };
        for (side, corridor) in [(Side::Inside, 80.0), (Side::Outside, 300.0)] {
            let lane = 5.0;
            let path = plan
                .route(1, 3, side, lane)
                .expect("the lane meets both boxes");
            // From the top node to the bottom node, half way round the
            // corridor, so every point but the two ends is on it.
            let middle = &path[1..path.len() - 1];
            assert!(middle.len() > 2, "{path:?}");
            for p in middle {
                let off = diagonal(p.x, p.y) - (corridor + lane);
                // A corner is moved the lane to the side, and a chord comes
                // at most 4 px inside the circle.
                assert!(off.abs() < 4.1, "{p:?} is {off} px off the corridor");
            }
            for (p, q) in parts(&path) {
                for r in &nodes {
                    assert!(inside(p, q, r).is_none(), "{side:?} route crosses a box");
                }
            }
        }
    }

    #[test]
    fn turn_matches_the_platform_sine_and_cosine() {
        for step in 0..=1000 {
            let t = real(step) / 1000.0;
            let (cos, sin) = turn(t);
            assert!((cos - (t * TAU).cos()).abs() < 1e-15, "cos at {t}");
            assert!((sin - (t * TAU).sin()).abs() < 1e-15, "sin at {t}");
        }
    }

    #[test]
    fn mean_takes_the_short_way_round() {
        let m = mean(&[0.95, 0.05]).expect("two angles");
        assert!(shortest(m).abs() < 1e-12, "{m}");
        assert_eq!(mean(&[]), None);
    }

    #[test]
    fn chain_puts_linked_nodes_side_by_side() {
        // 0 - 2 and 2 - 3 are links; 1 is alone.
        let neighbours = vec![vec![2], vec![], vec![0, 3], vec![2]];
        assert_eq!(chain(&[0, 1, 2, 3], &neighbours), vec![2, 0, 3, 1]);
    }

    #[test]
    fn a_line_leaves_the_box_on_its_border() {
        let r = Rect {
            x: 0.0,
            y: 0.0,
            width: 40.0,
            height: 20.0,
        };
        let p = leave(&r, Point { x: 20.0, y: 10.0 }, Point { x: 80.0, y: 0.0 });
        assert_eq!(p, Point { x: 40.0, y: 10.0 });
    }
}
