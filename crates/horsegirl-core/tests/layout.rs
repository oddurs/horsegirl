//! The layered layout on the reference file and on the ten flow diagrams of
//! SPIKE-18, which are in `spikes/layered-layout/corpus`.
//!
//! `layout.positions` holds every position, path and label that the layout
//! gives for those eleven files. CI runs this test on Linux, on macOS and in WebAssembly, so
//! the file also proves that each target gives the same numbers. To accept a
//! change, run:
//!
//! ```sh
//! HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test layout
//! ```
//!
//! Read the diff before you commit it.

use std::fmt::Write as _;

use horsegirl_core::layout::{
    Direction, End, Graph, Group, Layout, Node, Options, Pin, Seed, Spacing, moved,
};
use horsegirl_core::lens;
use horsegirl_core::model::{Link, Model, Thing, lower};
use horsegirl_core::overlap::{self, Kind, overlaps};
use horsegirl_core::scene::{Point, Rect, Role, Scene, Unit, build};
use horsegirl_core::syntax::parse;
use horsegirl_core::text::{Style, measure};

const STYLE: Style = Style { size: 14.0 };

/// The spacings of the SVG picture.
const PX: Spacing = Spacing::PIXELS;

/// The layout of the SVG picture.
fn layout(graph: &Graph, seed: Option<&Seed>) -> Layout {
    horsegirl_core::layout::layout(graph, &Options::PIXELS, seed)
}

const POSITIONS: &str = include_str!("layout.positions");

macro_rules! spike {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!(
                "../../../spikes/layered-layout/corpus/",
                $name,
                ".horse"
            )),
        )
    };
}

/// The reference file, then the ten diagrams of the spike.
const DIAGRAMS: [(&str, &str); 11] = [
    ("checkout", include_str!("../../../examples/checkout.horse")),
    spike!("01-checkout"),
    spike!("02-ci-pipeline"),
    spike!("03-order-states"),
    spike!("04-data-pipeline"),
    spike!("05-sign-in"),
    spike!("06-cluster-request"),
    spike!("07-compiler"),
    spike!("08-module-deps"),
    spike!("09-incident"),
    spike!("10-platform"),
];

/// A file as the layout reads it, with the name of each node and group.
struct Flow {
    nodes: Vec<String>,
    groups: Vec<String>,
    graph: Graph,
    model: Model,
    /// The thing of each node, of each group and the model link of each link
    /// of the graph.
    node_ids: Vec<usize>,
    group_ids: Vec<usize>,
    link_ids: Vec<usize>,
}

/// Reads a file into the graph of its flow.
fn flow(source: &str) -> Flow {
    flow_of(lower(&parse(source).tree))
}

/// The graph of the flow of a model, as the flow lens binds it.
fn flow_of(model: Model) -> Flow {
    let bound = lens::bind(&model, &lens::FLOW, STYLE);
    let name = |&thing: &usize| model.things[thing].name.clone();
    Flow {
        nodes: bound.nodes.iter().map(name).collect(),
        groups: bound.groups.iter().map(name).collect(),
        graph: bound.graph,
        link_ids: bound.links,
        node_ids: bound.nodes,
        group_ids: bound.groups,
        model,
    }
}

/// The scene of a picture: what a backend draws and the overlap detector
/// reads.
fn scene(flow: &Flow, picture: &Layout) -> Scene {
    let bound = lens::Bound {
        graph: flow.graph.clone(),
        nodes: flow.node_ids.clone(),
        groups: flow.group_ids.clone(),
        links: flow.link_ids.clone(),
    };
    build(
        &flow.model,
        &lens::place(&flow.model, &bound, picture),
        STYLE,
    )
}

/// Every collision that the overlap detector finds in a picture, in words,
/// but for the kinds in `allowed`.
fn collisions(flow: &Flow, picture: &Layout, allowed: &[Kind]) -> Vec<String> {
    let scene = scene(flow, picture);
    let found = overlaps(&scene);
    let counted = found
        .iter()
        .filter(|overlap| !allowed.contains(&overlap.kind));
    counted.map(|overlap| overlap.describe(&scene)).collect()
}

/// Each link that passes through a group that holds neither of its ends, in
/// words.
fn through_groups(flow: &Flow, picture: &Layout) -> Vec<String> {
    let scene = scene(flow, picture);
    let found = overlaps(&scene);
    let through = found
        .iter()
        .filter(|overlap| overlap.kind == Kind::LinkThroughGroup);
    through.map(|overlap| overlap.describe(&scene)).collect()
}

/// Each label that sits on a line that another link uses too, in words. The
/// first list holds those whose other link joins the same two things the
/// other way round. Item 0147 draws such a pair on two lines, so that list
/// stays empty.
fn on_shared_lines(flow: &Flow, picture: &Layout) -> (Vec<String>, Vec<String>) {
    let scene = scene(flow, picture);
    let found = overlaps(&scene);
    let shared = found
        .iter()
        .filter(|overlap| overlap.kind == Kind::LabelOnSharedLine);
    let (back, other): (Vec<_>, Vec<_>) = shared.partition(|overlap| {
        let [label, link] = overlap.shapes.map(|index| &scene.shapes[index].of);
        label.iter().rev().eq(link.iter())
    });
    let words = |list: Vec<&overlap::Overlap>| list.iter().map(|o| o.describe(&scene)).collect();
    (words(back), words(other))
}

/// Each two links between the same two things that lie on each other where
/// one of the things has two links to itself or more, in words. The loops of
/// such a thing fill the right side of its box above and under the middle,
/// so the links leave it on one line and part only where they arrive.
fn pairs_at_loops(flow: &Flow, picture: &Layout) -> Vec<String> {
    let scene = scene(flow, picture);
    let links = || scene.shapes.iter().filter(|shape| shape.role == Role::Link);
    let loops = |name: &String| {
        links()
            .filter(|link| link.of.iter().all(|end| end == name))
            .count()
    };
    let found = overlaps(&scene);
    let at_loops = found.iter().filter(|overlap| {
        let [a, b] = overlap.shapes.map(|index| &scene.shapes[index].of);
        let same = a == b || a.iter().rev().eq(b.iter());
        overlap.kind == Kind::Links && same && a.iter().any(|name| loops(name) > 1)
    });
    at_loops.map(|overlap| overlap.describe(&scene)).collect()
}

/// How many labels share room with a group that holds neither end of their
/// link. Such a label lies across no border, so it is wholly inside the
/// group, and the overlap detector does not report it.
fn labels_in_other_groups(graph: &Graph, picture: &Layout) -> usize {
    let inside = |link: usize, centre: &Point| {
        let size = graph.labels[link].unwrap();
        let label = Rect {
            x: centre.x - size.width / 2.0,
            y: centre.y - size.height / 2.0,
            width: size.width,
            height: size.height,
        };
        let (from, to) = graph.links[link];
        let mut own = around(graph, group_of(graph, from));
        own.extend(around(graph, group_of(graph, to)));
        let groups = picture.groups.iter().enumerate();
        let mut other = groups.filter_map(|(g, group)| group.filter(|_| !own.contains(&g)));
        other.any(|group| room(&group, &label) < 0.0)
    };
    let labels = picture.labels.iter().enumerate();
    let labels = labels.filter_map(|(link, centre)| Some(link).zip(centre.as_ref()));
    labels
        .filter(|&(link, centre)| inside(link, centre))
        .count()
}

/// The file with a label on every link.
fn labelled(source: &str) -> Flow {
    let mut model = lower(&parse(source).tree);
    for link in &mut model.links {
        if link.labels.is_empty() {
            link.labels
                .push(format!("to {}", model.things[link.to].name));
        }
    }
    flow_of(model)
}

/// The room between two boxes on the axis where they are further apart. It
/// is negative when the boxes overlap.
fn room(a: &Rect, b: &Rect) -> f64 {
    let dx = f64::max(b.x - (a.x + a.width), a.x - (b.x + b.width));
    let dy = f64::max(b.y - (a.y + a.height), a.y - (b.y + b.height));
    dx.max(dy)
}

fn holds(outer: &Rect, inner: &Rect) -> bool {
    outer.x <= inner.x
        && outer.y <= inner.y
        && inner.x + inner.width <= outer.x + outer.width
        && inner.y + inner.height <= outer.y + outer.height
}

/// The group that holds a node, or the group that is the end.
fn group_of(graph: &Graph, end: End) -> Option<usize> {
    match end {
        End::Node(node) => graph.nodes[node].group,
        End::Group(group) => Some(group),
    }
}

/// Links between nodes, as the graph holds them.
fn between_nodes(links: impl IntoIterator<Item = (usize, usize)>) -> Vec<(End, End)> {
    let links = links.into_iter();
    links.map(|(a, b)| (End::Node(a), End::Node(b))).collect()
}

/// The groups around a group, with the group.
fn around(graph: &Graph, group: Option<usize>) -> Vec<usize> {
    let mut chain = Vec::new();
    let mut at = group;
    while let Some(g) = at {
        chain.push(g);
        at = graph.groups[g].parent;
    }
    chain
}

/// Everything that is wrong with a picture, one line for each fault.
///
/// A sum of gaps and sizes can lose its last bit, so a gap may be short by a
/// millionth of a pixel.
fn faults(graph: &Graph, picture: &Layout) -> Vec<String> {
    let near = PX.node_gap - 1e-6;
    let mut faults = Vec::new();
    for (i, a) in picture.nodes.iter().enumerate() {
        for (j, b) in picture.nodes.iter().enumerate().skip(i + 1) {
            if room(a, b) < near {
                faults.push(format!("nodes {i} and {j} are {} apart", room(a, b)));
            }
        }
    }
    for (i, node) in graph.nodes.iter().enumerate() {
        let chain = around(graph, node.group);
        for (g, group) in picture.groups.iter().enumerate() {
            let Some(group) = group else { continue };
            let r = &picture.nodes[i];
            if chain.contains(&g) && !holds(group, r) {
                faults.push(format!("node {i} is outside its group {g}"));
            }
            if !chain.contains(&g) && room(group, r) < near {
                faults.push(format!("node {i} is {} from group {g}", room(group, r)));
            }
        }
    }
    for (g, a) in picture.groups.iter().enumerate() {
        for (h, b) in picture.groups.iter().enumerate().skip(g + 1) {
            let (Some(a), Some(b)) = (a, b) else { continue };
            let nested = around(graph, Some(g)).contains(&h) || around(graph, Some(h)).contains(&g);
            if nested {
                let (outer, inner) = if around(graph, Some(g)).contains(&h) {
                    (b, a)
                } else {
                    (a, b)
                };
                if !holds(outer, inner) {
                    faults.push(format!("groups {g} and {h} are not one inside the other"));
                }
            } else if room(a, b) < near {
                faults.push(format!("groups {g} and {h} are {} apart", room(a, b)));
            }
        }
    }
    let boxes = picture.nodes.iter().chain(picture.groups.iter().flatten());
    let corners = boxes.map(|r| (r.x, r.y));
    let points = picture.bends.iter().chain(&picture.paths).flatten();
    let points = points.map(|p| (p.x, p.y));
    let (x, y) = corners
        .chain(points)
        .fold((f64::INFINITY, f64::INFINITY), |a, b| {
            (a.0.min(b.0), a.1.min(b.1))
        });
    if !picture.nodes.is_empty() && (x, y) != (0.0, 0.0) {
        faults.push(format!("the top left corner is at {x}, {y}"));
    }
    let name = |end: End| match end {
        End::Node(node) => node.to_string(),
        End::Group(group) => format!("g{group}"),
    };
    // A link to a group ends at the border of the group box. Its rank is a
    // rank of the group, so only a link between nodes has a known count of
    // bends.
    for (&ends, bends) in graph.links.iter().zip(&picture.bends) {
        let (End::Node(from), End::Node(to)) = ends else {
            continue;
        };
        let (low, high) = (picture.ranks[from], picture.ranks[to]);
        if from != to && low == high {
            faults.push(format!("link {from} -> {to} stays in rank {low}"));
        }
        if bends.len() + 1 != low.abs_diff(high).max(1) {
            faults.push(format!("link {from} -> {to} has {} bends", bends.len()));
        }
    }
    for (link, &(from_end, to_end)) in graph.links.iter().enumerate() {
        let (from, to) = (name(from_end), name(to_end));
        let path = &picture.paths[link];
        if path.is_empty() {
            faults.push(format!("link {from} -> {to} has no path"));
            continue;
        }
        if path
            .windows(2)
            .any(|pair| (pair[0].x - pair[1].x) * (pair[0].y - pair[1].y) != 0.0)
        {
            faults.push(format!("link {from} -> {to} has a slanted part: {path:?}"));
        }
        if !joins(picture, (from_end, to_end), path) {
            faults.push(format!(
                "link {from} -> {to} does not join its boxes: {path:?}"
            ));
        }
        let labelled = graph.labels.get(link).copied().flatten().is_some();
        if labelled != picture.labels[link].is_some() {
            faults.push(format!("link {from} -> {to} has a label: {}", !labelled));
        }
    }
    faults
}

/// Both ends of a path are on the boxes of the two ends of its link.
///
/// A node end is on the left or the right side of its box. A group end is on
/// any side of the group box, and no point of the path is inside the box: a
/// group with nodes on both sides of the other end meets the link at its top
/// or its bottom (ADR-191).
fn joins(picture: &Layout, ends: (End, End), path: &[Point]) -> bool {
    let meets = |point: &Point, end: End| match end {
        End::Node(node) => on_border(point, &picture.nodes[node]),
        End::Group(group) => {
            let r = picture.groups[group].unwrap();
            on_edge(point, &r) && path.iter().all(|point| !within(point, &r))
        }
    };
    let (Some(start), Some(end)) = (path.first(), path.last()) else {
        return false;
    };
    meets(start, ends.0) && meets(end, ends.1)
}

/// A point is on the left or the right side of a box.
fn on_border(point: &Point, r: &Rect) -> bool {
    let on_side = (point.x - r.x).abs() < 1e-6 || (point.x - r.x - r.width).abs() < 1e-6;
    on_side && r.y < point.y && point.y < r.y + r.height
}

/// A point is on a side of a box, and not at a corner.
fn on_edge(point: &Point, r: &Rect) -> bool {
    let on_top = (point.y - r.y).abs() < 1e-6 || (point.y - r.y - r.height).abs() < 1e-6;
    let across = r.x < point.x && point.x < r.x + r.width;
    on_border(point, r) || on_top && across
}

fn rank_of(flow: &Flow, picture: &Layout, name: &str) -> usize {
    picture.ranks[flow.nodes.iter().position(|n| n == name).unwrap()]
}

#[test]
fn the_reference_flow_places_nine_things_in_ranks_that_follow_the_links() {
    let flow = flow(DIAGRAMS[0].1);
    let picture = layout(&flow.graph, None);
    assert_eq!(picture.nodes.len(), 9);
    assert_eq!(flow.graph.links.len(), 9);
    for &ends in &flow.graph.links {
        let (End::Node(from), End::Node(to)) = ends else {
            panic!("the reference file links no group");
        };
        let (a, b) = (&flow.nodes[from], &flow.nodes[to]);
        assert!(picture.ranks[from] < picture.ranks[to], "{a} -> {b}");
        let (a_box, b_box) = (&picture.nodes[from], &picture.nodes[to]);
        assert!(a_box.x + a_box.width + PX.rank_gap <= b_box.x, "{a} -> {b}");
    }
    let ranks: Vec<(&str, usize)> = flow
        .nodes
        .iter()
        .map(String::as_str)
        .zip(picture.ranks.iter().copied())
        .collect();
    assert_eq!(
        ranks,
        [
            ("Web app", 0),
            ("Mobile app", 0),
            ("API gateway", 1),
            ("Payments", 3),
            ("Postgres", 3),
            ("Orders", 2),
            ("Notify", 4),
            ("Events", 5),
            ("Email provider", 6),
        ]
    );
    assert_eq!(flow.groups, ["Services"]);
}

#[test]
fn a_pinned_graph_places_each_node_in_its_pinned_rank() {
    let node = Node {
        width: 60.0,
        height: 36.0,
        group: None,
    };
    // The rank phase gives 0, 1 and 0: C has no link.
    let graph = |pin| Graph {
        nodes: vec![node; 3],
        links: between_nodes([(0, 1)]),
        pin,
        ..Graph::default()
    };
    assert_eq!(layout(&graph(None), None).ranks, [0, 1, 0]);
    let ranks = vec![2, 5, 3];
    let picture = layout(
        &graph(Some(Pin {
            ranks: ranks.clone(),
        })),
        None,
    );
    assert_eq!(picture.ranks, ranks);
    let x = |i: usize| picture.nodes[i].x;
    assert!(x(0) < x(2) && x(2) < x(1), "{:?}", picture.nodes);
}

#[test]
#[should_panic(expected = "a link of a pinned graph goes to a higher rank")]
fn a_pinned_graph_refuses_a_link_to_a_lower_rank() {
    let node = Node {
        width: 60.0,
        height: 36.0,
        group: None,
    };
    let graph = Graph {
        nodes: vec![node; 2],
        links: between_nodes([(0, 1)]),
        pin: Some(Pin { ranks: vec![1, 0] }),
        ..Graph::default()
    };
    let _ = layout(&graph, None);
}

/// The lanes graph of the story of `examples/checkout.horse`: one box for
/// the source of the first step, and one box for each step, in the rank of
/// the step, for the thing that the step reaches. A step runs from the
/// latest box of its source. Each owner is a lane, in the order the story
/// first meets it. The result is the graph and the name of each lane.
fn checkout_lanes() -> (Graph, Vec<String>) {
    let model = lower(&parse(DIAGRAMS[0].1).tree);
    let steps = &model.stories[0].steps;
    let owner = |thing: usize| {
        let facts = &model.things[thing].facts;
        let fact = facts.iter().find(|fact| fact.key == "owner").unwrap();
        fact.value.clone()
    };
    let mut things = Vec::new();
    let mut ranks = Vec::new();
    let mut links = Vec::new();
    let mut latest = vec![None; model.things.len()];
    for (k, step) in steps.iter().enumerate() {
        let Link { from, to, .. } = model.links[step.link];
        let start = latest[from].unwrap_or_else(|| {
            things.push(from);
            ranks.push(k);
            things.len() - 1
        });
        things.push(to);
        ranks.push(k + 1);
        latest[to] = Some(things.len() - 1);
        links.push((start, things.len() - 1));
    }
    let mut owners: Vec<String> = Vec::new();
    for &thing in &things {
        if !owners.contains(&owner(thing)) {
            owners.push(owner(thing));
        }
    }
    let graph = Graph {
        nodes: things
            .iter()
            .map(|&thing| Node {
                width: measure(&model.things[thing].name, STYLE).width + 2.0 * lens::NAME_PAD,
                height: lens::BOX_HEIGHT,
                group: owners.iter().position(|o| *o == owner(thing)),
            })
            .collect(),
        groups: owners
            .iter()
            .map(|name| Group {
                parent: None,
                width: measure(name, STYLE).width,
            })
            .collect(),
        links: between_nodes(links),
        labels: steps
            .iter()
            .map(|step| step.label.as_deref().map(|text| measure(text, STYLE)))
            .collect(),
        pin: Some(Pin { ranks }),
    };
    (graph, owners)
}

#[test]
fn the_lanes_of_checkout_span_the_picture_in_the_order_of_the_story() {
    let (graph, owners) = checkout_lanes();
    assert_eq!(graph.nodes.len(), 8);
    assert_eq!(graph.pin.as_ref().unwrap().ranks, [0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(
        owners,
        ["Apps", "Platform", "Commerce", "Growth", "External"]
    );
    // `Events -> Email provider` runs from Platform to External, so it
    // passes through Commerce and Growth. The order phase would move the
    // lanes to keep it out of them.
    let picture = layout(&graph, None);
    let lanes: Vec<Rect> = picture.groups.iter().map(|g| g.unwrap()).collect();
    for lane in &lanes {
        assert_eq!((lane.x, lane.width), (lanes[0].x, lanes[0].width));
    }
    for pair in lanes.windows(2) {
        assert!(pair[0].y + pair[0].height <= pair[1].y, "{lanes:?}");
    }
    for (node, rect) in graph.nodes.iter().zip(&picture.nodes) {
        assert!(holds(&lanes[node.group.unwrap()], rect));
    }
    assert_eq!(picture.ranks, graph.pin.as_ref().unwrap().ranks);
}

#[test]
fn a_pinned_graph_gives_the_same_positions_on_two_runs() {
    let (graph, _) = checkout_lanes();
    assert_eq!(layout(&graph, None), layout(&graph, None));
}

#[test]
fn a_group_box_is_as_wide_as_its_name_plus_the_pad_on_each_side() {
    let name = "A group name of thirty letters";
    assert_eq!(name.len(), 30);
    let width = measure(name, STYLE).width;
    let graph = Graph {
        nodes: vec![Node {
            width: 50.0,
            height: 36.0,
            group: Some(0),
        }],
        groups: vec![Group {
            parent: None,
            width,
        }],
        ..Graph::default()
    };
    let picture = layout(&graph, None);
    let group = picture.groups[0].unwrap();
    assert!(
        group.width >= width + 2.0 * PX.group_pad,
        "the box is {} wide, the name {width}",
        group.width
    );
    assert!(holds(&group, &picture.nodes[0]));
}

#[test]
fn a_group_whose_name_fits_keeps_its_position() {
    let graph = |width: f64| Graph {
        nodes: vec![
            Node {
                width: 120.0,
                height: 36.0,
                group: Some(0),
            },
            Node {
                width: 120.0,
                height: 36.0,
                group: None,
            },
        ],
        groups: vec![Group {
            parent: None,
            width,
        }],
        links: between_nodes([(0, 1)]),
        ..Graph::default()
    };
    let without = layout(&graph(0.0), None);
    let with = layout(&graph(60.0), None);
    assert_eq!(without, with);
}

#[test]
fn a_wide_name_of_an_inner_group_widens_the_group_around_it() {
    let graph = Graph {
        nodes: vec![Node {
            width: 50.0,
            height: 36.0,
            group: Some(1),
        }],
        groups: vec![
            Group {
                parent: None,
                width: 10.0,
            },
            Group {
                parent: Some(0),
                width: 300.0,
            },
        ],
        ..Graph::default()
    };
    let picture = layout(&graph, None);
    let (outer, inner) = (picture.groups[0].unwrap(), picture.groups[1].unwrap());
    assert!(inner.width >= 300.0 + 2.0 * PX.group_pad);
    assert!(holds(&outer, &inner));
}

#[test]
fn no_two_boxes_are_closer_than_the_node_gap_on_any_corpus_diagram() {
    let mut things = 0;
    for (name, source) in DIAGRAMS {
        let flow = flow(source);
        things += flow.nodes.len();
        let faults = faults(&flow.graph, &layout(&flow.graph, None));
        assert!(faults.is_empty(), "{name}: {faults:#?}");
    }
    // The ten diagrams of the spike hold 189 things, and the reference file 9.
    assert_eq!(things, 198);
}

// The overlap detector reads each of the eleven pictures as a backend does.
// No path crosses the box of a thing. Two paths pass through a group that
// holds neither of their ends, both on `10-platform`, and no order of the
// ranks has fewer.
//
// `Shopping` and `Fulfilment` are both inside `Services`, and both have
// ranks 3, 4 and 5. `Stores` is outside `Services`, so it is on one side of
// both. Each of the two has a link to `Stores` between two of those ranks.
// The one that is further from `Stores` then reaches it through the other. A
// path turns between two ranks only, so it cannot go round. With `Shopping`
// nearer, the two links of `Fulfilment` below pass. With `Fulfilment`
// nearer, five links of `Shopping` would pass: `Cart -> Cache`, both links
// from `Catalog` and one from `Pricing` to `Stores`, and
// `Search -> Search index`.
#[test]
fn no_path_crosses_the_box_of_a_thing_on_any_corpus_diagram() {
    let mut links = 0;
    for (name, source) in DIAGRAMS {
        let flow = flow(source);
        links += flow.graph.links.len();
        let picture = layout(&flow.graph, None);
        let collisions = collisions(&flow, &picture, &[Kind::LinkThroughGroup]);
        assert!(collisions.is_empty(), "{name}: {collisions:#?}");
        let through = through_groups(&flow, &picture);
        if name == "10-platform" {
            assert_eq!(
                through,
                [
                    "link `Orders -> Order database` passes through group `Shopping`",
                    "link `Inventory -> Inventory database` passes through group `Shopping`",
                ]
            );
            let rank = |thing: &str| rank_of(&flow, &picture, thing);
            assert_eq!((rank("Orders"), rank("Order database")), (3, 4));
            assert_eq!((rank("Inventory"), rank("Inventory database")), (4, 5));
            assert_eq!((rank("Cart"), rank("Cache")), (4, 5));
        } else {
            assert!(through.is_empty(), "{name}: {through:#?}");
        }
    }
    assert_eq!(links, 255);
}

/// How many points two links cross at, on each of the eleven pictures.
fn corpus_crossings() -> Vec<usize> {
    DIAGRAMS
        .iter()
        .map(|(_, source)| crossings(&layout(&flow(source).graph, None)))
        .collect()
}

// The committed numbers. The order phase removes a pass through a group
// before it removes a crossing, and that must not cost a crossing here:
// before it removed a pass, `07-compiler` had 2 crossings and `10-platform`
// had 49. Before the order phase exchanged neighbours, `03-order-states` had
// 3 crossings, `08-module-deps` had 23 and `09-incident` had 2. A number
// that falls is a better picture: write the new number here.
#[test]
fn the_crossings_of_each_corpus_diagram_do_not_rise() {
    let crossed = corpus_crossings();
    assert_eq!(crossed, [0, 0, 0, 1, 0, 0, 4, 1, 11, 0, 18]);
    assert_eq!(crossed[1..].iter().sum::<usize>(), 35);
}

// The detector counts crossings from the scene, and must agree with the
// count from the layout on every diagram of the corpus.
#[test]
fn the_detector_counts_the_crossings_that_the_layout_counts() {
    for (name, source) in DIAGRAMS {
        let flow = flow(source);
        let picture = layout(&flow.graph, None);
        let found = overlap::crossings(&scene(&flow, &picture));
        assert_eq!(found, crossings(&picture), "{name}");
    }
}

// The reference is the scores table of `spikes/layered-layout/README.md`.
// On the ten diagrams of the spike, its prototype left the crossings of
// `PROTOTYPE`, the ELK port left 36 in total, and dagre left 14 on
// `08-module-deps`. These limits do not move when a committed number falls.
#[test]
fn the_spike_diagrams_cross_no_more_than_the_reference_allows() {
    const PROTOTYPE: [usize; 10] = [1, 0, 1, 0, 0, 9, 1, 22, 2, 44];
    let crossed = &corpus_crossings()[1..];
    for ((name, _), (now, limit)) in DIAGRAMS[1..].iter().zip(crossed.iter().zip(PROTOTYPE)) {
        assert!(
            *now <= limit,
            "{name}: {now} crossings, the prototype {limit}"
        );
    }
    assert!(crossed[7] <= 14, "08-module-deps: {}", crossed[7]);
    let total: usize = crossed.iter().sum();
    assert!(total <= 36 * 3 / 2, "{total} crossings on the ten diagrams");
}

// The ten diagrams of the spike have no label, so each link gets one here.
// A box is the box of a thing or of a group: no label lies on the box of a
// thing, across the border of a group or on another label, no link crosses
// the label of another link, and no label is inside a group that holds
// neither end of its link. The two links of `10-platform` that
// pass through `Shopping` have their labels outside it.
#[test]
fn each_link_label_sits_on_its_path_and_overlaps_no_box() {
    let mut labels = 0;
    for (name, source) in DIAGRAMS {
        let flow = labelled(source);
        let picture = layout(&flow.graph, None);
        labels += picture.labels.iter().flatten().count();
        let faults = faults(&flow.graph, &picture);
        assert!(faults.is_empty(), "{name}: {faults:#?}");
        let allowed = [Kind::LinkThroughGroup, Kind::LabelOnSharedLine];
        let collisions = collisions(&flow, &picture, &allowed);
        assert!(collisions.is_empty(), "{name}: {collisions:#?}");
        assert_eq!(labels_in_other_groups(&flow.graph, &picture), 0, "{name}");
        // Four links into `Event bus` of `10-platform` arrive at a box with
        // room for four heights, so `Catalog -> Event bus` and
        // `Inventory -> Event bus` share all of their lines but the part
        // that their trunk shares too. Each of them takes a trunk of its own.
        let (back, other) = on_shared_lines(&flow, &picture);
        assert!(back.is_empty(), "{name}: {back:#?}");
        assert!(other.is_empty(), "{name}: {other:#?}");
    }
    assert_eq!(labels, 255);
}

// `n3 -> n0` is beside `g0`, which has the ranks of both ends. The sweeps put
// `n3` above `g0` and `n0` below it, and the path went through the box of
// `g0`. A file gives its things in another order, which the sweeps sort
// well, so this graph is not from a file.
#[test]
fn a_link_beside_a_group_stays_on_one_side_of_it() {
    let node = |group: Option<usize>| Node {
        width: 50.0,
        height: 36.0,
        group,
    };
    let graph = Graph {
        nodes: vec![node(None), node(Some(0)), node(Some(0)), node(None)],
        groups: vec![Group {
            parent: None,
            width: 0.0,
        }],
        links: between_nodes([(3, 0), (0, 1)]),
        labels: Vec::new(),
        pin: None,
    };
    let picture = layout(&graph, None);
    assert_eq!(picture.ranks, [1, 2, 0, 0]);
    let flow = named(graph, vec![None; 2]);
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

// From the review of the pass search. `n4 -> n3` went through `g0`. To put
// that one link on one side of `g0` pushes `n1 -> n3` or `n4 -> n0` through
// it, so the search kept the pass. Every link beside the group must change
// its side at once.
#[test]
fn every_link_beside_a_group_takes_one_side_of_it() {
    let node = |group: Option<usize>| Node {
        width: 50.0,
        height: 36.0,
        group,
    };
    let groups = [None, None, Some(0), None, None, Some(0)];
    let graph = Graph {
        nodes: groups.map(node).to_vec(),
        groups: vec![Group {
            parent: None,
            width: 0.0,
        }],
        links: between_nodes([(1, 3), (4, 3), (4, 5), (4, 0)]),
        labels: Vec::new(),
        pin: None,
    };
    let picture = layout(&graph, None);
    let flow = named(graph, vec![None; 4]);
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

// With one group an order with no pass exists: every item outside the group
// is above it in every rank. So no generated graph with one group has a link
// through the group.
#[test]
fn no_link_passes_through_the_only_group_of_a_generated_graph() {
    let mut next = sequence(3);
    for round in 0..500 {
        let count = 2 + next(30);
        let nodes: Vec<Node> = (0..count)
            .map(|_| Node {
                width: 50.0,
                height: 36.0,
                group: (next(2) == 0).then_some(0),
            })
            .collect();
        let links = between_nodes((0..next(2 * count)).map(|_| (next(count), next(count))));
        let graph = Graph {
            nodes,
            groups: vec![Group {
                parent: None,
                width: 0.0,
            }],
            labels: Vec::new(),
            links,
            pin: None,
        };
        let picture = layout(&graph, None);
        let texts = vec![None; graph.links.len()];
        let through = through_groups(&named(graph.clone(), texts), &picture);
        assert!(
            through.is_empty(),
            "graph {round}: {through:#?}\n{graph:#?}"
        );
    }
}

// From the second review of the pass search. `n0 -> n5` went through `Inner`.
// To put the items of `Outer` on one side of `Inner` pushes `n5 -> n6`
// through it, and to put `n0 -> n5` on one side pushes `n0 -> n2` through
// it. The items beside `Outer` must change their side in the same move.
#[test]
fn every_link_beside_a_group_inside_a_group_takes_one_side_of_it() {
    let source = "n0 -> n5\nn2 -> n4\nn5 -> n6\nn2 -> n1\nn0 -> n2\n\
                  Outer {\n  n1, n5\n  Inner {\n    n3, n4\n  }\n}\n";
    let flow = flow(source);
    let picture = layout(&flow.graph, None);
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

// With a chain of groups, each inside the one before, an order with no pass
// exists: in every rank, every item that is beside a group of the chain is
// above that group.
fn no_link_passes_through_a_chain_of_groups(seed: u32, depth: usize, most: usize, rounds: usize) {
    let mut next = sequence(seed);
    for round in 0..rounds {
        let count = 2 + next(most);
        let nodes: Vec<Node> = (0..count)
            .map(|_| Node {
                width: 50.0,
                height: 36.0,
                group: next(depth + 1).checked_sub(1),
            })
            .collect();
        let links = between_nodes((0..next(2 * count)).map(|_| (next(count), next(count))));
        let graph = Graph {
            nodes,
            groups: (0..depth)
                .map(|g| Group {
                    parent: g.checked_sub(1),
                    width: 0.0,
                })
                .collect(),
            labels: Vec::new(),
            links,
            pin: None,
        };
        let picture = layout(&graph, None);
        let texts = vec![None; graph.links.len()];
        let through = through_groups(&named(graph.clone(), texts), &picture);
        assert!(
            through.is_empty(),
            "graph {round}: {through:#?}\n{graph:#?}"
        );
    }
}

#[test]
fn no_link_passes_through_a_group_inside_a_group_of_a_generated_graph() {
    no_link_passes_through_a_chain_of_groups(25, 2, 12, 1000);
}

// From the third review of the pass search. Graph 70 of this sequence kept
// `n14 -> n16` through the outer group. The outer group has ranks that the
// inner group does not have, and the items beside the outer group kept their
// side in those ranks.
#[test]
fn no_link_passes_through_a_group_inside_a_group_of_a_large_generated_graph() {
    no_link_passes_through_a_chain_of_groups(6, 2, 25, 400);
}

#[test]
fn no_link_passes_through_a_chain_of_three_or_four_groups_of_a_generated_graph() {
    no_link_passes_through_a_chain_of_groups(11, 3, 25, 400);
    no_link_passes_through_a_chain_of_groups(12, 4, 25, 400);
}

// `Middle` has the ranks of both ends of `a -> c`. The sweeps put `Middle`
// between `From` and `To`, and the path went through the box of `Middle`.
// Each thing is in a group, so only another order of the groups keeps the
// path out.
#[test]
fn no_group_stands_between_two_groups_that_a_link_joins() {
    let source = "a -> d\na -> c\nTo {\n  c\n}\nFrom {\n  a\n}\nMiddle {\n  b, d\n}\n";
    let flow = flow(source);
    let picture = layout(&flow.graph, None);
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

// The smallest input from the review of this phase. The upright line of
// `a -> c` leaves the group through its top, and the middle of the line is
// 3 px from that border. The name of the group is drawn under that border,
// so the label must be clear of the band that holds the name too: a long
// name reaches under the label.
#[test]
fn a_label_on_a_line_that_leaves_a_group_is_off_the_border_of_the_group() {
    for name in ["G", "Services and stores"] {
        let flow = flow(&format!(
            "{name} {{\n  a, b\n}}\na -> c: charge\nb -> d\nc -> b\n"
        ));
        let picture = layout(&flow.graph, None);
        let collisions = collisions(&flow, &picture, &[]);
        assert!(collisions.is_empty(), "{name}: {collisions:#?}");
        let (label, group) = (picture.labels[0].unwrap(), picture.groups[0].unwrap());
        let half = flow.graph.labels[0].unwrap().height / 2.0;
        let above = group.y - (label.y + half);
        let under = label.y - half - (group.y + PX.group_title);
        assert!(
            (above - PX.label_clear).abs() < 1e-6 || (under - PX.label_clear).abs() < 1e-6,
            "{name}: {above} above the border, {under} under the name"
        );
        let path = &picture.paths[0];
        assert_eq!((path[1].x, path[2].x), (label.x, label.x));
        let (top, bottom) = (path[1].y.min(path[2].y), path[1].y.max(path[2].y));
        assert!(top < label.y && label.y < bottom, "{name}: {path:?}");
    }
}

// Each of the two links from `a` ends at the height where a link from `b`
// starts, and each of the two from `b` ends where a link from `a` starts. No
// order of the two upright lines keeps the level lines apart, so one link
// arrives beside the middle of its box.
#[test]
fn two_pairs_of_links_that_cross_do_not_lie_on_each_other() {
    let flow = flow("a -> c, d\nb -> c, d\n");
    let picture = layout(&flow.graph, None);
    let middle = |name: &str| {
        let r = picture.nodes[flow.nodes.iter().position(|n| n == name).unwrap()];
        r.y + r.height / 2.0
    };
    assert_eq!((middle("a"), middle("b")), (middle("c"), middle("d")));
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

// From item 0147. `a -> b` and `b -> a` left and reached the middle of each
// box, so they lay on one line, and a reader could not tell which of the two
// links the label `back` named. Each now takes a lane of its own, between
// neighbouring ranks, across ranks, and beside a loop.
#[test]
fn two_links_between_the_same_two_things_draw_two_lines() {
    for source in [
        "a -> b: there\nb -> a: back\n",
        "a -> b\nb -> a: back\n",
        "a -> c -> d -> b\na -> b: there\nb -> a: back\n",
        "a -> a: again\na -> b: there\nb -> a: back\n",
    ] {
        let flow = flow(source);
        let picture = layout(&flow.graph, None);
        let link = |from: &str, to: &str| {
            let ends = (
                flow.nodes.iter().position(|n| n == from),
                flow.nodes.iter().position(|n| n == to),
            );
            let at = flow.graph.links.iter().position(|&(a, b)| {
                (Some(a), Some(b)) == (ends.0.map(End::Node), ends.1.map(End::Node))
            });
            at.unwrap()
        };
        let (there, back) = (link("a", "b"), link("b", "a"));
        let parts = |link: usize| {
            let path = &picture.paths[link];
            path.windows(2)
                .map(|pair| (pair[0], pair[1]))
                .collect::<Vec<_>>()
        };
        for p in parts(there) {
            for q in parts(back) {
                assert!(!lie_on(p, q), "{source}: {p:?} lies on {q:?}");
            }
        }
        let collisions = collisions(&flow, &picture, &[]);
        assert!(collisions.is_empty(), "{source}: {collisions:#?}");
    }
}

#[test]
fn a_link_from_a_node_to_itself_is_a_loop_at_the_side_of_its_box() {
    let flow = flow("a -> a: again and again\na -> b\nG {\n  a\n}\n");
    let picture = layout(&flow.graph, None);
    let (a, path) = (picture.nodes[0], &picture.paths[0]);
    assert_eq!(path.len(), 4);
    assert!(path.iter().all(|point| point.x >= a.x + a.width));
    let faults = faults(&flow.graph, &picture);
    assert!(faults.is_empty(), "{faults:#?}");
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

// Each loop of a node had one place at the right side of its box, so two
// loops lay on each other and their labels had one centre. The first loop
// stays above the middle, where the links to other nodes leave, and the
// second is its mirror under the middle. A file states one link for
// `a -> a: one` and `a -> a: two`, with both labels, so the graph is built
// here as another lens can give it.
#[test]
fn two_links_from_a_node_to_itself_draw_two_loops_apart() {
    let (flow, picture) = loops(&["one", "two"], true);
    let (a, paths) = (picture.nodes[0], &picture.paths);
    let middle = a.y + a.height / 2.0;
    for (path, above) in [(&paths[0], true), (&paths[1], false)] {
        assert_eq!(path.len(), 4);
        assert!(path.iter().all(|point| point.x >= a.x + a.width));
        let inside = |point: &Point| a.y <= point.y && point.y <= a.y + a.height;
        assert!(path.iter().all(inside), "{path:?}");
        let side = |point: &Point| (point.y < middle) == above;
        assert!(path.iter().all(side), "{path:?}");
    }
    loops_apart(&flow, &picture);
}

// Three loops: the third takes a column of its own beyond the first two.
#[test]
fn three_links_from_a_node_to_itself_draw_three_loops_apart() {
    let (flow, picture) = loops(&["one", "two", "a longer third"], false);
    loops_apart(&flow, &picture);
}

/// A node `n0` with a loop for each of `texts`, and a link to `n1` when
/// `onward`.
fn loops(texts: &[&str], onward: bool) -> (Flow, Layout) {
    let mut links = vec![(0, 0); texts.len()];
    let mut texts: Vec<Option<String>> = texts.iter().map(|&text| Some(text.into())).collect();
    if onward {
        links.push((0, 1));
        texts.push(None);
    }
    let node = Node {
        width: 60.0,
        height: 36.0,
        group: None,
    };
    let graph = Graph {
        nodes: vec![node; 2],
        groups: Vec::new(),
        links: between_nodes(links),
        labels: texts
            .iter()
            .map(|text| text.as_ref().map(|text| measure(text, STYLE)))
            .collect(),
        pin: None,
    };
    let picture = layout(&graph, None);
    let faults = faults(&graph, &picture);
    assert!(faults.is_empty(), "{faults:#?}");
    (named(graph, texts), picture)
}

/// Asserts that no two loops of a picture lie on each other and that no two
/// labels cover each other.
fn loops_apart(flow: &Flow, picture: &Layout) {
    let loops: Vec<usize> = (0..flow.graph.links.len())
        .filter(|&link| flow.graph.links[link].0 == flow.graph.links[link].1)
        .collect();
    for (i, &first) in loops.iter().enumerate() {
        for &second in &loops[i + 1..] {
            let (first, second) = (&picture.paths[first], &picture.paths[second]);
            for p in first.windows(2) {
                for q in second.windows(2) {
                    assert!(!lie_on((p[0], p[1]), (q[0], q[1])), "{first:?} {second:?}");
                }
            }
        }
    }
    let labels: Vec<Rect> = loops
        .iter()
        .map(|&link| {
            let centre = picture.labels[link].unwrap();
            let size = flow.graph.labels[link].unwrap();
            Rect {
                x: centre.x - size.width / 2.0,
                y: centre.y - size.height / 2.0,
                width: size.width,
                height: size.height,
            }
        })
        .collect();
    for (i, first) in labels.iter().enumerate() {
        for second in &labels[i + 1..] {
            assert!(room(first, second) >= 0.0, "{first:?} {second:?}");
        }
    }
    let collisions = collisions(flow, picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

/// Whether two straight parts that are each level or upright share more
/// than a point.
fn lie_on((a, b): (Point, Point), (c, d): (Point, Point)) -> bool {
    let span = |p: f64, q: f64| (p.min(q), p.max(q));
    let shared = |(low, high): (f64, f64), (other_low, other_high): (f64, f64)| {
        low.max(other_low) < high.min(other_high)
    };
    let same = |p: f64, q: f64| (p - q).abs() < 1e-9;
    let level = same(a.y, b.y) && same(c.y, d.y) && same(a.y, c.y);
    let upright = same(a.x, b.x) && same(c.x, d.x) && same(a.x, c.x);
    (level && shared(span(a.x, b.x), span(c.x, d.x)))
        || (upright && shared(span(a.y, b.y), span(c.y, d.y)))
}

// `x -> c` passes the ranks of `a` and `b`. It enters `G` at the left side
// and stays inside, so it crosses the border of `G` once and the border of
// `Inner` never.
#[test]
fn a_long_link_into_a_group_enters_the_group_at_its_side() {
    let flow = flow("x -> a, c\na -> b\nb -> c\nG {\n  c\n  Inner {\n    a, b\n  }\n}\n");
    let picture = layout(&flow.graph, None);
    let group = picture.groups[flow.groups.iter().position(|g| g == "G").unwrap()].unwrap();
    let link = flow
        .graph
        .links
        .iter()
        .position(|&ends| ends == (End::Node(0), End::Node(2)));
    let bends = &picture.bends[link.unwrap()];
    assert_eq!(bends.len(), 2);
    for bend in bends {
        assert!(
            group.y < bend.y && bend.y < group.y + group.height,
            "{bend:?}"
        );
    }
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

#[test]
fn a_label_wider_than_the_rank_gap_widens_the_gap() {
    let text = "a label that is much wider than the gap";
    let flow = flow(&format!("a -> b: {text}\nb -> c\n"));
    let picture = layout(&flow.graph, None);
    let [a, b, c] = [picture.nodes[0], picture.nodes[1], picture.nodes[2]];
    assert!(b.x - (a.x + a.width) > measure(text, STYLE).width);
    assert_eq!(c.x - (b.x + b.width), PX.rank_gap);
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

// `a -> c` passes the rank of `b`, and its label is on its first step, in
// the corridor of `a -> b`. Both labels were in the middle of the trunk that
// leaves `a`, and they covered each other.
#[test]
fn two_labels_of_one_corridor_do_not_cover_each_other() {
    let flow = flow("a -> b: to b\nb -> c\na -> c: to c\n");
    let picture = layout(&flow.graph, None);
    assert_eq!(picture.labels.iter().flatten().count(), 2);
    let faults = faults(&flow.graph, &picture);
    assert!(faults.is_empty(), "{faults:#?}");
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

// The room for labels must not change a picture that has no label.
// `API gateway -> Payments` and `Orders -> Postgres` crossed the labels
// `create` and `charge` of the reference file. A label now takes a place
// that no line of another link crosses.
#[test]
fn no_link_crosses_the_label_of_another_link_in_the_reference_flow() {
    let flow = flow(DIAGRAMS[0].1);
    let picture = layout(&flow.graph, None);
    let scene = scene(&flow, &picture);
    let crossing: Vec<String> = overlaps(&scene)
        .iter()
        .filter(|overlap| overlap.kind == Kind::LinkOnLabel)
        .map(|overlap| overlap.describe(&scene))
        .collect();
    assert!(crossing.is_empty(), "{crossing:#?}");
}

// `API gateway -> Payments` joined the line of `Orders -> Payments` before
// `Payments`, and the label `charge` sat on the part that both links use.
// Now `API gateway -> Payments` arrives at `Payments` at its own height.
#[test]
fn no_label_of_the_eleven_files_sits_on_a_line_that_two_links_use() {
    for (name, source) in DIAGRAMS {
        let flow = flow(source);
        let picture = layout(&flow.graph, None);
        let (back, other) = on_shared_lines(&flow, &picture);
        assert!(
            back.is_empty() && other.is_empty(),
            "{name}: {back:#?} {other:#?}"
        );
    }
}

#[test]
fn a_link_without_a_label_keeps_the_rank_gap() {
    for source in ["a -> b\nb -> c\na -> c\n", "a -> b: to b\nb -> c\n"] {
        let flow = flow(source);
        let picture = layout(&flow.graph, None);
        let [_, b, c] = [picture.nodes[0], picture.nodes[1], picture.nodes[2]];
        assert_eq!(c.x - (b.x + b.width), PX.rank_gap, "{source:?}");
    }
    let flow = flow("a -> b\nb -> c\na -> c\n");
    let picture = layout(&flow.graph, None);
    let [a, b] = [picture.nodes[0], picture.nodes[1]];
    assert_eq!(b.x - (a.x + a.width), PX.rank_gap);
}

// The smallest input from the review of SPIKE-18. The prototype put the
// marker of `G` between `e` and `a` in one rank, and the two boxes touched.
#[test]
fn two_things_of_a_group_in_one_rank_keep_the_node_gap() {
    let flow = flow("G {\n  a, c, d, e\n}\nb -> e\nd -> e\nb -> a\n");
    let picture = layout(&flow.graph, None);
    assert_eq!(rank_of(&flow, &picture, "e"), rank_of(&flow, &picture, "a"));
    let faults = faults(&flow.graph, &picture);
    assert!(faults.is_empty(), "{faults:#?}");
}

/// A fixed sequence of numbers for a generated graph. Each call gives a
/// number below its argument.
fn sequence(seed: u32) -> impl FnMut(usize) -> usize {
    let mut state = seed;
    move |below| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 16) as usize % below
    }
}

// From the third review of the pass search. A net of 100 nodes in 10 groups
// with 390 links has hundreds of passes that no order removes. The search
// took 40 times as long as every other phase together. The search now stops
// at a limit on its work. The limit is a count, so the picture is the same
// on every run. A test in `src/layout.rs` shows that the search stops.
#[test]
fn a_dense_graph_has_no_fault_when_the_pass_search_stops() {
    let mut next = sequence(9);
    let nodes: Vec<Node> = (0..100)
        .map(|i| Node {
            width: 50.0,
            height: 36.0,
            group: Some(i % 10),
        })
        .collect();
    let graph = Graph {
        nodes,
        groups: vec![
            Group {
                parent: None,
                width: 0.0
            };
            10
        ],
        labels: Vec::new(),
        links: between_nodes((0..390).map(|_| (next(100), next(100)))),
        pin: None,
    };
    let picture = layout(&graph, None);
    let faults = faults(&graph, &picture);
    assert!(faults.is_empty(), "{faults:#?}");
}

// From the fourth review of the pass search. A line of 400 nodes, each two
// in their own group, then 40 nodes in 8 groups with 60 links. One round
// tries another place for each of 208 groups, and most of those moves change
// no rank. The limit did not count such a move, so the search did 5 times
// the work of every other phase. A debug build now stops the test when the
// search tries a move that the limit does not count.
#[test]
fn a_move_that_changes_no_rank_counts_toward_the_limit() {
    let mut next = sequence(1);
    let line = 400;
    let nodes: Vec<Node> = (0..line + 40)
        .map(|i| Node {
            width: 50.0,
            height: 36.0,
            group: Some(if i < line { i / 2 } else { line / 2 + i % 8 }),
        })
        .collect();
    let mut links: Vec<(usize, usize)> = (0..line).map(|i| (i, i + 1)).collect();
    links.extend((0..60).map(|_| (line + next(40), line + next(40))));
    let graph = Graph {
        nodes,
        groups: vec![
            Group {
                parent: None,
                width: 0.0
            };
            line / 2 + 8
        ],
        labels: Vec::new(),
        links: between_nodes(links),
        pin: None,
    };
    let picture = layout(&graph, None);
    let faults = faults(&graph, &picture);
    assert!(faults.is_empty(), "{faults:#?}");
}

/// A graph from a fixed sequence of numbers, with loops, nested groups, labels
/// and links from a node to itself, and the text of each label. At scale 1 it
/// has up to 24 nodes, 47 links and 5 groups, and `scale` multiplies each of
/// those limits.
fn generated(next: &mut impl FnMut(usize) -> usize, scale: usize) -> (Graph, Vec<Option<String>>) {
    let groups: Vec<Group> = (0..next(6 * scale))
        .map(|g| Group {
            parent: (g > 0 && next(2) == 0).then(|| next(g)),
            width: 40.0 * f64::from(u8::try_from(next(8)).unwrap()),
        })
        .collect();
    let count = 1 + next(24 * scale);
    let nodes: Vec<Node> = (0..count)
        .map(|_| Node {
            width: 40.0 + 10.0 * f64::from(u8::try_from(next(12)).unwrap()),
            height: 36.0,
            group: (!groups.is_empty() && next(3) > 0).then(|| next(groups.len())),
        })
        .collect();
    let links = between_nodes((0..next(2 * count)).map(|_| (next(count), next(count))));
    let texts: Vec<Option<String>> = (0..links.len())
        .map(|_| (next(3) == 0).then(|| "word ".repeat(1 + next(4))))
        .collect();
    let graph = Graph {
        nodes,
        groups,
        links,
        labels: texts
            .iter()
            .map(|text| text.as_ref().map(|text| measure(text, STYLE)))
            .collect(),
        pin: None,
    };
    (graph, texts)
}

// 300 generated graphs. The diagrams above cannot reach every order of
// groups, and a wrong order would stop the place phase.
#[test]
fn no_generated_graph_has_a_fault() {
    let mut next = sequence(7);
    let mut crossed = Vec::new();
    let (mut opposite, mut trunks, mut looped) = (0, 0, 0);
    for round in 0..300 {
        let (graph, texts) = generated(&mut next, 1);
        let picture = layout(&graph, None);
        let faults = faults(&graph, &picture);
        assert!(faults.is_empty(), "graph {round}: {faults:#?}\n{graph:#?}");
        assert_eq!(picture, layout(&graph, None), "graph {round}");
        // A generated graph has groups that no order keeps every link out
        // of.
        let flow = named(graph, texts);
        let (back, other) = on_shared_lines(&flow, &picture);
        (opposite, trunks) = (opposite + back.len(), trunks + other.len());
        let allowed = [Kind::LinkThroughGroup, Kind::LabelOnSharedLine];
        let mut collisions = collisions(&flow, &picture, &allowed);
        let at_loops = pairs_at_loops(&flow, &picture);
        collisions.retain(|found| !at_loops.contains(found));
        looped += at_loops.len();
        crossed.extend(
            collisions
                .extract_if(.., |found| found.contains(" crosses label "))
                .map(|found| format!("graph {round}: {found}")),
        );
        assert!(collisions.is_empty(), "graph {round}: {collisions:#?}");
    }
    // In graph 17 a line runs 7 px from the label through the whole corridor,
    // and the band of a group name is above it: item 0176 has that. In graphs
    // 53 and 233, three links between the same two things leave a node with
    // a loop on lanes 7 px apart, and in graph 226 two such links leave a
    // node with two loops on one line: item 0213 has those.
    assert!(crossed.len() <= 5, "{crossed:#?}");
    assert!(looped <= 1, "{looped} pairs of links on one line at loops");
    // A label sits on a line that another link uses too when the steps of a
    // trunk share all of the line of the label. Before item 0180 kept labels
    // off shared lines, the count was 569. A step whose label found no part
    // of its own took a trunk of its own in item 0211, which took the count
    // from 88 to 21. Two links between the same two things the other way
    // round lay on one line until item 0147 drew them on two, and 36 labels
    // sat on such a line.
    assert_eq!(opposite, 0, "labels on a line of a link back");
    assert!(trunks <= 21, "{trunks} labels on a line of a trunk");
}

// Item 0155 measures the pass search with this test. Run it in a release
// build, with the scale, the count of graphs and the runs of each graph in
// the environment:
//
//     HORSEGIRL_SCALE=4 HORSEGIRL_GRAPHS=200 HORSEGIRL_RUNS=5 cargo test --release \
//         -p horsegirl-core --test layout pass_search_timings -- --ignored --nocapture
//
// The time of a graph is the least of its runs, because other work on the
// machine only adds time. The test reads the clock, so it is ignored: a
// time is not the same on every run.
#[test]
#[ignore = "a measure for a release build, not a check"]
fn pass_search_timings() {
    let read = |name: &str, default: usize| {
        std::env::var(name).map_or(default, |value| value.parse().unwrap())
    };
    let (scale, graphs) = (read("HORSEGIRL_SCALE", 1), read("HORSEGIRL_GRAPHS", 200));
    let runs = read("HORSEGIRL_RUNS", 5);
    let mut next = sequence(1);
    let mut times = Vec::new();
    let (mut passes, mut with_pass, mut crossed) = (0, 0, 0);
    let mut slowest = (std::time::Duration::ZERO, 0, (0, 0, 0));
    for round in 0..graphs {
        let (graph, texts) = generated(&mut next, scale);
        let size = (graph.nodes.len(), graph.links.len(), graph.groups.len());
        let picture = layout(&graph, None);
        let time = (0..runs)
            .map(|_| {
                let start = std::time::Instant::now();
                std::hint::black_box(layout(&graph, None));
                start.elapsed()
            })
            .min()
            .unwrap();
        if time > slowest.0 {
            slowest = (time, round, size);
        }
        times.push(time);
        crossed += crossings(&picture);
        let through = through_groups(&named(graph, texts), &picture).len();
        passes += through;
        with_pass += usize::from(through > 0);
    }
    times.sort();
    let at = |share: usize| times[(times.len() - 1) * share / 100];
    println!("| scale | nodes, links, groups up to | graphs | runs | median | 90 % | slowest |");
    println!("| --- | --- | --- | --- | --- | --- | --- |");
    println!(
        "| {scale} | {}, {}, {} | {graphs} | {runs} | {:.2?} | {:.2?} | {:.2?} |",
        24 * scale,
        48 * scale - 1,
        6 * scale - 1,
        at(50),
        at(90),
        slowest.0,
    );
    let (time, round, (nodes, links, groups)) = slowest;
    println!(
        "\nslowest: graph {round}, {nodes} nodes, {links} links, {groups} groups, {time:.2?}\n"
    );
    println!("| graphs | passes | graphs with a pass | crossings |");
    println!("| --- | --- | --- | --- |");
    println!("| {graphs} | {passes} | {with_pass} | {crossed} |");
}

// From the second review of the exchange of neighbours. The order phase
// exchanged neighbours after each round, and the next round swept from the
// exchanged ranks. Graph 2290 of this generator then drew 58 crossings, and
// 28 before the exchange. The exchange now runs once, on the best order.
#[test]
fn the_exchange_of_neighbours_does_not_add_crossings_to_a_generated_graph() {
    let mut next = sequence(1);
    let mut graph = None;
    for _ in 0..=2290 {
        let groups: Vec<Group> = (0..next(6))
            .map(|g| Group {
                parent: (g > 0 && next(2) == 0).then(|| next(g)),
                width: 0.0,
            })
            .collect();
        let count = 1 + next(24);
        let nodes: Vec<Node> = (0..count)
            .map(|_| Node {
                width: 40.0 + 10.0 * f64::from(u8::try_from(next(12)).unwrap()),
                height: 36.0,
                group: (!groups.is_empty() && next(3) > 0).then(|| next(groups.len())),
            })
            .collect();
        let links = between_nodes((0..next(2 * count)).map(|_| (next(count), next(count))));
        graph = Some(Graph {
            nodes,
            groups,
            links,
            labels: Vec::new(),
            pin: None,
        });
    }
    let graph = graph.unwrap();
    let size = (graph.nodes.len(), graph.links.len(), graph.groups.len());
    assert_eq!(size, (23, 37, 0));
    let crossed = crossings(&layout(&graph, None));
    assert!(crossed <= 28, "{crossed} crossings");
}

// From the review of the exchange of neighbours: a graph with no group and
// no label. The exchange took the crossings between ranks from 8 to 7, and
// the drawing from 8 to 11. The layout now also draws the order of the
// sweeps and keeps the picture with fewer crossings. The graph holds `6 -> 17`
// twice and both `4 -> 9` and `9 -> 4`. Each second link takes a lane, and
// the lane crosses the line that arrives at `17` and the line from `4` to
// `14`, which the one shared line of the pair did not: 2 of the 10 crossings.
#[test]
fn the_exchange_of_neighbours_does_not_add_crossings_to_a_graph_with_no_group() {
    let widths = [
        110, 40, 40, 120, 100, 50, 40, 150, 140, 110, 120, 120, 140, 120, 110, 70, 60, 110,
    ];
    let links = [
        (5, 15),
        (9, 14),
        (6, 8),
        (11, 8),
        (4, 9),
        (11, 10),
        (6, 17),
        (3, 9),
        (13, 16),
        (9, 2),
        (2, 8),
        (6, 4),
        (4, 2),
        (13, 3),
        (11, 12),
        (17, 5),
        (0, 8),
        (6, 17),
        (13, 2),
        (4, 14),
        (10, 17),
        (12, 0),
        (16, 12),
        (9, 4),
    ];
    let graph = Graph {
        nodes: widths
            .iter()
            .map(|&width| Node {
                width: f64::from(width),
                height: 36.0,
                group: None,
            })
            .collect(),
        groups: Vec::new(),
        links: between_nodes(links),
        labels: Vec::new(),
        pin: None,
    };
    let crossed = crossings(&layout(&graph, None));
    assert!(crossed <= 10, "{crossed} crossings");
}

/// A graph that no file states, with a name for each node and each group, so
/// that the scene can hold it.
fn named(graph: Graph, texts: Vec<Option<String>>) -> Flow {
    let count = graph.nodes.len();
    let thing = |name: &String, group: Option<usize>| Thing {
        name: name.clone(),
        mentions: Vec::new(),
        parent: group.map(|g| count + g),
        facts: Vec::new(),
    };
    let nodes: Vec<String> = (0..count).map(|i| format!("n{i}")).collect();
    let groups: Vec<String> = (0..graph.groups.len()).map(|g| format!("g{g}")).collect();
    let boxes = nodes
        .iter()
        .zip(&graph.nodes)
        .map(|(n, node)| thing(n, node.group));
    let around = groups
        .iter()
        .zip(&graph.groups)
        .map(|(g, group)| thing(g, group.parent));
    let thing_of = |end: End| match end {
        End::Node(node) => node,
        End::Group(group) => count + group,
    };
    let links = graph
        .links
        .iter()
        .zip(texts)
        .map(|(&(from, to), text)| Link {
            from: thing_of(from),
            to: thing_of(to),
            labels: text.into_iter().collect(),
            span: 0..0,
            guess: false,
            evidence: Vec::new(),
            facts: Vec::new(),
        });
    let model = Model {
        things: boxes.chain(around).collect(),
        links: links.collect(),
        ..Model::default()
    };
    Flow {
        node_ids: (0..count).collect(),
        group_ids: (count..count + groups.len()).collect(),
        link_ids: (0..graph.links.len()).collect(),
        nodes,
        groups,
        graph,
        model,
    }
}

/// Every position of one picture, one box on each line.
fn positions(name: &str, flow: &Flow, picture: &Layout) -> String {
    let mut text = format!("== {name}\n");
    let rect = |r: &Rect| format!("x {} y {} w {} h {}", r.x, r.y, r.width, r.height);
    for (i, node) in flow.nodes.iter().enumerate() {
        let rank = picture.ranks[i];
        writeln!(text, "rank {rank}  {node}  {}", rect(&picture.nodes[i])).unwrap();
    }
    for (group, r) in flow.groups.iter().zip(&picture.groups) {
        let r = r.as_ref().map_or_else(|| "none".to_owned(), rect);
        writeln!(text, "group  {group}  {r}").unwrap();
    }
    let points = |points: &[Point]| {
        let points: Vec<String> = points.iter().map(|p| format!("{},{}", p.x, p.y)).collect();
        points.join(" ")
    };
    let name = |end: End| match end {
        End::Node(node) => &flow.nodes[node],
        End::Group(group) => &flow.groups[group],
    };
    for (link, &(from, to)) in flow.graph.links.iter().enumerate() {
        let (from, to) = (name(from), name(to));
        if !picture.bends[link].is_empty() {
            let bends = points(&picture.bends[link]);
            writeln!(text, "bends  {from} -> {to}  {bends}").unwrap();
        }
        let path = points(&picture.paths[link]);
        writeln!(text, "path  {from} -> {to}  {path}").unwrap();
        if let Some(label) = picture.labels[link] {
            writeln!(text, "label  {from} -> {to}  {},{}", label.x, label.y).unwrap();
        }
    }
    text
}

#[test]
fn the_same_input_gives_the_same_positions_on_every_run() {
    let mut text = String::new();
    for (name, source) in DIAGRAMS {
        let flow = flow(source);
        let picture = layout(&flow.graph, None);
        assert_eq!(picture, layout(&flow.graph, None), "{name}");
        text.push_str(&positions(name, &flow, &picture));
    }
    #[cfg(not(target_family = "wasm"))]
    if std::env::var_os("HORSEGIRL_BLESS").is_some_and(|v| v == "1") {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/layout.positions");
        std::fs::write(path, &text).unwrap();
        return;
    }
    assert!(
        text == POSITIONS,
        "the positions differ from tests/layout.positions. If the change is intended, run:\n  \
         HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test layout\n\
         and read the diff before you commit it.\n\n{text}"
    );
}

/// The two units of a flow: the SVG picture and the text picture.
const UNITS: [(&str, Unit, Options); 2] = [
    ("px", Unit::Px(STYLE), Options::PIXELS),
    ("cells", Unit::Cell, Options::CELLS),
];

/// The things of two pictures of one graph whose centre moved more than
/// half their box in either axis, with no alignment: the raw count of
/// SPIKE-75.
fn raw_moved(before: &Layout, after: &Layout) -> usize {
    let centre = |r: &Rect| (r.x + r.width / 2.0, r.y + r.height / 2.0);
    let far = |(a, b): (&Rect, &Rect)| {
        let ((x0, y0), (x1, y1)) = (centre(a), centre(b));
        (x1 - x0).abs() > a.width / 2.0 || (y1 - y0).abs() > a.height / 2.0
    };
    before
        .nodes
        .iter()
        .zip(&after.nodes)
        .filter(|&pair| far(pair))
        .count()
}

/// How a picture of one graph differs from another: the moved count of
/// `layout::moved`, and the raw count.
fn difference(before: &Layout, after: &Layout, options: &Options) -> String {
    let pairs: Vec<(usize, usize)> = (0..before.nodes.len()).map(|i| (i, i)).collect();
    let moved = moved(before, after, &pairs, options.direction);
    format!("{moved} moved, {} raw", raw_moved(before, after))
}

/// Lays out the flow of `source` in px and in cells, seeds each picture
/// with its own seed, and describes each unit where the second picture is
/// not equal to the first.
fn moves_when_seeded(source: &str) -> Vec<String> {
    let model = lower(&parse(source).tree);
    let mut found = Vec::new();
    for (name, unit, options) in UNITS {
        let graph = lens::bind_in(&model, &lens::FLOW, unit).graph;
        let picture = horsegirl_core::layout::layout(&graph, &options, None);
        let seeded = horsegirl_core::layout::layout(&graph, &options, Some(&picture.seed));
        if seeded != picture {
            found.push(format!(
                "{name}: {}",
                difference(&picture, &seeded, &options)
            ));
        }
    }
    found
}

/// `seed` with every centre and every edge along the rank turned over 0, so
/// that each rank holds its order the other way up.
fn mirrored(seed: &Seed) -> Seed {
    let mut seed = seed.clone();
    for node in seed.nodes.iter_mut().flatten() {
        node.1 = -node.1;
    }
    for bend in seed.bends.iter_mut().flatten().flatten() {
        bend.1 = -bend.1;
    }
    for port in seed.ports.iter_mut().flatten().flatten() {
        *port = -*port;
    }
    for edges in seed.groups.iter_mut().flatten() {
        *edges = (-edges.1, -edges.0);
    }
    seed
}

/// Lays out the flow of `source` in px and in cells from the mirrored seed
/// of its fresh picture, then seeds that kept picture with its own seed.
/// Describes each unit where the kept picture does not stand each rank the
/// other way up, or where the second picture is not equal to the kept one.
fn moves_when_kept(source: &str) -> Vec<String> {
    let model = lower(&parse(source).tree);
    let mut found = Vec::new();
    for (name, unit, options) in UNITS {
        let graph = lens::bind_in(&model, &lens::FLOW, unit).graph;
        let lay = |seed: Option<&Seed>| horsegirl_core::layout::layout(&graph, &options, seed);
        let fresh = lay(None);
        let kept = lay(Some(&mirrored(&fresh.seed)));
        let along = |picture: &Layout, i: usize| {
            let r = &picture.nodes[i];
            match options.direction {
                Direction::Across => r.y,
                Direction::Down => r.x,
            }
        };
        let count = graph.nodes.len();
        let pairs = (0..count).flat_map(|i| (0..count).map(move |j| (i, j)));
        let same_rank = |&(i, j): &(usize, usize)| i != j && fresh.ranks[i] == fresh.ranks[j];
        let upright = pairs.filter(same_rank).find(|&(i, j)| {
            let was = along(&fresh, i) < along(&fresh, j);
            kept.ranks[i] != kept.ranks[j] || was != (along(&kept, j) < along(&kept, i))
        });
        if let Some((i, j)) = upright {
            found.push(format!("{name}: nodes {i} and {j} keep their order"));
        }
        let again = lay(Some(&kept.seed));
        if again != kept {
            found.push(format!("{name}: {}", difference(&kept, &again, &options)));
        }
    }
    found
}

/// Every file of `corpus/horse`, `spikes/layered-layout/corpus` and
/// `examples`, with its path.
#[cfg(not(target_family = "wasm"))]
fn corpus_files() -> Vec<(String, String)> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let mut files = Vec::new();
    for directory in ["corpus/horse", "spikes/layered-layout/corpus", "examples"] {
        let entries = std::fs::read_dir(format!("{root}/{directory}")).unwrap();
        let paths = entries.map(|entry| entry.unwrap().path());
        files.extend(paths.filter(|path| path.extension().is_some_and(|e| e == "horse")));
    }
    files.sort();
    assert_eq!(files.len(), 250);
    let read = |path: std::path::PathBuf| {
        let name = path.strip_prefix(root).unwrap().display().to_string();
        (name, std::fs::read_to_string(&path).unwrap())
    };
    files.into_iter().map(read).collect()
}

/// Each finding of `check` on each corpus file, with the name of the file.
#[cfg(not(target_family = "wasm"))]
fn corpus_findings(check: fn(&str) -> Vec<String>) -> Vec<String> {
    let files = corpus_files();
    let found = files.iter().flat_map(|(name, source)| {
        check(source)
            .into_iter()
            .map(move |found| format!("{name}: {found}"))
    });
    found.collect()
}

// SPIKE-75: a seed of the centres of the boxes alone moved 33 of 189 things,
// and a seed read after the picture is rounded to cells moved 219. The seed
// carries ranks, bends, ports, group edges and label rooms, all before the
// rounding, and the place phase starts at the seed.
#[cfg(not(target_family = "wasm"))]
#[test]
fn a_layout_seeded_with_its_own_picture_moves_nothing() {
    let moving = corpus_findings(moves_when_seeded);
    assert!(moving.is_empty(), "{moving:#?}");
}

// A seed that is not the fresh picture must be read, and the kept picture
// must be a picture that holds still: its own seed gives it again. A kept
// picture lies above 0 along the rank, where a fresh one never does, so this
// also holds the routes to positions that are not the fresh ones.
#[cfg(not(target_family = "wasm"))]
#[test]
fn a_picture_kept_from_a_mirrored_seed_holds_still() {
    let moving = corpus_findings(moves_when_kept);
    assert!(moving.is_empty(), "{moving:#?}");
}

// The eleven diagrams that this file holds, on every target, WebAssembly
// included.
#[test]
fn the_diagrams_of_this_file_seeded_with_themselves_move_nothing() {
    for (name, source) in DIAGRAMS {
        assert_eq!(moves_when_seeded(source), Vec::<String>::new(), "{name}");
        assert_eq!(moves_when_kept(source), Vec::<String>::new(), "{name}");
    }
}

// A pin can have more ranks than nodes. The ranks of a seed are bounded by
// the ranks of the graph, not by the number of its nodes: nodes 1 and 2 are
// in rank 5 of a graph of three nodes, and a mirrored seed puts them the
// other way up inside their lane.
#[test]
fn a_pin_with_more_ranks_than_nodes_keeps_the_order_of_its_seed() {
    let graph = Graph {
        nodes: vec![
            Node {
                width: 40.0,
                height: 36.0,
                group: Some(0),
            };
            3
        ],
        groups: vec![Group {
            parent: None,
            width: 30.0,
        }],
        links: between_nodes(vec![(0, 1), (0, 2)]),
        labels: Vec::new(),
        pin: Some(Pin {
            ranks: vec![0, 5, 5],
        }),
    };
    let fresh = layout(&graph, None);
    assert_eq!(layout(&graph, Some(&fresh.seed)), fresh);
    let kept = layout(&graph, Some(&mirrored(&fresh.seed)));
    let above = |picture: &Layout| picture.nodes[1].y < picture.nodes[2].y;
    assert_ne!(above(&kept), above(&fresh), "{kept:?}");
    assert_eq!(layout(&graph, Some(&kept.seed)), kept);
}

#[test]
fn the_lanes_of_checkout_seeded_with_themselves_move_nothing() {
    let (graph, _) = checkout_lanes();
    let picture = layout(&graph, None);
    assert_eq!(layout(&graph, Some(&picture.seed)), picture);
}

// A pin wins over the ranks of a seed, and the lanes keep the order of the
// graph when the seed has them the other way up.
#[test]
fn a_lanes_seed_keeps_the_pinned_ranks_and_the_order_of_the_lanes() {
    let (graph, _) = checkout_lanes();
    let picture = layout(&graph, None);
    let mut seed = picture.seed.clone();
    for node in seed.nodes.iter_mut().flatten() {
        node.0 = 0;
    }
    for edges in seed.groups.iter_mut().flatten() {
        *edges = (-edges.1, -edges.0);
    }
    let seeded = layout(&graph, Some(&seed));
    assert_eq!(seeded.ranks, graph.pin.as_ref().unwrap().ranks);
    let tops: Vec<f64> = seeded.groups.iter().map(|g| g.unwrap().y).collect();
    assert!(tops.is_sorted(), "{tops:?}");
}

// `A -> C` and `B -> D`: the fresh picture puts `A` above `B` and leaves
// `E` in rank 0. A seed with `B` above `A` and `E` in rank 2 keeps both, at
// the cost of a crossing.
#[test]
fn a_seed_keeps_ranks_and_an_order_that_the_fresh_layout_would_not_choose() {
    let node = Node {
        width: 40.0,
        height: 36.0,
        group: None,
    };
    let graph = Graph {
        nodes: vec![node; 5],
        links: between_nodes(vec![(0, 2), (1, 3)]),
        ..Graph::default()
    };
    let picture = layout(&graph, None);
    assert!(picture.nodes[0].y < picture.nodes[1].y);
    assert_eq!(picture.ranks[4], 0);
    let mut seed = picture.seed.clone();
    let (a, b) = (seed.nodes[0].unwrap(), seed.nodes[1].unwrap());
    (seed.nodes[0], seed.nodes[1]) = (Some((a.0, b.1)), Some((b.0, a.1)));
    seed.nodes[4] = Some((2, a.1));
    let seeded = layout(&graph, Some(&seed));
    assert!(seeded.nodes[1].y < seeded.nodes[0].y, "{seeded:?}");
    assert_eq!(seeded.ranks[4], 2);
}

/// The layout of `graph` seeded with `seed`, in px and in cells.
fn both_units(graph: &Graph, seed: &Seed) -> [Layout; 2] {
    [Options::PIXELS, Options::CELLS]
        .map(|options| horsegirl_core::layout::layout(graph, &options, Some(seed)))
}

// Each kind of entry, with a number that is not finite, too far from 0 or a
// rank past the graph, gives the picture of the seed without that entry. A
// centre of 1e6 gave a picture 1 000 000 units long, and a room of 1e6 one
// 28 000 000 cells wide.
#[test]
fn a_seed_entry_that_is_not_finite_or_past_the_graph_counts_as_absent() {
    for (name, source) in DIAGRAMS {
        let flow = flow(source);
        let picture = layout(&flow.graph, None);
        let own = &picture.seed;
        let count = flow.graph.nodes.len();
        // An edit can leave empty ranks, so a rank can be more than `count`.
        let past = 4 * count + 64;
        let link = own
            .bends
            .iter()
            .position(|b| b.as_ref().is_some_and(|b| !b.is_empty()));
        let port = own
            .ports
            .iter()
            .position(|p| p[0].is_some() || p[1].is_some());
        let group = own.groups.iter().position(Option::is_some);
        let mut cases: Vec<(Seed, Seed)> = Vec::new();
        let (rank, at) = own.nodes[0].unwrap();
        let bad = [f64::NAN, f64::INFINITY, 1e9, -1e9].map(|at| Some((rank, at)));
        for bad in bad.into_iter().chain([Some((past, at))]) {
            let (mut absent, mut broken) = (own.clone(), own.clone());
            absent.nodes[0] = None;
            broken.nodes[0] = bad;
            cases.push((absent, broken));
        }
        if let Some(link) = link {
            let (mut absent, mut broken) = (own.clone(), own.clone());
            absent.bends[link].as_mut().unwrap().remove(0);
            broken.bends[link].as_mut().unwrap()[0].1 = f64::NAN;
            cases.push((absent, broken.clone()));
            let (mut absent, mut broken) = (own.clone(), own.clone());
            absent.bends[link].as_mut().unwrap().remove(0);
            broken.bends[link].as_mut().unwrap()[0].0 = count;
            cases.push((absent, broken));
        }
        if let Some(link) = port {
            let end = usize::from(own.ports[link][0].is_none());
            let (mut absent, mut broken) = (own.clone(), own.clone());
            absent.ports[link][end] = None;
            broken.ports[link][end] = Some(f64::NAN);
            cases.push((absent, broken));
        }
        if let Some(group) = group {
            let (mut absent, mut broken) = (own.clone(), own.clone());
            absent.groups[group] = None;
            broken.groups[group].as_mut().unwrap().1 = f64::NEG_INFINITY;
            cases.push((absent, broken));
        }
        for room in [f64::NAN, 1e6, -40.0] {
            let mut absent = own.clone();
            absent.rooms.clear();
            let mut broken = own.clone();
            broken.rooms = vec![room; flow.graph.links.len()];
            cases.push((absent, broken));
        }
        for (n, (absent, broken)) in cases.iter().enumerate() {
            let graph = &flow.graph;
            assert_eq!(
                both_units(graph, broken),
                both_units(graph, absent),
                "{name}, case {n}"
            );
        }
    }
}

// Seeds that hold no earlier picture of the graph: every number not
// finite, every rank past the graph, ranks against the links, and an empty
// seed. Each one gives a picture, and every box stays in its group.
#[test]
fn a_seed_from_elsewhere_does_not_panic() {
    for (name, source) in DIAGRAMS {
        let flow = flow(source);
        let own = layout(&flow.graph, None).seed;
        let count = flow.graph.nodes.len();
        let mut seeds = vec![Seed::default()];
        let mut nan = own.clone();
        for node in nan.nodes.iter_mut().flatten() {
            node.1 = f64::NAN;
        }
        seeds.push(nan);
        let mut past = own.clone();
        for node in past.nodes.iter_mut().flatten() {
            node.0 += count;
        }
        seeds.push(past);
        let mut against = own.clone();
        for node in against.nodes.iter_mut().flatten() {
            node.0 = count - 1 - node.0;
        }
        seeds.push(against);
        let mut later = own.clone();
        for node in later.nodes.iter_mut().flatten() {
            node.0 += 1;
        }
        seeds.push(later);
        for (n, seed) in seeds.iter().enumerate() {
            for picture in both_units(&flow.graph, seed) {
                for (node, rect) in flow.graph.nodes.iter().zip(&picture.nodes) {
                    let group = node.group.map(|g| picture.groups[g].unwrap());
                    assert!(group.is_none_or(|g| holds(&g, rect)), "{name}, seed {n}");
                }
            }
        }
    }
}

// `Reverse sync -> CRM dump` closes a loop that starts at `CRM dump`. The
// prototype turned `CRM dump -> Landing bucket` and put the source last.
#[test]
fn a_loop_turns_the_link_that_closes_it() {
    let flow = flow(DIAGRAMS[4].1);
    let picture = layout(&flow.graph, None);
    assert_eq!(rank_of(&flow, &picture, "CRM dump"), 0);
    assert_eq!(rank_of(&flow, &picture, "Landing bucket"), 1);
    assert!(rank_of(&flow, &picture, "Reverse sync") > 1);
}

#[test]
fn an_empty_graph_gives_an_empty_picture() {
    let seed = Seed {
        complete: true,
        ..Seed::default()
    };
    assert_eq!(
        layout(&Graph::default(), None),
        Layout {
            seed,
            ..Layout::default()
        }
    );
}

#[test]
fn a_group_that_holds_no_node_has_no_box() {
    let node = Node {
        width: 50.0,
        height: 36.0,
        group: Some(1),
    };
    let graph = Graph {
        nodes: vec![node],
        groups: vec![
            Group {
                parent: Some(1),
                width: 0.0,
            },
            Group {
                parent: None,
                width: 0.0,
            },
        ],
        links: between_nodes([(0, 0)]),
        labels: Vec::new(),
        pin: None,
    };
    let picture = layout(&graph, None);
    assert_eq!(picture.groups[0], None);
    let group = picture.groups[1].unwrap();
    assert_eq!((group.x, group.y), (0.0, 0.0));
    assert!(holds(&group, &picture.nodes[0]));
    assert_eq!(picture.bends, [[]]);
}

#[test]
fn a_pinned_lane_that_holds_no_node_has_no_box() {
    let node = |group| Node {
        width: 50.0,
        height: 36.0,
        group: Some(group),
    };
    let top = Group {
        parent: None,
        width: 0.0,
    };
    let graph = Graph {
        nodes: vec![node(0), node(2)],
        groups: vec![top, top, top],
        links: between_nodes([(0, 1)]),
        labels: Vec::new(),
        pin: Some(Pin { ranks: vec![0, 1] }),
    };
    let picture = layout(&graph, None);
    assert_eq!(picture.groups[1], None);
    assert!(holds(&picture.groups[0].unwrap(), &picture.nodes[0]));
    assert!(holds(&picture.groups[2].unwrap(), &picture.nodes[1]));
}

#[test]
fn a_pinned_graph_with_no_node_lays_out_an_empty_lane() {
    let graph = Graph {
        nodes: Vec::new(),
        groups: vec![Group {
            parent: None,
            width: 0.0,
        }],
        links: Vec::new(),
        labels: Vec::new(),
        pin: Some(Pin { ranks: Vec::new() }),
    };
    assert_eq!(layout(&graph, None).groups, [None]);
}

/// How many points two links cross at: a level part of one path and an
/// upright part of another, each strictly inside the other.
fn crossings(picture: &Layout) -> usize {
    let parts = |path: &[Point]| -> Vec<(Point, Point)> {
        path.windows(2).map(|pair| (pair[0], pair[1])).collect()
    };
    let within = |x: f64, a: f64, b: f64| a.min(b) < x && x < a.max(b);
    let cross = |level: &(Point, Point), upright: &(Point, Point)| {
        level.0.y - level.1.y == 0.0
            && upright.0.x - upright.1.x == 0.0
            && within(upright.0.x, level.0.x, level.1.x)
            && within(level.0.y, upright.0.y, upright.1.y)
    };
    let paths: Vec<Vec<(Point, Point)>> = picture.paths.iter().map(|path| parts(path)).collect();
    let mut count = 0;
    for (index, a) in paths.iter().enumerate() {
        for b in &paths[index + 1..] {
            for p in a {
                for q in b {
                    count += usize::from(cross(p, q) || cross(q, p));
                }
            }
        }
    }
    count
}

/// The box of a group of a flow, by name.
fn group_box(flow: &Flow, picture: &Layout, name: &str) -> Rect {
    let group = flow.groups.iter().position(|g| g == name).unwrap();
    picture.groups[group].unwrap()
}

/// A point is strictly inside a box.
fn within(point: &Point, r: &Rect) -> bool {
    r.x < point.x && point.x < r.x + r.width && r.y < point.y && point.y < r.y + r.height
}

#[test]
fn a_link_to_a_group_ends_at_the_border_of_the_group_box() {
    let flow = flow("A -> G\nG {\n  B, C\n}\nB -> C\n");
    let picture = layout(&flow.graph, None);
    assert_eq!(flow.graph.links[0], (End::Node(0), End::Group(0)));
    let group = group_box(&flow, &picture, "G");
    let path = &picture.paths[0];
    let end = path.last().unwrap();
    assert_eq!(end.x, group.x, "{path:?}");
    assert!(
        group.y < end.y && end.y < group.y + group.height,
        "{path:?}"
    );
    assert!(path.iter().all(|point| !within(point, &group)), "{path:?}");
    // The group ranks as one unit after the thing that links to it.
    let a = rank_of(&flow, &picture, "A");
    assert!(a < rank_of(&flow, &picture, "B") && a < rank_of(&flow, &picture, "C"));
    let faults = faults(&flow.graph, &picture);
    assert!(faults.is_empty(), "{faults:#?}");
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

#[test]
fn a_link_from_a_group_starts_at_the_border_of_the_group_box() {
    let flow = flow("G -> A\nG {\n  B, C\n}\nB -> C\n");
    let picture = layout(&flow.graph, None);
    assert_eq!(flow.graph.links[0], (End::Group(0), End::Node(0)));
    let group = group_box(&flow, &picture, "G");
    let path = &picture.paths[0];
    let start = path.first().unwrap();
    assert_eq!(start.x, group.x + group.width, "{path:?}");
    assert!(
        group.y < start.y && start.y < group.y + group.height,
        "{path:?}"
    );
    assert!(path.iter().all(|point| !within(point, &group)), "{path:?}");
    let a = rank_of(&flow, &picture, "A");
    assert!(a > rank_of(&flow, &picture, "B") && a > rank_of(&flow, &picture, "C"));
    let faults = faults(&flow.graph, &picture);
    assert!(faults.is_empty(), "{faults:#?}");
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

// `Orders -> Audit` and `Audit -> Payments` rank `Audit` between the two
// things of `Services`, so no rank of the group faces `Audit`. ADR-191: the
// link still ends on the side of the group box that faces `Audit`, here its
// top, and never enters the box.
#[test]
fn a_link_to_a_group_that_other_links_split_ends_on_the_side_that_faces_it() {
    let source = "Orders -> Audit\nAudit -> Payments\nAudit -> Services\n\
                  Services {\n  Orders, Payments\n}\n";
    for labelled in [false, true] {
        let source = if labelled {
            source.replace("Audit -> Services", "Audit -> Services: logs")
        } else {
            source.to_owned()
        };
        let flow = flow(&source);
        let picture = layout(&flow.graph, None);
        assert_eq!(flow.graph.links[2], (End::Node(1), End::Group(0)));
        let group = group_box(&flow, &picture, "Services");
        let audit = picture.nodes[1];
        assert!(audit.y + audit.height < group.y, "{audit:?} {group:?}");
        let path = &picture.paths[2];
        let end = path.last().unwrap();
        assert_eq!(end.y, group.y, "{path:?}");
        assert!(group.x < end.x && end.x < group.x + group.width, "{path:?}");
        assert!(path.iter().all(|point| !within(point, &group)), "{path:?}");
        let faults = faults(&flow.graph, &picture);
        assert!(faults.is_empty(), "{faults:#?}");
        let collisions = collisions(&flow, &picture, &[]);
        assert!(collisions.is_empty(), "{collisions:#?}");
    }
}

// The mirror of the link above: `Services -> Audit` starts on the side of the
// group box that faces `Audit`. Its upright line has a track of its own. On
// the trunk of `Audit -> Payments`, all of the cut line lay on the line of
// that link, so the link showed only as a second arrow head on `Audit`, and
// its label sat on a line of two links.
#[test]
fn a_link_from_a_group_that_other_links_split_starts_on_a_line_of_its_own() {
    let base = "Orders -> Audit\nAudit -> Payments\n";
    let group = "Services {\n  Orders, Payments\n}\n";
    let cases = [
        ("Services -> Audit\n", 2),
        ("Services -> Audit: reads\n", 2),
        ("Audit -> Services: logs\nServices -> Audit: reads\n", 3),
    ];
    for (links, link) in cases {
        let flow = flow(&format!("{base}{links}{group}"));
        let picture = layout(&flow.graph, None);
        assert_eq!(flow.graph.links[link], (End::Group(0), End::Node(1)));
        let r = group_box(&flow, &picture, "Services");
        let path = &picture.paths[link];
        let start = path.first().unwrap();
        assert_eq!(start.y, r.y, "{links}: {path:?}");
        assert!(path.iter().all(|point| !within(point, &r)), "{path:?}");
        for (other, points) in picture.paths.iter().enumerate() {
            let shared = other != link && shares_upright(path, points);
            assert!(!shared, "{links}: {path:?} lies on {points:?}");
        }
        let faults = faults(&flow.graph, &picture);
        assert!(faults.is_empty(), "{links}: {faults:#?}");
        let collisions = collisions(&flow, &picture, &[]);
        assert!(collisions.is_empty(), "{links}: {collisions:#?}");
    }
}

/// An upright part of one path lies on an upright part of the other.
fn shares_upright(a: &[Point], b: &[Point]) -> bool {
    let uprights = |path: &[Point]| -> Vec<(f64, f64, f64)> {
        let parts = path.windows(2).filter(|pair| pair[0].x - pair[1].x == 0.0);
        let span = |pair: &[Point]| {
            (
                pair[0].x,
                pair[0].y.min(pair[1].y),
                pair[0].y.max(pair[1].y),
            )
        };
        parts.map(span).collect()
    };
    let others = uprights(b);
    uprights(a).iter().any(|&(x, top, bottom)| {
        let on =
            |&(other, low, high): &(f64, f64, f64)| other - x == 0.0 && top < high && low < bottom;
        others.iter().any(on)
    })
}

// `Web -> Services` closes a loop through `Orders -> Web`, so the link turns
// and starts at the right side of `Services`. A link between two groups and
// a link to a group inside a group meet only the borders of their ends.
#[test]
fn links_between_groups_and_into_inner_groups_cross_no_box() {
    let source = "Gateway -> Services\nServices -> Stores\nGateway -> Inner\n\
                  Inner -> Postgres\nOrders -> Web\nWeb -> Services\n\
                  Services {\n  Orders\n  Inner {\n    Payments, Refunds\n  }\n}\n\
                  Stores {\n  Postgres, Redis\n}\n";
    let flow = flow(source);
    assert_eq!(flow.graph.links.len(), 6);
    let picture = layout(&flow.graph, None);
    let faults = faults(&flow.graph, &picture);
    assert!(faults.is_empty(), "{faults:#?}");
    let collisions = collisions(&flow, &picture, &[]);
    assert!(collisions.is_empty(), "{collisions:#?}");
}

// Graphs that link groups as well as nodes. A link never joins a group to
// itself or to what it holds: the flow lens leaves such a link out.
#[test]
fn no_generated_graph_with_links_to_groups_has_a_fault() {
    let mut next = sequence(3);
    let (mut opposite, mut trunks) = (0, 0);
    for round in 0..300 {
        let groups: Vec<Group> = (0..=next(5))
            .map(|g| Group {
                parent: (g > 0 && next(2) == 0).then(|| next(g)),
                width: 0.0,
            })
            .collect();
        let count = groups.len() + 1 + next(20);
        let mut nodes: Vec<Node> = (0..count)
            .map(|_| Node {
                width: 40.0 + 10.0 * f64::from(u8::try_from(next(12)).unwrap()),
                height: 36.0,
                group: (next(3) > 0).then(|| next(groups.len())),
            })
            .collect();
        // Each group holds a node, so each group has a box.
        for (g, node) in nodes.iter_mut().take(groups.len()).enumerate() {
            node.group = Some(g);
        }
        let link_count = next(2 * count);
        let mut end = || {
            if next(3) == 0 {
                End::Group(next(groups.len()))
            } else {
                End::Node(next(count))
            }
        };
        let links: Vec<(End, End)> = (0..link_count).map(|_| (end(), end())).collect();
        let graph = Graph {
            nodes,
            groups,
            links,
            labels: Vec::new(),
            pin: None,
        };
        let chains: Vec<Vec<usize>> = (0..graph.groups.len())
            .map(|g| around(&graph, Some(g)))
            .collect();
        let holds = |group: End, other: End| match (group, other) {
            (End::Group(g), End::Node(n)) => around(&graph, graph.nodes[n].group).contains(&g),
            (End::Group(g), End::Group(h)) => chains[h].contains(&g),
            (End::Node(_), _) => false,
        };
        let links = graph.links.iter().copied();
        let links: Vec<(End, End)> = links
            .filter(|&(a, b)| !holds(a, b) && !holds(b, a))
            .collect();
        let texts: Vec<Option<String>> = (0..links.len())
            .map(|_| (next(3) == 0).then(|| "word ".repeat(1 + next(4))))
            .collect();
        let labels = texts
            .iter()
            .map(|text| text.as_ref().map(|text| measure(text, STYLE)))
            .collect();
        let graph = Graph {
            links,
            labels,
            ..graph
        };
        let picture = layout(&graph, None);
        let faults = faults(&graph, &picture);
        assert!(faults.is_empty(), "graph {round}: {faults:#?}\n{graph:#?}");
        assert_eq!(picture, layout(&graph, None), "graph {round}");
        // A generated graph has groups that no order keeps every link out
        // of, as in `no_generated_graph_has_a_fault`.
        let flow = named(graph, texts);
        let (back, other) = on_shared_lines(&flow, &picture);
        (opposite, trunks) = (opposite + back.len(), trunks + other.len());
        let allowed = [Kind::LinkThroughGroup, Kind::LabelOnSharedLine];
        let collisions = collisions(&flow, &picture, &allowed);
        assert!(collisions.is_empty(), "graph {round}: {collisions:#?}");
    }
    // The causes of `no_generated_graph_has_a_fault`. Item 0211 took the
    // count of labels on a line of a trunk from 10 to 2.
    assert_eq!(opposite, 0, "labels on a line of a link back");
    assert!(trunks <= 2, "{trunks} labels on a line of a trunk");
}
