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
//! A link is a straight line between the borders of its two boxes. Its label
//! is centred on the line, at the first of a fixed list of places that covers
//! no box, no earlier label and no other line.
//!
//! The solver uses sums, products, quotients and square roots only. The sine
//! and the cosine are series of products, because the platform functions can
//! differ in the last bit, so the same graph gives the same bits on every
//! machine. The solver iterates no hash map and searches a fixed number of
//! times.

use std::cmp::Reverse;
use std::f64::consts::TAU;

use super::real;
use crate::overlap::{meets, share};
use crate::scene::{Point, Rect};
use crate::text::Size;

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
    /// Ring 0 is the innermost. A higher ring is further out.
    pub ring: usize,
}

/// Where everything is. Each list has the order of its list in the [`Graph`].
///
/// The top left corner of the boxes is at `0, 0`. A label can pass that
/// corner when its line runs near the edge of the picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// The point that every ring is around.
    pub centre: Point,
    /// The radius of each ring, from ring 0 to the highest ring of a node. A
    /// ring with no node takes no room: its radius is the radius of the ring
    /// inside it.
    pub radii: Vec<f64>,
    /// The box of each node. The centre of a box is on the circle of its ring.
    pub nodes: Vec<Rect>,
    /// The path of each link, from the border of its first box to the border
    /// of its second box. A link from a node to itself has no path.
    pub paths: Vec<Vec<Point>>,
    /// The centre of the label of each link that has a label and a path. It
    /// is on the path.
    pub labels: Vec<Option<Point>>,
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
    let rings = rings(graph);
    let neighbours = neighbours(graph);
    let radii = radii(graph, &rings);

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
            if radii[r] > 0.0 {
                arrange(graph, &rings[r], &neighbours, &radii, sweep, &mut angle);
            }
        }
    }

    let mut nodes: Vec<Rect> = graph
        .nodes
        .iter()
        .zip(&angle)
        .map(|(node, &t)| {
            let (cos, sin) = turn(t);
            let radius = radii[node.ring];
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
    let centre = Point { x: -left, y: -top };

    let paths: Vec<Vec<Point>> = graph
        .links
        .iter()
        .map(|&(a, b)| path(&nodes[a], &nodes[b]))
        .collect();
    let labels = labels(graph, &nodes, &paths);
    Layout {
        centre,
        radii,
        nodes,
        paths,
        labels,
    }
}

/// The nodes of each ring, in the order of the graph.
fn rings(graph: &Graph) -> Vec<Vec<usize>> {
    let highest = graph.nodes.iter().map(|node| node.ring).max();
    let mut rings = vec![Vec::new(); highest.map_or(0, |ring| ring + 1)];
    for (index, node) in graph.nodes.iter().enumerate() {
        rings[node.ring].push(index);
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

/// The radius of each ring.
fn radii(graph: &Graph, rings: &[Vec<usize>]) -> Vec<f64> {
    let label = graph
        .labels
        .iter()
        .flatten()
        .map(|size| diagonal(size.width, size.height) + 2.0 * LABEL_PAD)
        .fold(0.0, f64::max);
    let gap = RING_GAP.max(label);
    let mut radii = Vec::with_capacity(rings.len());
    // The radius and the largest half diagonal of the last ring with a node.
    let mut inner: Option<(f64, f64)> = None;
    for members in rings {
        let half = members
            .iter()
            .map(|&i| diagonal(graph.nodes[i].width, graph.nodes[i].height) / 2.0)
            .fold(0.0, f64::max);
        let radius = if members.is_empty() {
            inner.map_or(0.0, |(radius, _)| radius)
        } else {
            // Two neighbouring centres at equal angles are a chord of
            // 2 r sin(π / n) apart. Boxes whose half diagonals and a gap fit
            // in that chord cannot overlap.
            let around = if members.len() < 2 {
                0.0
            } else {
                let (_, sin) = turn(0.5 / real(members.len()));
                (2.0 * half + NODE_GAP) / (2.0 * sin)
            };
            let out = inner.map_or(0.0, |(radius, inside)| radius + inside + half + gap);
            around.max(out)
        };
        if !members.is_empty() {
            inner = Some((radius, half));
        }
        radii.push(radius);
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
    graph: &Graph,
    members: &[usize],
    neighbours: &[Vec<usize>],
    radii: &[f64],
    sweep: Sweep,
    angle: &mut [f64],
) {
    let ring = |node: usize| graph.nodes[node].ring;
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
    sorted.sort_by(|(a, x), (b, y)| x.total_cmp(y).then(angle[*a].total_cmp(&angle[*b])));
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
/// ten terms of each series are exact to the last bit of an `f64`.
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

/// The straight line between the centres of two boxes, cut at their borders.
/// A box to itself has no line.
fn path(a: &Rect, b: &Rect) -> Vec<Point> {
    let (from, to) = (middle(a), middle(b));
    if from == to {
        return Vec::new();
    }
    vec![border(a, to), border(b, from)]
}

/// The point where the line from the centre of `r` towards `towards` leaves
/// `r`.
fn border(r: &Rect, towards: Point) -> Point {
    let centre = middle(r);
    let (dx, dy) = (towards.x - centre.x, towards.y - centre.y);
    let reach = |half: f64, d: f64| {
        if d == 0.0 {
            f64::INFINITY
        } else {
            half / d.abs()
        }
    };
    let s = reach(r.width / 2.0, dx).min(reach(r.height / 2.0, dy));
    Point {
        x: centre.x + s * dx,
        y: centre.y + s * dy,
    }
}

/// The centre of the label of each link, at the first place on its line that
/// covers the fewest boxes, earlier labels and other lines.
fn labels(graph: &Graph, nodes: &[Rect], paths: &[Vec<Point>]) -> Vec<Option<Point>> {
    let mut placed: Vec<Rect> = Vec::new();
    let mut centres = Vec::with_capacity(paths.len());
    for (link, points) in paths.iter().enumerate() {
        let size = graph.labels.get(link).copied().flatten();
        let (Some(size), [a, b]) = (size, points.as_slice()) else {
            centres.push(None);
            continue;
        };
        let at = |t: f64| Point {
            x: a.x + t * (b.x - a.x),
            y: a.y + t * (b.y - a.y),
        };
        let rect = |p: Point| Rect {
            x: p.x - size.width / 2.0 - LABEL_PAD,
            y: p.y - size.height / 2.0 - LABEL_PAD,
            width: size.width + 2.0 * LABEL_PAD,
            height: size.height + 2.0 * LABEL_PAD,
        };
        let cost = |p: Point| {
            let around = rect(p);
            let boxes = nodes.iter().filter(|r| share(&around, r)).count();
            let labels = placed.iter().filter(|r| share(&around, r)).count();
            let lines = paths
                .iter()
                .enumerate()
                .filter(|&(other, line)| other != link && line.len() == 2)
                .filter(|(_, line)| meets(line[0], line[1], &around))
                .count();
            boxes + labels + lines
        };
        let best = PLACES
            .iter()
            .map(|&t| at(t))
            .enumerate()
            .min_by_key(|&(k, p)| (cost(p), k))
            .map_or(at(0.5), |(_, p)| p);
        placed.push(rect(best));
        centres.push(Some(best));
    }
    centres
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn a_border_point_is_on_the_box() {
        let r = Rect {
            x: 0.0,
            y: 0.0,
            width: 40.0,
            height: 20.0,
        };
        let p = border(&r, Point { x: 100.0, y: 10.0 });
        assert_eq!(p, Point { x: 40.0, y: 10.0 });
    }
}
