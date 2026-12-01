//! The radial solver on the reference file, and its invariants on random
//! graphs.
//!
//! `radial.positions` holds every position that the solver gives for the
//! reference file drawn around Payments, for a graph with a loop, a two-way
//! link and a link past a box, and for a random graph whose links follow
//! routes along the corridors. CI runs this test on each target, so the file
//! also proves that each target gives the same numbers. To accept a
//! change, run:
//!
//! ```sh
//! HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test radial
//! ```
//!
//! Read the diff before you commit it.

use std::collections::VecDeque;
use std::fmt::Write as _;

use horsegirl_core::layout::radial::{Graph, Layout, Node, layout};
use horsegirl_core::lens::{BOX_HEIGHT, NAME_PAD};
use horsegirl_core::model::{Model, lower};
use horsegirl_core::overlap::overlaps;
use horsegirl_core::scene::{Placement, Point, Rect, Role, Scene, build};
use horsegirl_core::syntax::parse;
use horsegirl_core::text::{Size, Style, measure};

const STYLE: Style = Style { size: 14.0 };
const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const POSITIONS: &str = include_str!("radial.positions");

/// The reference model with no groups, ringed by hops from `focus` along
/// links in either direction, as the rings lens will bind it. A thing that
/// no path reaches is left out.
struct Ringed {
    model: Model,
    /// The thing of each node of the graph.
    things: Vec<usize>,
    graph: Graph,
}

fn ringed(source: &str, focus: &str) -> Ringed {
    let mut model = lower(&parse(source).tree);
    for thing in &mut model.things {
        thing.parent = None;
    }
    let start = model
        .things
        .iter()
        .position(|thing| thing.name == focus)
        .expect("the focus is a thing");
    let mut hops = vec![None; model.things.len()];
    hops[start] = Some(0);
    let mut queue = VecDeque::from([start]);
    while let Some(thing) = queue.pop_front() {
        for link in &model.links {
            let other = match (link.from == thing, link.to == thing) {
                (true, _) => link.to,
                (_, true) => link.from,
                _ => continue,
            };
            if hops[other].is_none() {
                hops[other] = hops[thing].map(|h: usize| h + 1);
                queue.push_back(other);
            }
        }
    }
    let things: Vec<usize> = (0..model.things.len())
        .filter(|&t| hops[t].is_some())
        .collect();
    let node = |t: usize| things.iter().position(|&n| n == t);
    let graph = Graph {
        nodes: things
            .iter()
            .map(|&t| Node {
                width: measure(&model.things[t].name, STYLE).width + 2.0 * NAME_PAD,
                height: BOX_HEIGHT,
                ring: hops[t].expect("a reached thing"),
            })
            .collect(),
        links: model
            .links
            .iter()
            .filter_map(|link| Some((node(link.from)?, node(link.to)?)))
            .collect(),
        labels: model
            .links
            .iter()
            .filter(|link| node(link.from).is_some() && node(link.to).is_some())
            .map(|link| (!link.labels.is_empty()).then(|| measure(&link.labels.join(", "), STYLE)))
            .collect(),
    };
    Ringed {
        model,
        things,
        graph,
    }
}

fn scene(ringed: &Ringed, picture: &Layout) -> Scene {
    let model = &ringed.model;
    let mut placement = Placement {
        things: vec![None; model.things.len()],
        links: vec![Vec::new(); model.links.len()],
        labels: vec![None; model.links.len()],
        ..Placement::default()
    };
    for (&thing, rect) in ringed.things.iter().zip(&picture.nodes) {
        placement.things[thing] = Some(*rect);
    }
    let drawn =
        model.links.iter().enumerate().filter(|(_, link)| {
            ringed.things.contains(&link.from) && ringed.things.contains(&link.to)
        });
    for (k, (index, _)) in drawn.enumerate() {
        placement.links[index].clone_from(&picture.paths[k]);
        placement.labels[index] = picture.labels[k];
    }
    build(model, &placement, STYLE)
}

fn middle(r: &Rect) -> Point {
    Point {
        x: r.x + r.width / 2.0,
        y: r.y + r.height / 2.0,
    }
}

fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

#[test]
fn the_reference_draws_around_payments_with_no_overlap() {
    let ringed = ringed(CHECKOUT, "Payments");
    let picture = layout(&ringed.graph);
    let payments = ringed
        .things
        .iter()
        .position(|&t| ringed.model.things[t].name == "Payments")
        .expect("Payments is placed");
    assert_eq!(middle(&picture.nodes[payments]), picture.centre);
    assert_eq!(
        picture.radii.len(),
        4,
        "Payments is 3 hops from Email provider"
    );

    let scene = scene(&ringed, &picture);
    let labels = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Label && s.of.len() == 2)
        .count();
    assert_eq!(labels, 7, "each labelled link draws its label");
    // Empty of every kind, so of `Labels` too.
    let found: Vec<String> = overlaps(&scene)
        .iter()
        .map(|o| o.describe(&scene))
        .collect();
    assert!(found.is_empty(), "{found:#?}");
    assert!(picture.crowded.is_empty(), "{:?}", picture.crowded);
}

/// A hub with four things on the ring around it. `North` links to itself,
/// `South` and `West` link both ways, and `North -> South` joins two things
/// of one ring whose straight line passes the box of the hub.
const AWKWARD: &str = "\
Hub -> North, East, South, West
North -> North: retry
South -> West: ask
West -> South: answer
North -> South: hand over
";

#[test]
fn a_loop_a_two_way_link_and_a_link_past_a_box_draw_with_no_overlap() {
    let ringed = ringed(AWKWARD, "Hub");
    let picture = layout(&ringed.graph);
    let node = |name: &str| {
        ringed
            .things
            .iter()
            .position(|&t| ringed.model.things[t].name == name)
            .expect("the thing is placed")
    };
    let (north, south) = (node("North"), node("South"));
    // The straight line from North to South crosses a box that is not its
    // own, so the graph tests a link past a box.
    let (from, to) = (middle(&picture.nodes[north]), middle(&picture.nodes[south]));
    let past = picture
        .nodes
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != north && i != south)
        .any(|(_, r)| crosses(from, to, r));
    assert!(past, "the straight line from North to South passes a box");

    let scene = scene(&ringed, &picture);
    let drawn = |of: [&str; 2]| {
        scene
            .shapes
            .iter()
            .filter(|s| s.of == of)
            .map(|s| s.role)
            .collect::<Vec<_>>()
    };
    assert_eq!(drawn(["North", "North"]), [Role::Link, Role::Label]);
    assert_eq!(drawn(["South", "West"]), [Role::Link, Role::Label]);
    assert_eq!(drawn(["West", "South"]), [Role::Link, Role::Label]);
    assert_eq!(drawn(["North", "South"]), [Role::Link, Role::Label]);
    let found: Vec<String> = overlaps(&scene)
        .iter()
        .map(|o| o.describe(&scene))
        .collect();
    assert!(found.is_empty(), "{found:#?}");
    assert!(picture.crowded.is_empty(), "{:?}", picture.crowded);

    // North -> South bends, and no bend touches another line, where the two
    // would seem to join.
    let k = ringed
        .graph
        .links
        .iter()
        .position(|&l| l == (north, south))
        .expect("North -> South is a link");
    let path = &picture.paths[k];
    assert!(path.len() > 2, "North -> South bends");
    for &bend in &path[1..path.len() - 1] {
        for (j, other) in picture.paths.iter().enumerate() {
            for (p, q) in parts(other).filter(|_| j != k) {
                let near = to_line(bend, p, q);
                assert!(near >= 4.0, "a bend is {near} px from link {j}");
            }
        }
    }
}

/// The distance from `p` to the line from `a` to `b`.
fn to_line(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let long = dx * dx + dy * dy;
    let t = if long == 0.0 {
        0.0
    } else {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / long).clamp(0.0, 1.0)
    };
    distance(
        p,
        Point {
            x: a.x + t * dx,
            y: a.y + t * dy,
        },
    )
}

#[test]
fn links_both_ways_bend_apart_by_the_room_their_labels_need() {
    let node = |width| Node {
        width,
        height: BOX_HEIGHT,
        ring: 1,
    };
    let label = Size {
        width: 60.0,
        height: 18.0,
    };
    for labels in [Vec::new(), vec![Some(label), Some(label)]] {
        let picture = layout(&Graph {
            nodes: vec![node(80.0), node(120.0)],
            links: vec![(0, 1), (1, 0)],
            labels: labels.clone(),
        });
        let (there, back) = (&picture.paths[0], &picture.paths[1]);
        assert_eq!((there.len(), back.len()), (3, 3), "each bends once");
        let (from, to) = (middle(&picture.nodes[0]), middle(&picture.nodes[1]));
        let long = distance(from, to);
        let normal = Point {
            x: -(to.y - from.y) / long,
            y: (to.x - from.x) / long,
        };
        let side = |p: Point| (p.x - from.x) * normal.x + (p.y - from.y) * normal.y;
        let (one, other) = (side(there[1]), side(back[1]));
        assert!(one * other < 0.0, "the two bend to opposite sides");
        // The bends stand either side of the middle, equally far.
        assert!((one + other).abs() < 1e-9, "{one} {other}");
        // 12 px apart, or the label across the line and 4 px on each side.
        let room = if labels.is_empty() {
            12.0
        } else {
            let across = normal.x.abs() * label.width / 2.0 + normal.y.abs() * label.height / 2.0;
            2.0 * (across + 4.0)
        };
        assert!(
            ((one - other).abs() - room).abs() < 1e-9,
            "the bends are {} apart, not {room}",
            (one - other).abs()
        );
    }
}

#[test]
fn the_positions_of_the_reference_are_the_same_on_every_target() {
    let mut out = String::new();
    for (title, source, focus) in [
        ("the reference", CHECKOUT, "Payments"),
        (
            "a loop, a two-way link and a link past a box",
            AWKWARD,
            "Hub",
        ),
    ] {
        let ringed = ringed(source, focus);
        let names: Vec<String> = ringed
            .things
            .iter()
            .map(|&t| ringed.model.things[t].name.clone())
            .collect();
        positions(&mut out, title, &layout(&ringed.graph), &names);
    }
    // A graph whose links bend round boxes, so that the routes along the
    // corridors and the loops are the same on every target too.
    let graph = ringed_graph(&mut Random(ROUTED), 16);
    let picture = layout(&graph);
    assert!(picture.paths.iter().any(|path| path.len() > 4), "a route");
    let names: Vec<String> = (0..graph.nodes.len()).map(|n| n.to_string()).collect();
    positions(&mut out, "a graph ringed by hops", &picture, &names);
    if std::env::var_os("HORSEGIRL_BLESS").is_some() {
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/radial.positions"),
            &out,
        )
        .unwrap();
        return;
    }
    assert_eq!(out, POSITIONS, "run with HORSEGIRL_BLESS=1 to accept");
}

/// The seed of a graph ringed by hops whose links follow routes.
const ROUTED: u64 = 0x0257_0014;

/// Writes every position of `picture` under `title`.
fn positions(out: &mut String, title: &str, picture: &Layout, names: &[String]) {
    let p = |p: Point| format!("{:?} {:?}", p.x, p.y);
    writeln!(out, "# {title}").unwrap();
    writeln!(out, "centre {}", p(picture.centre)).unwrap();
    for (ring, radius) in &picture.radii {
        writeln!(out, "ring {ring} {radius:?}").unwrap();
    }
    for (name, r) in names.iter().zip(&picture.nodes) {
        writeln!(
            out,
            "node {name}: {:?} {:?} {:?} {:?}",
            r.x, r.y, r.width, r.height
        )
        .unwrap();
    }
    for (k, (path, label)) in picture.paths.iter().zip(&picture.labels).enumerate() {
        let points: Vec<String> = path.iter().map(|&q| p(q)).collect();
        let label = label.map_or("-".to_owned(), p);
        writeln!(out, "link {k}: {} label {label}", points.join(" | ")).unwrap();
    }
}

#[test]
fn a_node_stands_nearer_its_own_hub_than_the_other_hub() {
    // A centre, two hubs on ring 1, and three leaves of each hub on ring 2,
    // listed so that the leaves of the two hubs alternate in the graph.
    let node = |ring| Node {
        width: 80.0,
        height: 36.0,
        ring,
    };
    let mut nodes = vec![node(0), node(1), node(1)];
    let mut links = vec![(0, 1), (0, 2)];
    for leaf in 0..6 {
        nodes.push(node(2));
        links.push((1 + leaf % 2, 3 + leaf));
    }
    let picture = layout(&Graph {
        nodes,
        links: links.clone(),
        labels: Vec::new(),
    });
    for &(hub, leaf) in &links[2..] {
        let other = 3 - hub;
        let at = |i: usize| middle(&picture.nodes[i]);
        assert!(
            distance(at(leaf), at(hub)) < distance(at(leaf), at(other)),
            "leaf {leaf} is nearer hub {other} than its own hub {hub}"
        );
    }
}

/// A fixed-seed generator, so a failure repeats.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap()
    }

    fn size(&mut self, low: usize, high: usize) -> f64 {
        f64::from(u32::try_from(low + self.below(high - low)).unwrap())
    }
}

fn random_graph(random: &mut Random) -> Graph {
    let count = 1 + random.below(24);
    let rings = 1 + random.below(5);
    let nodes: Vec<Node> = (0..count)
        .map(|_| Node {
            width: random.size(30, 200),
            height: random.size(20, 60),
            ring: random.below(rings),
        })
        .collect();
    let links: Vec<(usize, usize)> = (0..random.below(count * 2 + 1))
        .map(|_| (random.below(count), random.below(count)))
        .collect();
    let labels = links
        .iter()
        .map(|_| {
            (random.below(2) == 0).then(|| Size {
                width: random.size(10, 160),
                height: 18.0,
            })
        })
        .collect();
    Graph {
        nodes,
        links,
        labels,
    }
}

fn share(a: &Rect, b: &Rect) -> bool {
    let wide = f64::min(a.x + a.width, b.x + b.width) - f64::max(a.x, b.x);
    let high = f64::min(a.y + a.height, b.y + b.height) - f64::max(a.y, b.y);
    wide > 0.01 && high > 0.01
}

/// A random graph whose rings are the hops from node 0, as the rings lens
/// gives them. A node that no path reaches is on a ring of its own outside.
/// Each link joins two rings next to each other or one ring, so this graph
/// tests chords of a ring, which `random_graph` gives less often.
fn ringed_graph(random: &mut Random, count: usize) -> Graph {
    let links: Vec<(usize, usize)> = (0..count * 3 / 2)
        .map(|_| (random.below(count), random.below(count)))
        .collect();
    let mut hops = vec![None; count];
    hops[0] = Some(0);
    let mut queue = VecDeque::from([0]);
    while let Some(node) = queue.pop_front() {
        for &(a, b) in &links {
            let other = match (a == node, b == node) {
                (true, _) => b,
                (_, true) => a,
                _ => continue,
            };
            if hops[other].is_none() {
                hops[other] = hops[node].map(|h: usize| h + 1);
                queue.push_back(other);
            }
        }
    }
    let outside = hops.iter().flatten().max().map_or(0, |h| h + 1);
    let nodes = hops
        .iter()
        .map(|hop| Node {
            width: random.size(60, 180),
            height: BOX_HEIGHT,
            ring: hop.unwrap_or(outside),
        })
        .collect();
    let labels = links
        .iter()
        .map(|_| {
            (random.below(2) == 0).then(|| Size {
                width: random.size(20, 120),
                height: 18.0,
            })
        })
        .collect();
    Graph {
        nodes,
        links,
        labels,
    }
}

#[test]
fn random_graphs_keep_every_invariant() {
    let mut random = Random(0x0080_5eed);
    for round in 0..400 {
        keeps_every_invariant(&random_graph(&mut random), round);
    }
}

#[test]
fn graphs_ringed_by_hops_keep_every_invariant() {
    let mut random = Random(0x0257_5eed);
    for round in 0..120 {
        let count = [8, 16, 32, 48][round % 4];
        keeps_every_invariant(&ringed_graph(&mut random, count), round);
    }
}

fn keeps_every_invariant(graph: &Graph, round: usize) {
    let picture = layout(graph);
    assert_eq!(
        picture,
        layout(graph),
        "round {round}: same graph, same picture"
    );

    // Every box is on the circle of its ring.
    for (node, rect) in graph.nodes.iter().zip(&picture.nodes) {
        let (_, radius) = picture
            .radii
            .iter()
            .find(|&&(ring, _)| ring == node.ring)
            .expect("each ring of a node has a radius");
        let off = distance(middle(rect), picture.centre) - radius;
        assert!(
            off.abs() < 1e-6,
            "round {round}: a box is {off} off its ring"
        );
    }
    // No two boxes overlap.
    for (i, a) in picture.nodes.iter().enumerate() {
        for b in &picture.nodes[i + 1..] {
            assert!(!share(a, b), "round {round}: two boxes overlap");
        }
    }
    // A ring with a node is further out than every ring inside it.
    for pair in picture.radii.windows(2) {
        let ((inside, small), (ring, large)) = (pair[0], pair[1]);
        assert!(inside < ring, "round {round}: rings out of order");
        assert!(large > small, "round {round}: ring {ring} is not outside");
    }
    for node in &graph.nodes {
        assert!(picture.radii.iter().any(|&(ring, _)| ring == node.ring));
    }
    crowded_is_true(graph, &picture, round);
    // The boxes start at the origin.
    let left = picture
        .nodes
        .iter()
        .map(|r| r.x)
        .fold(f64::INFINITY, f64::min);
    let top = picture
        .nodes
        .iter()
        .map(|r| r.y)
        .fold(f64::INFINITY, f64::min);
    assert!(left.abs() < 1e-9 && top.abs() < 1e-9, "round {round}");
    // Every link, a loop too, has a path from the border of its first box
    // to the border of its second, and a label is on it.
    for (k, &(a, b)) in graph.links.iter().enumerate() {
        let path = &picture.paths[k];
        assert!(path.len() >= 2, "round {round}: link {k} has no path");
        let (first, last) = (path[0], path[path.len() - 1]);
        assert!(on_border(first, &picture.nodes[a]), "round {round}: {k}");
        assert!(on_border(last, &picture.nodes[b]), "round {round}: {k}");
        let labelled = graph.labels.get(k).copied().flatten().is_some();
        assert_eq!(picture.labels[k].is_some(), labelled, "round {round}");
        if let Some(c) = picture.labels[k] {
            let off = parts(path)
                .map(|(p, q)| distance(p, c) + distance(c, q) - distance(p, q))
                .fold(f64::INFINITY, f64::min);
            assert!(off < 1e-6, "round {round}: a label is off its path");
        }
    }
    // No line crosses a box, not even a box of its own ends.
    for (k, path) in picture.paths.iter().enumerate() {
        for (p, q) in parts(path) {
            for (n, r) in picture.nodes.iter().enumerate() {
                assert!(!crosses(p, q, r), "round {round}: link {k} crosses box {n}");
            }
        }
    }
    // No two links lie on one line where the overlap detector forbids it:
    // two links between the same two nodes, such as `a -> b` and `b -> a`,
    // or two links with no end in common. The solver draws three loops of a
    // node apart and no more, so a node with more is left out.
    let loops = |n: usize| graph.links.iter().filter(|&&l| l == (n, n)).count();
    for (i, &(a, b)) in graph.links.iter().enumerate() {
        for (j, &(c, d)) in graph.links.iter().enumerate().skip(i + 1) {
            let same = (a, b) == (c, d) || (a, b) == (d, c);
            let apart = a != c && a != d && b != c && b != d;
            if (same || apart) && !(a == b && loops(a) > 3) {
                let on = parts(&picture.paths[i])
                    .any(|p| parts(&picture.paths[j]).any(|q| lie_on(p, q)));
                assert!(!on, "round {round}: links {i} and {j} lie on one line");
            }
        }
    }
}

/// Each straight part of a path.
fn parts(path: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    path.windows(2).map(|pair| (pair[0], pair[1]))
}

/// `p` is on the border of `r`.
fn on_border(p: Point, r: &Rect) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let within = |v: f64, low: f64, high: f64| low - 1e-6 <= v && v <= high + 1e-6;
    let across = within(p.x, r.x, r.x + r.width);
    let down = within(p.y, r.y, r.y + r.height);
    (across && (near(p.y, r.y) || near(p.y, r.y + r.height)))
        || (down && (near(p.x, r.x) || near(p.x, r.x + r.width)))
}

/// Two straight lines run along each other, as the overlap detector reads
/// it: level, at most 0.01 px apart, and sharing more than 0.01 px of
/// length.
fn lie_on(p: (Point, Point), q: (Point, Point)) -> bool {
    let (dx, dy) = (p.1.x - p.0.x, p.1.y - p.0.y);
    let length = dx.hypot(dy);
    if length == 0.0 {
        return false;
    }
    let along = |point: Point| ((point.x - p.0.x) * dx + (point.y - p.0.y) * dy) / length;
    let beside = |point: Point| ((point.x - p.0.x) * dy - (point.y - p.0.y) * dx).abs() / length;
    let (start, end) = (along(q.0).min(along(q.1)), along(q.0).max(along(q.1)));
    beside(q.0) <= 0.01 && beside(q.1) <= 0.01 && end.min(length) - start.max(0.0) > 0.01
}

/// A label that is not in [`Layout::crowded`] covers no box, no other label
/// and no other line. Each crowded link has a label.
fn crowded_is_true(graph: &Graph, picture: &Layout, round: usize) {
    assert!(
        picture.crowded.windows(2).all(|w| w[0] < w[1]),
        "round {round}"
    );
    let rect = |k: usize| {
        let size = graph.labels[k].expect("a placed label has a size");
        let c = picture.labels[k].expect("a placed label");
        Rect {
            x: c.x - size.width / 2.0,
            y: c.y - size.height / 2.0,
            width: size.width,
            height: size.height,
        }
    };
    let placed: Vec<usize> = (0..graph.links.len())
        .filter(|&k| picture.labels[k].is_some())
        .collect();
    for &k in &picture.crowded {
        assert!(placed.contains(&k), "round {round}: link {k} has no label");
    }
    for &k in placed.iter().filter(|k| !picture.crowded.contains(k)) {
        let label = rect(k);
        for node in &picture.nodes {
            assert!(!share(&label, node), "round {round}: label {k} on a box");
        }
        for &other in placed.iter().filter(|&&o| o != k) {
            // Two crowded labels may cover each other; one clean label never.
            assert!(
                !share(&label, &rect(other)) || picture.crowded.contains(&other),
                "round {round}: label {k} on label {other}"
            );
        }
        for (other, path) in picture.paths.iter().enumerate() {
            if other != k {
                assert!(
                    !parts(path).any(|(p, q)| crosses(p, q, &label)),
                    "round {round}: line {other} crosses label {k}"
                );
            }
        }
    }
}

/// The line from `a` to `b` passes through the inside of `r`, as the overlap
/// detector reads it: the inside is `r` less 0.01 px on each side, so a line
/// that only grazes a border is no collision.
fn crosses(a: Point, b: Point, r: &Rect) -> bool {
    const SLACK: f64 = 0.01;
    let (mut first, mut last) = (0.0_f64, 1.0_f64);
    let axes = [
        (a.x, b.x - a.x, r.x + SLACK, r.x + r.width - SLACK),
        (a.y, b.y - a.y, r.y + SLACK, r.y + r.height - SLACK),
    ];
    for (start, length, low, high) in axes {
        if length == 0.0 {
            if start <= low || start >= high {
                return false;
            }
        } else {
            let (one, other) = ((low - start) / length, (high - start) / length);
            first = first.max(one.min(other));
            last = last.min(one.max(other));
        }
    }
    first < last
}

#[test]
fn ring_numbers_take_room_by_their_order_only() {
    let node = |ring| Node {
        width: 80.0,
        height: 36.0,
        ring,
    };
    let near = layout(&Graph {
        nodes: vec![node(0), node(1), node(2)],
        links: vec![(0, 1), (1, 2)],
        labels: Vec::new(),
    });
    let far = layout(&Graph {
        nodes: vec![node(7), node(1_000_000_000), node(usize::MAX)],
        links: vec![(0, 1), (1, 2)],
        labels: Vec::new(),
    });
    assert_eq!(near.nodes, far.nodes);
    let radii: Vec<f64> = near.radii.iter().map(|&(_, r)| r).collect();
    assert_eq!(
        far.radii,
        vec![
            (7, radii[0]),
            (1_000_000_000, radii[1]),
            (usize::MAX, radii[2])
        ]
    );
}

#[test]
fn an_empty_graph_has_its_centre_at_the_origin() {
    let picture = layout(&Graph::default());
    assert!(picture.centre.x.is_sign_positive() && picture.centre.y.is_sign_positive());
    assert_eq!(picture.centre, Point { x: 0.0, y: 0.0 });
    assert!(picture.radii.is_empty() && picture.nodes.is_empty());
}
