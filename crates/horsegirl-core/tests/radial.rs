//! The radial solver on the reference file, and its invariants on random
//! graphs.
//!
//! `radial.positions` holds every position that the solver gives for the
//! reference file drawn around Payments. CI runs this test on each target, so
//! the file also proves that each target gives the same numbers. To accept a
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
use horsegirl_core::scene::{Placement, Point, Rect, Scene, build};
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
        .filter(|s| s.role == horsegirl_core::scene::Role::Label && s.of.len() == 2)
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

#[test]
fn the_positions_of_the_reference_are_the_same_on_every_target() {
    let ringed = ringed(CHECKOUT, "Payments");
    let picture = layout(&ringed.graph);
    let mut out = String::new();
    let p = |p: Point| format!("{:?} {:?}", p.x, p.y);
    writeln!(out, "centre {}", p(picture.centre)).unwrap();
    for (ring, radius) in &picture.radii {
        writeln!(out, "ring {ring} {radius:?}").unwrap();
    }
    for (&thing, r) in ringed.things.iter().zip(&picture.nodes) {
        let name = &ringed.model.things[thing].name;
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

#[test]
fn random_graphs_keep_every_invariant() {
    let mut random = Random(0x0080_5eed);
    for round in 0..400 {
        let graph = random_graph(&mut random);
        let picture = layout(&graph);
        assert_eq!(
            picture,
            layout(&graph),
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
        crowded_is_true(&graph, &picture, round);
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
        // A path runs between the borders of its boxes, and a label is on it.
        for (k, &(a, b)) in graph.links.iter().enumerate() {
            let path = &picture.paths[k];
            if a == b {
                assert!(path.is_empty() && picture.labels[k].is_none());
                continue;
            }
            assert_eq!(path.len(), 2, "round {round}: a straight line");
            let labelled = graph.labels.get(k).copied().flatten().is_some();
            assert_eq!(picture.labels[k].is_some(), labelled, "round {round}");
            if let Some(c) = picture.labels[k] {
                let along = distance(path[0], c) + distance(c, path[1]);
                let off = along - distance(path[0], path[1]);
                assert!(off.abs() < 1e-6, "round {round}: a label is off its line");
            }
        }
    }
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
            if other != k && path.len() == 2 {
                assert!(
                    !crosses(path[0], path[1], &label),
                    "round {round}: line {other} crosses label {k}"
                );
            }
        }
    }
}

/// The line from `a` to `b` passes through the inside of `r`.
fn crosses(a: Point, b: Point, r: &Rect) -> bool {
    let (mut first, mut last) = (0.0_f64, 1.0_f64);
    let axes = [
        (a.x, b.x - a.x, r.x, r.x + r.width),
        (a.y, b.y - a.y, r.y, r.y + r.height),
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
    last - first > 1e-9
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
