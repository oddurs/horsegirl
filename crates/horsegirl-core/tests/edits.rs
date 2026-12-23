//! The layout after an edit: each file of `tests/edits` seeded with the
//! picture of the version before it. SPIKE-75 measured the same chains.

use std::collections::BTreeMap;

use horsegirl_core::diff::union;
use horsegirl_core::layout::{
    Direction, End, Graph, Group, Layout, Node, Options, Pin, Seed, layout,
};
use horsegirl_core::lens;
use horsegirl_core::model::{Model, lower};
use horsegirl_core::overlap::overlaps;
use horsegirl_core::scene::{Rect, Unit, build};
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;

const STYLE: Style = Style { size: 14.0 };

const UNITS: [(&str, Unit, Options); 2] = [
    ("px", Unit::Px(STYLE), Options::PIXELS),
    ("cells", Unit::Cell, Options::CELLS),
];

macro_rules! chain {
    ($name:literal) => {
        (
            $name,
            [
                include_str!(concat!("edits/", $name, "/v0.horse")),
                include_str!(concat!("edits/", $name, "/v1.horse")),
                include_str!(concat!("edits/", $name, "/v2.horse")),
                include_str!(concat!("edits/", $name, "/v3.horse")),
                include_str!(concat!("edits/", $name, "/v4.horse")),
                include_str!(concat!("edits/", $name, "/v5.horse")),
            ],
        )
    };
}

const CHAINS: [(&str, [&str; 6]); 4] = [
    chain!("checkout"),
    chain!("compiler"),
    chain!("drizzle"),
    chain!("platform"),
];

/// The names of the two ends of a link, and its place among the links with
/// those names.
type LinkKey = (String, String, usize);

/// One version of a file: its graph, and a key for each entry that holds
/// across versions.
struct Version {
    graph: Graph,
    nodes: Vec<String>,
    groups: Vec<String>,
    links: Vec<LinkKey>,
}

fn version(source: &str, unit: Unit) -> Version {
    version_of(&lower(&parse(source).tree), unit)
}

fn version_of(model: &Model, unit: Unit) -> Version {
    let bound = lens::bind_in(model, &lens::FLOW, unit);
    let names = |ids: &[usize]| -> Vec<String> {
        ids.iter()
            .map(|&id| model.things[id].name.clone())
            .collect()
    };
    let (nodes, groups) = (names(&bound.nodes), names(&bound.groups));
    let name = |end: End| match end {
        End::Node(node) => nodes[node].clone(),
        End::Group(group) => groups[group].clone(),
    };
    let mut seen: BTreeMap<(String, String), usize> = BTreeMap::new();
    let links = (bound.graph.links.iter())
        .map(|&(from, to)| {
            let (from, to) = (name(from), name(to));
            let place = seen.entry((from.clone(), to.clone())).or_default();
            *place += 1;
            (from, to, *place)
        })
        .collect();
    Version {
        graph: bound.graph,
        nodes,
        groups,
        links,
    }
}

/// For each key of `after`, what `values` holds for the same key of `before`.
fn carried<K: Ord, V: Clone>(before: &[K], after: &[K], values: &[V]) -> Vec<Option<V>> {
    let at: BTreeMap<&K, &V> = before.iter().zip(values).collect();
    after
        .iter()
        .map(|key| at.get(key).copied().cloned())
        .collect()
}

/// `seed` of the version `before`, in the indices of the version `after`. It
/// asks for the kept picture alone.
fn mapped(seed: &Seed, before: &Version, after: &Version) -> Seed {
    let rooms = carried(&before.links, &after.links, &seed.rooms);
    Seed {
        nodes: (carried(&before.nodes, &after.nodes, &seed.nodes).into_iter())
            .map(Option::flatten)
            .collect(),
        bends: (carried(&before.links, &after.links, &seed.bends).into_iter())
            .map(Option::flatten)
            .collect(),
        ports: (carried(&before.links, &after.links, &seed.ports).into_iter())
            .map(Option::unwrap_or_default)
            .collect(),
        groups: (carried(&before.groups, &after.groups, &seed.groups).into_iter())
            .map(Option::flatten)
            .collect(),
        rooms: rooms.into_iter().map(Option::unwrap_or_default).collect(),
        no_ports: seed.no_ports,
        no_heads_apart: seed.no_heads_apart,
        complete: false,
        keep: true,
    }
}

/// The kept picture of `picture`, seeded with itself.
fn again(graph: &Graph, options: &Options, picture: &Layout) -> Layout {
    let seed = Seed {
        keep: true,
        ..picture.seed.clone()
    };
    layout(graph, options, Some(&seed))
}

/// One recorded edit: the kept picture of the version before it, and the
/// picture of the version after it, seeded with the first.
struct Edit {
    name: String,
    options: Options,
    before: Version,
    after: Version,
    was: Layout,
    now: Layout,
    source: &'static str,
    unit: Unit,
}

impl Edit {
    /// Each thing of both versions, by its node in each.
    fn shared(&self) -> Vec<(usize, usize)> {
        let after = |name: &String| self.after.nodes.iter().position(|other| other == name);
        (self.before.nodes.iter().enumerate())
            .filter_map(|(i, name)| Some((i, after(name)?)))
            .collect()
    }

    fn along(&self, r: &Rect) -> f64 {
        match self.options.direction {
            Direction::Across => r.y + r.height / 2.0,
            Direction::Down => r.x + r.width / 2.0,
        }
    }

    /// The shared things whose rank moved against the most common shift, or
    /// that changed sides with a shared thing of their rank: the rank and
    /// order parts of `layout::moved`.
    fn reordered(&self) -> Vec<&str> {
        let shared = self.shared();
        let shift = |&(i, j): &(usize, usize)| {
            self.now.ranks[j].cast_signed() - self.was.ranks[i].cast_signed()
        };
        let mut counts: BTreeMap<isize, usize> = BTreeMap::new();
        for pair in &shared {
            *counts.entry(shift(pair)).or_default() += 1;
        }
        let common = counts
            .iter()
            .max_by_key(|&(&by, &count)| (count, std::cmp::Reverse(by.abs())))
            .map_or(0, |(&by, _)| by);
        let swapped = |&(i, j): &(usize, usize)| {
            shared.iter().any(|&(k, l)| {
                let beside = k != i
                    && self.was.ranks[k] == self.was.ranks[i]
                    && self.now.ranks[l] == self.now.ranks[j];
                let was = self.along(&self.was.nodes[k]) < self.along(&self.was.nodes[i]);
                let now = self.along(&self.now.nodes[l]) < self.along(&self.now.nodes[j]);
                beside && was != now
            })
        };
        (shared.iter())
            .filter(|pair| shift(pair) != common || swapped(pair))
            .map(|&(i, _)| self.before.nodes[i].as_str())
            .collect()
    }

    /// The shared things whose centre along the rank changed, by name.
    fn moved_along(&self) -> Vec<&str> {
        (self.shared().into_iter())
            .filter(|&(i, j)| {
                let (was, now) = (&self.was.nodes[i], &self.now.nodes[j]);
                (self.along(was) - self.along(now)).abs() > 0.01
            })
            .map(|(i, _)| self.before.nodes[i].as_str())
            .collect()
    }
}

/// Every recorded edit in both units. Each chain starts at the fresh picture
/// of its first version.
fn edits() -> Vec<Edit> {
    let mut edits = Vec::new();
    for (chain, sources) in CHAINS {
        for (name, unit, options) in UNITS {
            let mut was = layout(&version(sources[0], unit).graph, &options, None);
            for (n, pair) in sources.windows(2).enumerate() {
                let (before, after) = (version(pair[0], unit), version(pair[1], unit));
                let seed = mapped(&was.seed, &before, &after);
                let now = layout(&after.graph, &options, Some(&seed));
                edits.push(Edit {
                    name: format!("{chain} v{} in {name}", n + 1),
                    options,
                    before,
                    after,
                    was: std::mem::replace(&mut was, now.clone()),
                    now,
                    source: pair[1],
                    unit,
                });
            }
        }
    }
    assert_eq!(edits.len(), 40);
    edits
}

fn edit(name: &str) -> Edit {
    let mut edits = edits();
    let at = edits.iter().position(|edit| edit.name == name).unwrap();
    edits.swap_remove(at)
}

fn height(picture: &Layout) -> f64 {
    let boxes = picture.nodes.iter().chain(picture.groups.iter().flatten());
    let (top, bottom) = boxes.fold((f64::INFINITY, f64::NEG_INFINITY), |(top, bottom), r| {
        (top.min(r.y), bottom.max(r.y + r.height))
    });
    bottom - top
}

// A kept picture is the seed of the next one, so it must hold still.
#[test]
fn the_picture_after_each_edit_seeded_with_itself_moves_nothing() {
    for edit in edits() {
        let again = again(&edit.after.graph, &edit.options, &edit.now);
        assert!(again == edit.now, "{} moves", edit.name);
    }
}

#[test]
fn an_edit_keeps_the_rank_and_the_order_of_what_it_does_not_touch() {
    let edits = edits();
    for (unit, _, _) in UNITS {
        let of_unit = || edits.iter().filter(|edit| edit.name.ends_with(unit));
        let shared: usize = of_unit().map(|edit| edit.shared().len()).sum();
        assert_eq!(shared, 543, "{unit}");
        let found: Vec<String> = of_unit()
            .flat_map(|edit| {
                let things = edit.reordered().into_iter();
                things.map(|thing| format!("{}: {thing}", edit.name))
            })
            .collect();
        assert!(found.len() <= 4, "{unit}: {found:#?}");
    }
}

// The label is 24 characters wider. Its corridor widens, and the ranks after
// it move right as one block.
#[test]
fn a_wider_label_moves_no_thing_along_its_rank() {
    let px = edit("checkout v2 in px");
    assert_eq!(px.reordered(), [""; 0]);
    assert_eq!(px.moved_along(), [""; 0]);

    // Down on cells the label is as wide as it is long, so the two ranks of
    // its link make room for it.
    let cells = edit("checkout v2 in cells");
    assert_eq!(cells.reordered(), [""; 0]);
    let rank = |name: &str| {
        let at = cells.before.nodes.iter().position(|other| other == name);
        cells.was.ranks[at.unwrap()]
    };
    let ends = [rank("Orders"), rank("Postgres")];
    for thing in cells.moved_along() {
        assert!(ends.contains(&rank(thing)), "{thing} moved");
    }
}

// The first prototype of SPIKE-75 started a new item at the top of the
// picture, and this edit then grew the picture by 1040 px.
#[test]
fn a_new_thing_grows_the_picture_by_two_slots_at_most() {
    let edit = edit("drizzle v1 in px");
    let grown = height(&edit.now) - height(&edit.was);
    assert!(grown <= 120.0, "the picture is {grown} px taller");
}

#[test]
fn no_picture_after_an_edit_has_more_overlaps_than_a_fresh_one() {
    for edit in edits() {
        let model = lower(&parse(edit.source).tree);
        let count = |picture: &Layout| {
            let bound = lens::bind_in(&model, &lens::FLOW, edit.unit);
            let scene = build(&model, &lens::place(&model, &bound, picture), STYLE);
            overlaps(&scene).len()
        };
        if edit.name.ends_with("px") {
            let fresh = layout(&edit.after.graph, &edit.options, None);
            let (kept, fresh) = (count(&edit.now), count(&fresh));
            assert!(kept <= fresh, "{}: {kept} against {fresh}", edit.name);
        }
    }
}

/// A fixed sequence of numbers. Each call gives a number below its argument.
fn sequence(seed: u32) -> impl FnMut(usize) -> usize {
    let mut state = seed;
    move |below| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 16) as usize % below
    }
}

/// A file of up to `things` things, some in groups, with random links.
fn generated(next: &mut impl FnMut(usize) -> usize, things: usize) -> Vec<String> {
    let mut lines: Vec<String> = (0..things).map(|_| linked(next, things)).collect();
    let groups = next(4);
    for group in 0..groups {
        let parts: Vec<String> = (0..things)
            .filter(|thing| thing % 4 == group)
            .map(|thing| format!("t{thing}"))
            .collect();
        lines.push(format!("G{group} {{ {} }}", parts.join(", ")));
    }
    lines
}

fn linked(next: &mut impl FnMut(usize) -> usize, things: usize) -> String {
    let label = [": save the order", "", ""][next(3)];
    format!("t{} -> t{}{label}", next(things), next(things))
}

// Edits of every kind on small generated files: a new link, often to a new
// thing, or a line that goes. Each kept picture has every thing in its
// group, and holds still when it is seeded with itself.
#[test]
fn a_chain_of_generated_edits_keeps_each_group_whole_and_holds_still() {
    let mut next = sequence(269);
    for round in 0..60 {
        let mut lines = generated(&mut next, 5 + round % 8);
        for (name, unit, options) in UNITS {
            let mut before = version(&lines.join("\n"), unit);
            let mut was = layout(&before.graph, &options, None);
            for step in 0..5 {
                if next(3) == 0 && lines.len() > 3 {
                    lines.remove(next(lines.len()));
                } else {
                    lines.insert(0, linked(&mut next, 16));
                }
                let after = version(&lines.join("\n"), unit);
                let seed = mapped(&was.seed, &before, &after);
                let now = layout(&after.graph, &options, Some(&seed));
                let at = format!("round {round}, {name}, step {step}:\n{}", lines.join("\n"));
                for (node, r) in after.graph.nodes.iter().zip(&now.nodes) {
                    let whole = node.group.is_none_or(|g| {
                        let g = now.groups[g].unwrap();
                        g.x <= r.x
                            && g.y <= r.y
                            && r.x + r.width <= g.x + g.width
                            && r.y + r.height <= g.y + g.height
                    });
                    assert!(whole, "a thing is outside its group, {at}");
                }
                let again = again(&after.graph, &options, &now);
                assert!(again == now, "the kept picture moves, {at}");
                (before, was) = (after, now);
            }
        }
    }
}

/// A graph of boxes 50 by 36 with these links, and a seed with these ranks and
/// centres along the rank, which asks for the kept picture alone. A node with
/// `None` is new.
fn seeded(nodes: &[Option<(usize, f64)>], links: &[(usize, usize)]) -> (Graph, Seed) {
    let node = Node {
        width: 50.0,
        height: 36.0,
        group: None,
    };
    let graph = Graph {
        nodes: vec![node; nodes.len()],
        groups: Vec::new(),
        links: (links.iter())
            .map(|&(a, b)| (End::Node(a), End::Node(b)))
            .collect(),
        labels: Vec::new(),
        pin: None,
    };
    let seed = Seed {
        nodes: nodes.to_vec(),
        keep: true,
        ..Seed::default()
    };
    (graph, seed)
}

fn centre(picture: &Layout, node: usize) -> f64 {
    picture.nodes[node].y + picture.nodes[node].height / 2.0
}

// Seven things in rank 0, and four in rank 1 beside the last four. A new
// thing goes between the first two of rank 1. A start pushed down alone moves
// the three below it. There is room above, so the one above moves up.
#[test]
fn a_new_thing_pushes_the_side_that_moves_fewer_things() {
    let slot = |n: usize| 80.0 * f64::from(u32::try_from(n).unwrap());
    let mut nodes: Vec<_> = (0..7).map(|n| Some((0, slot(n)))).collect();
    nodes.extend((3..7).map(|n| Some((1, slot(n)))));
    nodes.push(None);
    let links = [(3, 7), (4, 8), (5, 9), (6, 10), (3, 11), (4, 11)];
    let (graph, seed) = seeded(&nodes, &links);
    let picture = layout(&graph, &Options::PIXELS, Some(&seed));
    for (above, below) in [(4, 8), (5, 9), (6, 10)] {
        assert_eq!(
            centre(&picture, above),
            centre(&picture, below),
            "{picture:?}"
        );
    }
    assert!(centre(&picture, 7) < centre(&picture, 3), "{picture:?}");
}

// The same with no room above: the first thing of rank 1 is at the top of the
// picture. A push up would move the top edge, and so every other box.
#[test]
fn a_new_thing_does_not_grow_the_picture_upward_to_spare_its_rank() {
    let slot = |n: usize| 80.0 * f64::from(u32::try_from(n).unwrap());
    let mut nodes: Vec<_> = (0..7).map(|n| Some((0, slot(n)))).collect();
    nodes.extend((0..4).map(|n| Some((1, slot(n)))));
    nodes.push(None);
    let links = [(0, 7), (1, 8), (2, 9), (3, 10), (0, 11), (1, 11)];
    let (graph, seed) = seeded(&nodes, &links);
    let picture = layout(&graph, &Options::PIXELS, Some(&seed));
    assert_eq!(centre(&picture, 0), centre(&picture, 7), "{picture:?}");
    assert!(centre(&picture, 8) > centre(&picture, 1), "{picture:?}");
}

// Node 3 is new and links to node 0, so every rank moves on by one. The bend
// of the link 0 -> 2 stays 200 below node 0.
#[test]
fn a_bend_stays_in_place_when_its_link_moves_across_the_ranks() {
    let nodes = [Some((0, 0.0)), Some((1, 0.0)), Some((2, 0.0)), None];
    let (graph, mut seed) = seeded(&nodes, &[(0, 1), (1, 2), (0, 2), (3, 0)]);
    seed.bends = vec![Some(vec![]), Some(vec![]), Some(vec![(1, 200.0)]), None];
    let picture = layout(&graph, &Options::PIXELS, Some(&seed));
    assert_eq!(picture.ranks, [1, 2, 3, 0]);
    let bend = picture.bends[2][0].y;
    assert_eq!(bend - centre(&picture, 0), 200.0, "{picture:?}");
}

// On cells, the label of the link `N0 -> N1` in this file finds no spot off
// the lines of the other links. When the link is new, its label gets more
// room, and the label of no earlier link does.
#[test]
fn a_new_label_down_on_cells_gets_the_room_it_needs() {
    let source = "Group { N0, N1 }\nN0 -> N1: retry\nN0 -> N2\nN3 -> N1: go\nN1 -> N4";
    let fewer: Vec<&str> = (source.lines().enumerate())
        .filter(|&(n, _)| n != 1)
        .map(|(_, line)| line)
        .collect();
    let (before, after) = (
        version(&fewer.join("\n"), Unit::Cell),
        version(source, Unit::Cell),
    );
    let was = layout(&before.graph, &Options::CELLS, None);
    let seed = mapped(&was.seed, &before, &after);
    let now = layout(&after.graph, &Options::CELLS, Some(&seed));
    let mut grown = 0;
    for (link, key) in after.links.iter().enumerate() {
        if before.links.contains(key) {
            assert_eq!(now.seed.rooms[link], seed.rooms[link], "{key:?}");
        } else {
            grown += usize::from(now.seed.rooms[link] > 0.0);
        }
    }
    assert!(grown > 0, "{:?}", now.seed.rooms);
}

/// The fresh picture of `before`, then the picture of `after` seeded with it,
/// in one unit.
fn edited(before: &str, after: &str, unit: (&str, Unit, Options)) -> Edit {
    let source: &'static str = String::from(after).leak();
    kept(
        version(before, unit.1),
        version(after, unit.1),
        source,
        unit,
    )
}

/// The edit from the fresh picture of `before` to the kept one of `after`.
fn kept(
    before: Version,
    after: Version,
    source: &'static str,
    (name, unit, options): (&str, Unit, Options),
) -> Edit {
    let was = layout(&before.graph, &options, None);
    let now = layout(
        &after.graph,
        &options,
        Some(&mapped(&was.seed, &before, &after)),
    );
    let again = again(&after.graph, &options, &now);
    assert!(again == now, "{name}: the kept picture moves");
    Edit {
        name: name.to_string(),
        options,
        before,
        after,
        was,
        now,
        source,
        unit,
    }
}

fn rank_after(edit: &Edit, name: &str) -> usize {
    let at = edit.after.nodes.iter().position(|other| other == name);
    edit.now.ranks[at.unwrap()]
}

// An edit can leave a rank empty, and then a rank is more than the number of
// things that are left. The next picture keeps it.
#[test]
fn a_rank_past_the_number_of_things_is_kept() {
    for unit in UNITS {
        let edit = edited("b -> m\nm -> a", "b -> a\nn -> b", unit);
        assert_eq!(["n", "b", "a"].map(|n| rank_after(&edit, n)), [0, 1, 3]);
        let chain = "a -> b\nb -> c\nc -> d\nd -> e\ne -> f";
        let edit = edited(chain, "b -> c\nf -> g", unit);
        assert_eq!(
            ["b", "c", "f", "g"].map(|n| rank_after(&edit, n)),
            [1, 2, 5, 6]
        );
    }
}

// The new thing `n` is in the group of `a` and links far down the picture.
// The group keeps its side of `x1` to `x4`.
#[test]
fn a_new_thing_does_not_take_its_group_past_other_things() {
    let before = "s -> a\ns -> x1\ns -> x2\ns -> x3\ns -> x4\nx4 -> z\na -> k\nG { a }";
    let after = before.replace("G { a }", "n -> z\nG { a, n }");
    for unit in UNITS {
        let edit = edited(before, &after, unit);
        assert_eq!(edit.reordered(), [""; 0], "{}", unit.0);
        // The boxes below the group make room for one box and no more.
        if unit.0 == "px" {
            let grown = height(&edit.now) - height(&edit.was);
            assert!(grown <= 120.0, "{grown}");
        }
    }
}

// The group is new, and a rank between its two things holds none of them. The
// group stands there between its things, and passes nothing.
#[test]
fn a_new_group_stands_where_its_things_were() {
    let before = "s -> a\ns -> b\na -> c\nb -> d\nc -> e\nd -> f";
    for unit in UNITS {
        let edit = edited(before, &format!("{before}\nG {{ a, e }}"), unit);
        assert_eq!(edit.reordered(), [""; 0], "{}", unit.0);
        let (a, b) =
            (edit.after.nodes.iter())
                .zip(&edit.now.nodes)
                .fold((0.0, 0.0), |(a, b), (name, r)| match name.as_str() {
                    "a" => (edit.along(r), b),
                    "b" => (a, edit.along(r)),
                    _ => (a, b),
                });
        assert!(a < b, "{}: {a} {b}", unit.0);
        // The box and its title take two slots at most.
        if unit.0 == "px" {
            let grown = height(&edit.now) - height(&edit.was);
            assert!(grown <= 120.0, "{grown}");
        }
    }
}

// A new thing with no link goes to the end of its group, and the thing below
// the group moves by no more than the new thing takes.
#[test]
fn a_new_thing_with_no_link_stays_inside_its_group() {
    let before = "G { a, b }\na -> c\nb -> c\nx -> c\ny -> c\nz -> c";
    let after = before.replace("a, b }", "a, b, n }");
    let edit = edited(before, &after, UNITS[0]);
    assert_eq!(edit.reordered(), [""; 0]);
    let grown = height(&edit.now) - height(&edit.was);
    assert!(grown <= 60.0, "{grown}");
}

// A seed whose centres are not finite holds no earlier picture, whatever its
// ranks are.
#[test]
fn a_seed_with_no_finite_centre_gives_the_fresh_picture() {
    let version = version("a -> b\nb -> c\na -> c", UNITS[0].1);
    let fresh = layout(&version.graph, &Options::PIXELS, None);
    let seed = Seed {
        nodes: (0..3).map(|n| Some((2 * n, f64::NAN))).collect(),
        ..Seed::default()
    };
    assert_eq!(layout(&version.graph, &Options::PIXELS, Some(&seed)), fresh);

    // The ranks that a seed fills in from nothing are not the fresh ranks
    // here. An entry past the last node says nothing either.
    let links = [(1, 3), (4, 2), (4, 1), (0, 2), (0, 3), (3, 1)];
    for lost in [[Some((0, f64::NAN)); 5].to_vec(), {
        let mut past = vec![None; 5];
        past.push(Some((0, 10.0)));
        past
    }] {
        let (graph, _) = seeded(&[None; 5], &links);
        let seed = Seed {
            nodes: lost,
            ..Seed::default()
        };
        let fresh = layout(&graph, &Options::PIXELS, None);
        assert_eq!(layout(&graph, &Options::PIXELS, Some(&seed)), fresh);
    }
}

// The rank of an absent entry is far past the bound, and closes up no other.
#[test]
fn the_rank_of_an_entry_with_no_finite_centre_moves_no_rank() {
    let ranks = |last: Option<(usize, f64)>| {
        let (graph, seed) = seeded(&[Some((0, 18.0)), Some((5, 18.0)), last], &[(0, 1)]);
        layout(&graph, &Options::PIXELS, Some(&Seed { keep: true, ..seed })).ranks
    };
    assert_eq!(ranks(None), [0, 5, 0]);
    assert_eq!(ranks(Some((1_000_000, f64::NAN))), [0, 5, 0]);
}

// Lanes: `a`, `p` and `q` are in the first, `z` in the second. The new `n` of
// the first lane links from `a` and to `z`. It goes beside `a`, above `q`: how
// far down the other lane is says nothing about its place in this one.
#[test]
fn a_new_step_goes_to_the_mean_of_its_neighbours_in_its_lane() {
    let nodes = [
        Some((0, 40.0)),
        Some((1, 40.0)),
        Some((1, 100.0)),
        Some((2, 600.0)),
        None,
    ];
    let (mut graph, mut seed) = seeded(&nodes, &[(0, 1), (0, 2), (2, 3), (0, 4), (4, 3)]);
    let lane = Group {
        parent: None,
        width: 30.0,
    };
    graph.groups = vec![lane; 2];
    for (node, group) in graph.nodes.iter_mut().zip([0, 0, 0, 1, 0]) {
        node.group = Some(group);
    }
    graph.pin = Some(Pin {
        ranks: vec![0, 1, 1, 2, 1],
    });
    seed.groups = vec![Some((0.0, 560.0)), Some((570.0, 640.0))];
    let picture = layout(&graph, &Options::PIXELS, Some(&seed));
    assert!(centre(&picture, 4) < centre(&picture, 2), "{picture:?}");
}

fn along_after(edit: &Edit, name: &str) -> f64 {
    let at = edit.after.nodes.iter().position(|other| other == name);
    edit.along(&edit.now.nodes[at.unwrap()])
}

// `n` was below the group and moves into it. The group stays where `a` is.
#[test]
fn a_thing_that_moves_into_a_group_does_not_take_it_along() {
    let links = "s -> a\ns -> x1\ns -> x2\ns -> x3\ns -> x4\ns -> n\n";
    for unit in UNITS {
        let (before, after) = (
            format!("{links}G {{ a }}\n"),
            format!("{links}G {{ a, n }}\n"),
        );
        let edit = edited(&before, &after, unit);
        let at = ["a", "n", "x1", "x2", "x3", "x4"].map(|name| along_after(&edit, name));
        assert!(at.is_sorted(), "{}: {at:?}", unit.0);
    }
}

// Most of a tall picture goes. The centres of what is left are further down
// than a picture of three things can be, so they close up in their order.
#[test]
fn a_large_delete_keeps_the_order_of_what_is_left() {
    let link = |n: usize| format!("s -> x{n}\n");
    let before: String = (0..16).map(link).collect();
    let after: String = [0, 14, 15].map(link).concat();
    for unit in UNITS {
        let edit = edited(&before, &after, unit);
        assert_eq!(edit.reordered(), [""; 0], "{}", unit.0);
        let furthest = |picture: &Layout| {
            let at = picture.nodes.iter().map(|r| edit.along(r));
            at.fold(0.0, f64::max)
        };
        let (was, now) = (furthest(&edit.was), furthest(&edit.now));
        assert!(now <= was, "{}: {was} to {now}", unit.0);
    }
}

// `G` stands on both sides of `c`, which links to it. No link is new when one
// of the others goes, so no rank changes.
#[test]
fn a_link_that_goes_moves_no_rank() {
    for unit in UNITS {
        let edit = edited(
            "a -> c\nc -> b\nc -> G\nG { a, b }\n",
            "a -> c\nc -> G\nG { a, b }\n",
            unit,
        );
        let ranks = ["a", "c", "b"].map(|name| rank_after(&edit, name));
        assert_eq!(ranks, [0, 1, 2], "{}", unit.0);
    }
}

// Ranks and centres that no picture of three things has. They keep their
// order, and the picture stays small.
#[test]
fn ranks_and_centres_far_apart_close_up_in_their_order() {
    let far = [
        Some((9, -1e300)),
        Some((usize::MAX, 5.0)),
        Some((usize::MAX, 1e300)),
        Some((usize::MAX - 1, 7.0)),
    ];
    let (graph, seed) = seeded(&far, &[(0, 1), (0, 2), (0, 3)]);
    let picture = layout(&graph, &Options::PIXELS, Some(&seed));
    assert_eq!(picture.ranks, [0, 2, 2, 1]);
    assert!(centre(&picture, 1) < centre(&picture, 2), "{picture:?}");
    assert!(height(&picture) < 2000.0, "{picture:?}");
}

// `b` was at the top of the wide group, and the rank holds nothing else of it.
// `x` was below `b` and above the middle of the group.
#[test]
fn a_group_stands_where_its_things_of_the_rank_were() {
    let nodes = [Some((0, 40.0)), Some((0, 120.0)), Some((1, 400.0))];
    let (mut graph, mut seed) = seeded(&nodes, &[(0, 2)]);
    graph.groups = vec![Group {
        parent: None,
        width: 30.0,
    }];
    graph.nodes[0].group = Some(0);
    graph.nodes[2].group = Some(0);
    seed.groups = vec![Some((0.0, 440.0))];
    let picture = layout(&graph, &Options::PIXELS, Some(&seed));
    assert!(centre(&picture, 0) < centre(&picture, 1), "{picture:?}");
}

// A room in the seed for a link that the seed does not have is no room.
#[test]
fn a_new_link_starts_with_no_room_for_its_label() {
    let before = version("a -> b\n", Unit::Cell);
    let after = version("a -> b\na -> c: a label of some length\n", Unit::Cell);
    let was = layout(&before.graph, &Options::CELLS, None);
    let seed = mapped(&was.seed, &before, &after);
    let mut roomy = seed.clone();
    roomy.rooms = vec![0.0, 20.0];
    let lay = |seed: &Seed| layout(&after.graph, &Options::CELLS, Some(seed));
    assert_eq!(lay(&roomy), lay(&seed));
}

// The mirror of the test above on groups and far links: the group is at the
// bottom, and the new thing links far up.
#[test]
fn a_new_thing_that_links_far_up_does_not_take_its_group_along() {
    let links = "s -> x1\ns -> x2\ns -> x3\ns -> x4\ns -> a\nx1 -> z\n";
    for unit in UNITS {
        let edit = edited(
            &format!("{links}G {{ a }}\n"),
            &format!("{links}n -> z\nG {{ a, n }}\n"),
            unit,
        );
        let at = ["x1", "x2", "x3", "x4", "a"].map(|name| along_after(&edit, name));
        assert!(at.is_sorted(), "{}: {at:?}", unit.0);
        assert!(edit.moved_along().len() <= 2, "{:?}", edit.moved_along());
    }
}

/// The things of each rank in their order along it, in the picture with no
/// seed.
fn fresh_order(source: &str, (_, unit, options): (&str, Unit, Options)) -> Vec<Vec<String>> {
    let version = version(source, unit);
    let picture = layout(&version.graph, &options, None);
    let ranks = picture.ranks.iter().max().unwrap() + 1;
    let of = |rank: usize| {
        let mut things: Vec<usize> = (0..picture.ranks.len())
            .filter(|&n| picture.ranks[n] == rank)
            .collect();
        let along = |n: usize| match options.direction {
            Direction::Across => picture.nodes[n].y,
            Direction::Down => picture.nodes[n].x,
        };
        things.sort_by(|&a, &b| along(a).total_cmp(&along(b)));
        let name = |&n: &usize| version.nodes[n].clone();
        things.iter().map(name).collect()
    };
    (0..ranks).map(of).collect()
}

// No sweep beats the first order of these files. The pass search then moves
// groups by the keys that gave that first order.
#[test]
fn the_pass_search_reads_the_keys_of_the_order_that_stays() {
    let source = "t2 -> t3\nt4 -> t6\nG0 { t1 }\nG1 { t3, t5 }\nG2 { t6 }\n";
    let expected = [vec!["t4", "t2", "t1", "t5"], vec!["t6", "t3"]];
    for unit in UNITS {
        assert_eq!(fresh_order(source, unit), expected, "{}", unit.0);
    }
    // Two ranks held two groups in a different order here, which panics.
    let source = "t6 -> t2\nt8 -> t4\nt3 -> t2\nt5 -> t3\nt7 -> t9\nt1 -> t1\n\
        G0 { t0, t2 }\nG1 { t8 }\nG2 { t1, t4 }\nG3 { t3, t5, t6, t7, t9 }\n";
    for unit in UNITS {
        fresh_order(source, unit);
    }
}

/// The files of the long chains of SPIKE-75, with the seed of each chain.
const LONG: [(&str, u64); 6] = [
    (include_str!("../../../corpus/horse/0003.horse"), 51),
    (include_str!("../../../corpus/horse/0128.horse"), 52),
    (include_str!("../../../corpus/horse/0155.horse"), 53),
    (include_str!("../../../corpus/horse/0183.horse"), 54),
    (include_str!("../../../corpus/horse/0204.horse"), 55),
    (include_str!("../../../corpus/horse/0232.horse"), 56),
];

/// The versions of a file over `edits` random edits, as the harness of
/// SPIKE-75 wrote them: a new thing with a link, a link between two things, a
/// line of a link that goes, or a new thing between two things.
fn random_edits(source: &str, seed: u64, edits: usize) -> Vec<String> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = |bound: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap() % bound
    };
    let quoted = |name: &String| {
        let plain = |c: char| c.is_alphanumeric() || " .-_".contains(c);
        if name.chars().all(plain) {
            name.clone()
        } else {
            format!("\"{name}\"")
        }
    };
    let mut versions = vec![source.to_owned()];
    let mut added = 0;
    while versions.len() <= edits {
        let source = versions.last().unwrap();
        let names: Vec<String> = version(source, Unit::Cell)
            .nodes
            .iter()
            .map(quoted)
            .collect();
        let after = match next(4) {
            0 => {
                let thing = &names[next(names.len())];
                added += 1;
                if next(2) == 0 {
                    format!("{source}\n{thing} -> Added {added}\n")
                } else {
                    format!("{source}\nAdded {added} -> {thing}\n")
                }
            }
            2 => {
                let text: Vec<&str> = source.lines().collect();
                let found: Vec<usize> = (0..text.len())
                    .filter(|&n| text[n].contains(" -> ") && !text[n].starts_with(' '))
                    .filter(|&n| !text[n].contains([',', '{', '}']))
                    .collect();
                if found.is_empty() {
                    continue;
                }
                let gone = found[next(found.len())];
                (text.iter().enumerate())
                    .filter(|&(n, _)| n != gone)
                    .flat_map(|(_, line)| [*line, "\n"])
                    .collect()
            }
            kind => {
                let (from, to) = (next(names.len()), next(names.len()));
                added += usize::from(kind == 3);
                if from == to {
                    continue;
                }
                let (from, to) = (&names[from], &names[to]);
                if kind == 1 {
                    format!("{source}\n{from} -> {to}\n")
                } else {
                    format!("{source}\n{from} -> Added {added}\nAdded {added} -> {to}\n")
                }
            }
        };
        if !version(&after, Unit::Cell).graph.nodes.is_empty() {
            versions.push(after);
        }
    }
    versions
}

/// The area from the origin to the far edges of the things.
fn area(picture: &Layout) -> f64 {
    let far = |edge: fn(&Rect) -> f64| picture.nodes.iter().map(edge).fold(0.0, f64::max);
    far(|r| r.x + r.width) * far(|r| r.y + r.height)
}

/// Draws each version of a chain from the picture before it, with the choice
/// between the kept, the swept and the fresh picture. Each picture holds
/// still, and none is more than 1.3 times as large as a fresh one.
fn a_chain_holds_still_and_stays_small(at: usize) {
    let (source, seed) = LONG[at];
    let sources = random_edits(source, seed, 30);
    for (name, unit, options) in UNITS {
        let mut before = version(&sources[0], unit);
        let mut was = layout(&before.graph, &options, None);
        for (step, source) in sources.iter().enumerate().skip(1) {
            let after = version(source, unit);
            let seed = Seed {
                keep: false,
                ..mapped(&was.seed, &before, &after)
            };
            let now = layout(&after.graph, &options, Some(&seed));
            let fresh = layout(&after.graph, &options, None);
            let ratio = area(&now) / area(&fresh);
            assert!(ratio <= 1.3, "{name}, step {step}: {ratio} times the area");
            let again = layout(&after.graph, &options, Some(&now.seed));
            assert!(again == now, "{name}, step {step}: the picture moves");
            (before, was) = (after, now);
        }
    }
}

#[test]
fn long_chain_0003_holds_still_and_stays_small() {
    a_chain_holds_still_and_stays_small(0);
}

#[test]
fn long_chain_0128_holds_still_and_stays_small() {
    a_chain_holds_still_and_stays_small(1);
}

#[test]
fn long_chain_0155_holds_still_and_stays_small() {
    a_chain_holds_still_and_stays_small(2);
}

#[test]
fn long_chain_0183_holds_still_and_stays_small() {
    a_chain_holds_still_and_stays_small(3);
}

#[test]
fn long_chain_0204_holds_still_and_stays_small() {
    a_chain_holds_still_and_stays_small(4);
}

#[test]
fn long_chain_0232_holds_still_and_stays_small() {
    a_chain_holds_still_and_stays_small(5);
}

/// How many things of the earlier versions there are, and how many of them
/// change rank or order in the picture of what changed: the union of the two
/// versions, seeded with the picture of the earlier one.
fn reordered_in_diffs(sources: &[String], unit: (&str, Unit, Options)) -> (usize, usize) {
    let (mut things, mut moved) = (0, 0);
    for pair in sources.windows(2) {
        let [was, now] = [0, 1].map(|n| lower(&parse(&pair[n]).tree));
        let both = version_of(&union(&was, &now).model, unit.1);
        let edit = kept(version_of(&was, unit.1), both, "", unit);
        assert_eq!(edit.shared().len(), edit.before.nodes.len());
        things += edit.before.nodes.len();
        moved += edit.reordered().len();
    }
    (things, moved)
}

#[test]
fn a_diff_keeps_the_rank_and_the_order_of_the_earlier_things() {
    for unit in UNITS {
        let counts =
            CHAINS.map(|(_, sources)| reordered_in_diffs(&sources.map(str::to_owned), unit));
        let things: usize = counts.iter().map(|count| count.0).sum();
        let moved: usize = counts.iter().map(|count| count.1).sum();
        println!("{}: {moved} of {things}", unit.0);
        assert_eq!(things, 545, "{}", unit.0);
        assert!(moved <= 4, "{}: {moved} things", unit.0);
    }
}

/// Test set B of SPIKE-75: twelve chains of five edits, with the seed of each.
const SET_B: [(&str, u64); 12] = [
    (include_str!("../../../corpus/horse/0012.horse"), 21),
    (include_str!("../../../corpus/horse/0024.horse"), 22),
    (include_str!("../../../corpus/horse/0044.horse"), 23),
    (include_str!("../../../corpus/horse/0054.horse"), 24),
    (include_str!("../../../corpus/horse/0071.horse"), 25),
    (include_str!("../../../corpus/horse/0097.horse"), 26),
    (include_str!("../../../corpus/horse/0115.horse"), 27),
    (include_str!("../../../corpus/horse/0130.horse"), 28),
    (include_str!("../../../corpus/horse/0150.horse"), 29),
    (include_str!("../../../corpus/horse/0181.horse"), 30),
    (include_str!("../../../corpus/horse/0193.horse"), 31),
    (include_str!("../../../corpus/horse/0213.horse"), 32),
];

// A random edit adds links against the earlier ranks, which force a change.
#[test]
fn a_diff_of_a_random_edit_moves_few_earlier_things() {
    for unit in UNITS {
        let (mut things, mut moved) = (0, 0);
        for (source, seed) in SET_B {
            let count = reordered_in_diffs(&random_edits(source, seed, 5), unit);
            things += count.0;
            moved += count.1;
        }
        println!("{}: {moved} of {things}", unit.0);
        assert!(moved * 25 <= things, "{}: {moved} of {things}", unit.0);
    }
}
