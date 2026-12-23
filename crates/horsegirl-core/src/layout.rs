//! The layered layout: rank, order, place and route. The sequence solver of
//! a story is [`sequence`], the storyline solver of a story is [`storyline`],
//! the radial solver of rings around a centre is [`radial`], the grid solver
//! of a matrix is [`grid`], and the nested solver of a treemap is [`nested`]:
//! each is a module of its own.
//!
//! A flow reads from left to right. The rank phase gives each node a column,
//! so that a link goes from a lower rank to a higher one. The order phase
//! sorts each rank to cross few links, and keeps each link on one side of a
//! group that holds neither of its ends. The place phase sets the position
//! of each node along its rank. A group stays in one piece: its box holds
//! its nodes and no other node. The route phase draws each link as a path at
//! right angles that crosses no box of a node. A path can still pass through
//! a group that holds neither end of its link, where the order phase finds
//! no order that keeps it out.
//!
//! A link can start or end at a group. The rank phase reads it as a link to
//! each node that the group holds, so the group ranks as one unit after a
//! node that links to it. The link then runs to a port: a point of the group
//! in its rank that is nearest to the other end, outside every group inside
//! it. The path ends where it meets the border of the group, so it enters no
//! box inside the group. When other links put nodes of the group on both
//! sides of the other end, the port is in a middle rank, inside the group
//! box, and the path stops where it meets the border on its way to the port.
//!
//! A lens can pin the ranks, as lanes does with the steps of a story. Then
//! the rank phase does not run, every top-level group is a lane across every
//! rank, and the order phase keeps the lanes in the order of the graph.
//!
//! The SVG picture reads from left to right, in px. A picture on a terminal
//! reads from top to bottom, in character cells: the terminal is wide enough
//! for the widest rank and scrolls for the rest (SPIKE-187). The phases are
//! written for left to right, and down is the same layout with the two axes
//! swapped, but for the room of the name of a group, which stays at the top.
//! The comments of the phases speak of left to right.
//!
//! The phases use sums, differences, halves and means only, and they iterate
//! no hash map, so the same graph gives the same bits on every machine.

pub mod grid;
pub mod nested;
mod order;
mod place;
pub mod radial;
mod rank;
mod route;
mod seed;
pub mod sequence;
pub mod storyline;
mod through;

use crate::sort;
use std::collections::BTreeMap;

use crate::scene::{HEAD_LENGTH, LABEL_CUT, Point, Rect};
use crate::text::Size;
use route::{Bands, Routes};
use seed::Earlier;
pub use seed::{Seed, moved};

/// The way the ranks run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Rank 0 is the leftmost column, and each rank is a column.
    Across,
    /// Rank 0 is the topmost row, and each rank is a row.
    Down,
}

/// The distances that the layout keeps, in the unit of the sizes in the
/// [`Graph`]. "Across a rank" is along the ranks: to the right for
/// [`Direction::Across`], down for [`Direction::Down`]. "Along a rank" is the
/// other axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spacing {
    /// The least distance between two boxes of one rank.
    pub node_gap: f64,
    /// The least distance between a link that passes a rank and what is
    /// beside it, and between two lines of links that are beside each other.
    pub bend_gap: f64,
    /// The least distance between the boxes of two neighbouring ranks. Many
    /// lines or a wide label between two ranks make the distance larger.
    pub rank_gap: f64,
    /// The distance from the border of a group to what it holds.
    pub group_pad: f64,
    /// The room at the top of a group for its name.
    pub group_title: f64,
    /// The room between a border of a group and a label that the layout
    /// moved off that border.
    pub label_clear: f64,
    /// The room between a label and each end of its corridor: the arrow head
    /// that ends there, and the cut of the line before the label.
    pub label_pad: f64,
    /// The least room between two labels of one corridor.
    pub label_space: f64,
    /// The least room between a label and a line of another link. The SVG
    /// backend stops the line of the label's own link this far from it.
    pub line_space: f64,
    /// Two lines across a corridor that are closer than this read as one.
    pub close: f64,
    /// Every position is a whole number: the layout rounds each one down at
    /// the end. With whole sizes and whole spacings, a distance that the
    /// phases keep at least a whole number apart stays at least that number,
    /// so two lines that the phases keep apart never share a unit.
    pub whole: bool,
}

impl Spacing {
    /// The spacings of the SVG picture, in px.
    pub const PIXELS: Self = Self {
        node_gap: 24.0,
        bend_gap: 12.0,
        rank_gap: 64.0,
        group_pad: 14.0,
        group_title: 30.0,
        label_clear: 3.0,
        label_pad: HEAD_LENGTH + LABEL_CUT,
        label_space: 4.0,
        line_space: 3.0,
        close: 4.0,
        whole: false,
    };

    /// The spacings of a picture on a grid of character cells. One unit is
    /// one cell, and a position names the cell whose top left corner it is.
    /// The name of a group takes the row under its top border, and an
    /// arrow head takes one cell.
    pub const CELLS: Self = Self {
        node_gap: 2.0,
        bend_gap: 2.0,
        rank_gap: 4.0,
        group_pad: 2.0,
        group_title: 3.0,
        label_clear: 1.0,
        label_pad: 2.0,
        label_space: 2.0,
        line_space: 2.0,
        close: 1.0,
        whole: true,
    };
}

/// How the layout lays a graph out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub direction: Direction,
    pub spacing: Spacing,
}

impl Options {
    /// The SVG picture: across, in px.
    pub const PIXELS: Self = Self {
        direction: Direction::Across,
        spacing: Spacing::PIXELS,
    };

    /// The text picture: down, in whole character cells.
    pub const CELLS: Self = Self {
        direction: Direction::Down,
        spacing: Spacing::CELLS,
    };
}

/// What the layout places: boxes, the groups that hold them, and links.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub groups: Vec<Group>,
    /// Each link, as the end it starts at and the end it ends at.
    pub links: Vec<(End, End)>,
    /// The size of the label of each link, in the order of `links`. A link
    /// with `None` or with no entry has no label.
    pub labels: Vec<Option<Size>>,
    /// The ranks that a lens fixes. `None` lets the rank phase rank the nodes.
    pub pin: Option<Pin>,
}

/// The ranks of a lanes picture, which the lens fixes from the steps of a
/// story. The rank phase does not run, and every top-level group is a lane:
/// it spans every rank, and the lanes keep the order of [`Graph::groups`]
/// from the top of the page to the bottom, in every rank.
///
/// Every link joins two nodes. It goes to a node of a higher rank, or from a
/// node to itself. A link through a lane between its two ends stays there: that is
/// a handoff between two lanes that are not neighbours.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pin {
    /// The rank of each node, in the order of [`Graph::nodes`].
    pub ranks: Vec<usize>,
}

/// One end of a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The index of a node.
    Node(usize),
    /// The index of a group. The link meets the border of the group box. A
    /// link cannot join a group to itself or to a node or a group inside it,
    /// and the group holds at least one node.
    Group(usize),
}

/// A box of a known size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub width: f64,
    pub height: f64,
    /// The index of the group that holds the node.
    pub group: Option<usize>,
}

/// A box around nodes and around other groups.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Group {
    /// The index of the group that holds this group. No group holds itself,
    /// directly or through other groups.
    pub parent: Option<usize>,
    /// The width of the name of the group. The box is at least this wide
    /// plus [`Spacing::group_pad`] on each side, so the name stays inside it.
    pub width: f64,
}

/// Where everything is. Each list has the order of its list in the [`Graph`].
///
/// The top left corner of the picture is at `0, 0`: no box and no bend has a
/// negative position. The box of a label can pass that corner, when the
/// label is on the topmost line of the picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub nodes: Vec<Rect>,
    /// `None` for a group that holds no node.
    pub groups: Vec<Option<Rect>>,
    /// The rank of each node. Rank 0 is the leftmost column across, and the
    /// topmost row down.
    pub ranks: Vec<usize>,
    /// For each link, the point where it passes each rank between its two
    /// ends, from its start to its end. A link between neighbouring ranks has
    /// none, and a link from a node to itself has none. The path of the link
    /// passes the rank at this height, or up to half of
    /// [`Spacing::bend_gap`] from it.
    pub bends: Vec<Vec<Point>>,
    /// The path of each link: its points from its start to its end. Each
    /// part of a path is level or upright. A path starts on the border of
    /// the box of its first end, ends on the border of the box of its
    /// second end, and crosses no box of a node. It can pass through the box
    /// of a group that holds neither of its two nodes, where the order phase
    /// finds no order of the ranks that keeps it out. Some graphs have no
    /// such order: two groups under one parent can each have a link to a
    /// third group that only goes through the other.
    pub paths: Vec<Vec<Point>>,
    /// The centre of the label of each link that has one. It is on the path
    /// of the link, or on cells up to half the label and a cell beside it
    /// along the rank, so that the label still touches its line. A label of
    /// the size in the [`Graph`] overlaps no box of a node there. It lies
    /// across no border of a group when its upright line has a height that
    /// is clear of every border. It covers no other
    /// label between the same two ranks, unless it moved off a border and
    /// every height off the borders covers one. No line of another link
    /// between the same two ranks crosses it where its path has such a
    /// place, but a line that it shares with another link can run under it.
    pub labels: Vec<Option<Point>>,
    /// The seed of this picture, for [`layout`] with the same graph and
    /// options. The doc of [`layout`] says when that gives this picture again.
    pub seed: Seed,
}

/// One entry of a rank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Node,
    /// The point where a link passes a rank between its two ends.
    Bend,
    /// Holds the place of a group in a rank where the group has nothing else,
    /// so that the order of the rank keeps other nodes out of the group box.
    Marker,
}

#[derive(Debug)]
struct Item {
    kind: Kind,
    width: f64,
    height: f64,
    /// The room that the item keeps free along the rank at each side of its
    /// box, for the labels of its loops. The lines of the item stay inside
    /// `height`.
    margin: f64,
    rank: usize,
    /// The groups around the item, outermost first.
    chain: Vec<usize>,
}

impl Item {
    /// Half the room that the item takes along the rank.
    fn half(&self) -> f64 {
        self.height / 2.0 + self.margin
    }
}

/// The graph as the order phase and the place phase read it.
#[derive(Debug)]
struct Net {
    /// The nodes of the graph first, in their order, then bends and markers.
    items: Vec<Item>,
    /// The items of each rank, from the top of the page to the bottom.
    layers: Vec<Vec<usize>>,
    /// Each part of a link between two neighbouring ranks, lower rank first.
    steps: Vec<(usize, usize)>,
    /// The items of each link, lower rank first. Empty for a link from a node
    /// to itself.
    paths: Vec<Vec<usize>>,
    /// The index in `steps` of the first step of each link.
    first_steps: Vec<usize>,
    /// The first and the last rank of each group that holds a node.
    spans: Vec<Option<(usize, usize)>>,
    /// The graph is pinned: the groups keep their order, and the order phase
    /// moves no group.
    lanes: bool,
    spacing: Spacing,
    /// The ranks run down the page, so the axes of the net are the axes of
    /// the picture swapped. The name of a group is then at the start of its
    /// first rank, and the width of the name is along the ranks.
    down: bool,
    /// The moves off the plain routes that the route phase can make.
    moves: Moves,
}

/// The moves that make a picture down on cells easier to read, and can make
/// it wider.
#[derive(Clone, Copy, Debug, Default)]
struct Moves {
    /// A label on a shared line can give its step a port of its own.
    ports: bool,
    /// The heads of a side of a box leave the column of the other links.
    heads: bool,
}

impl Net {
    /// The room for the name of a group at the top of the group along the
    /// ranks. Down, the name is across the ranks instead.
    fn title_along(&self) -> f64 {
        if self.down {
            0.0
        } else {
            self.spacing.group_title
        }
    }

    /// The bands of the two borders of a group from `top` to `bottom` that
    /// a label keeps out of. Across, a border is a line on each edge, and
    /// the top band also holds the name. On cells, a border is the first
    /// and the last cell of the box. The layout rounds each edge down to a
    /// whole cell at the end, so the bands are the cells that the edges round
    /// to.
    fn borders(&self, top: f64, bottom: f64) -> [(f64, f64); 2] {
        if self.spacing.whole {
            let (top, bottom) = (top.floor(), bottom.floor());
            [
                (top, top + self.title_along().max(1.0)),
                (bottom - 1.0, bottom),
            ]
        } else {
            [(top, top + self.title_along()), (bottom, bottom)]
        }
    }
}

/// Places every node and every group of `graph`.
///
/// A seed holds an earlier picture. The layout draws the kept picture and the
/// fresh one, and a swept one too when the seed lacks an entry or the earlier
/// picture had others. When a new node makes the kept picture too large, it
/// draws one more that keeps the order, with the new items first where they
/// tie. It returns the one that changes little and crosses few
/// links, and none whose nodes take more than 1.3 times the area that they
/// take in the fresh picture. The boxes of groups do not count. With
/// [`Seed::keep`] it returns the kept picture, however large.
///
/// The seed need not cover the graph: after an edit, new things have no entry.
/// In the kept picture, a link between nodes of the earlier picture points the
/// way it did, and each node keeps its earlier rank unless a new link needs a
/// higher one. Each rank keeps its earlier order, and a new item goes to the
/// mean of its neighbours. No sweep, exchange or pass search runs. Each item
/// with an earlier centre wants that centre in the place phase, which starts
/// at the earlier picture. A pin keeps its ranks, and the lanes keep their
/// order. On cells, the layout reads the label rooms of the seed and looks for
/// more room only for the label of a new link. [`Seed`] says which entries of
/// a seed count as absent. A seed with no entry that counts for a node gives
/// the fresh picture.
///
/// A picture that this function chose for the seed of an earlier picture,
/// seeded with its own [`Layout::seed`], has the same ranks and boxes. A point
/// of a path can differ in its last bits, and in rare cases a label moves. A
/// seed that no picture gave, or a picture that [`Seed::keep`] kept, can give
/// a picture that moves.
///
/// # Panics
///
/// When a link names a node or a group that is not in the graph, when a node
/// or a group names a group that is not in the graph, or when a link joins a
/// group to itself or to a node or a group inside it, or ends at a group that
/// holds no node. When the graph is pinned: when the pin has not one rank
/// for each node, when a link starts or ends at a group, or when a link goes
/// to a rank that is not higher than its start and is not a link from a node
/// to itself.
#[must_use]
pub fn layout(graph: &Graph, options: &Options, seed: Option<&Seed>) -> Layout {
    // A seed that knows no node keeps nothing.
    let seed = seed.filter(|seed| seed.knows_a_node(graph));
    let seed = seed.map(|seed| seed.close_ranks(graph));
    match &seed {
        None => solve(graph, options, Start::Fresh).picture,
        Some(seed) if seed.keep => solve(graph, options, Start::Kept(seed)).picture,
        Some(seed) => choose(candidates(graph, options, seed), seed, options),
    }
}

/// Where the order phase and the place phase start.
#[derive(Clone, Copy, Debug)]
enum Start<'a> {
    /// From the links alone.
    Fresh,
    /// From the earlier picture, whose order stays.
    Kept(&'a Seed),
    /// As `Kept`, with each new item before the items that it ties with.
    Tucked(&'a Seed),
    /// From the earlier picture, whose order the sweeps then improve.
    Swept(&'a Seed),
}

impl<'a> Start<'a> {
    fn seed(self) -> Option<&'a Seed> {
        match self {
            Start::Fresh => None,
            Start::Kept(seed) | Start::Tucked(seed) | Start::Swept(seed) => Some(seed),
        }
    }
}

/// The most area that a picture can take after an edit, as a multiple of the
/// area of the fresh picture. SPIKE-75 chose it with [`MOVE_COST`].
const MOST_AREA: f64 = 1.3;

/// The cost of one moved thing, in crossings.
const MOVE_COST: f64 = 0.5;

/// A picture, and what the phases read to draw it.
struct Solved {
    picture: Layout,
    /// The work of the pass search, which a test bounds.
    #[cfg_attr(not(test), expect(dead_code))]
    work: usize,
    /// For each node, whether the seed gave it a centre that counts.
    known: Vec<bool>,
    /// The seed gave a place to every node, link and group.
    covered: bool,
}

/// The pictures to choose from when the graph has a seed: the kept one, the
/// tucked one when a new node made the kept one too large, the swept one after
/// an edit, and the fresh one.
///
/// When the graph has exactly the entries of the earlier one, nothing calls
/// for a new order, so no sweep runs.
fn candidates(graph: &Graph, options: &Options, seed: &Seed) -> Vec<Solved> {
    let kept = solve(graph, options, Start::Kept(seed));
    let edited = !(seed.complete && kept.covered);
    let swept = edited.then(|| solve(graph, options, Start::Swept(seed)));
    let fresh = solve(graph, options, Start::Fresh);
    // A new item that ties with an earlier one goes after it. That can start a
    // new row past the edge of the picture while there is room before it.
    let grown = area(&kept.picture) > MOST_AREA * area(&fresh.picture);
    let tucked =
        (grown && kept.known.contains(&false)).then(|| solve(graph, options, Start::Tucked(seed)));
    [Some(kept), tucked, swept, Some(fresh)]
        .into_iter()
        .flatten()
        .collect()
}

/// The picture that changes little and crosses few links, among the
/// [`candidates`] that are not much larger than the fresh one, which is the
/// last. Of two with equal costs the first stays. With no swept picture the
/// graph is that of the earlier picture, so the kept one stays whatever it
/// crosses.
fn choose(mut candidates: Vec<Solved>, seed: &Seed, options: &Options) -> Layout {
    let fresh = candidates.len() - 1;
    let most = MOST_AREA * area(&candidates[fresh].picture);
    let known = candidates[0].known.clone();
    let mut best: Option<(f64, usize)> = None;
    for (index, Solved { picture, .. }) in candidates.iter().enumerate() {
        if index != fresh && area(picture) > most {
            continue;
        }
        let cost = if fresh == 1 {
            real(index)
        } else {
            let moved = seed.moved(picture, &known, options);
            real(crossings(&picture.paths)) + MOVE_COST * real(moved)
        };
        if best.is_none_or(|(least, _)| cost < least) {
            best = Some((cost, index));
        }
    }
    let index = best.map_or(fresh, |(_, index)| index);
    candidates.swap_remove(index).picture
}

/// The area from the origin to the far edges of the boxes of the nodes.
fn area(picture: &Layout) -> f64 {
    let far = |edge: fn(&Rect) -> f64| picture.nodes.iter().map(edge).fold(0.0, f64::max);
    far(|r| r.x + r.width) * far(|r| r.y + r.height)
}

/// One picture of `graph`.
fn solve(graph: &Graph, options: &Options, start: Start) -> Solved {
    let whole = options.spacing.whole;
    let mut solved = match options.direction {
        Direction::Across => lay_out(graph, options, (&[], Moves::default()), start),
        // The phases rank across. Down is the same layout turned over its
        // diagonal: the graph goes in with its two axes swapped, and the
        // picture comes out swapped back.
        Direction::Down if whole => down_on_cells(graph, options, start),
        Direction::Down => {
            let mut turned = lay_out(&transposed(graph), options, (&[], Moves::default()), start);
            transpose(&mut turned.picture);
            turned
        }
    };
    if whole {
        to_whole(&mut solved.picture);
    }
    solved
}

/// How many times a picture down on cells is laid out again with more room
/// for the labels that cover the line of another link.
const ROOM_ROUNDS: usize = 3;

/// The picture down on cells. A labelled link can take a port of its own
/// there, and arrow heads can take a column of their own. Each move can take
/// the picture past the width that the text backend refuses. Such a picture
/// does not stay: the layout gives up the ports, the columns of the heads or
/// both, and the seed says so, which keeps the picture still. The layout does
/// not know a width that a caller gives the backend, so it holds to the
/// default.
fn down_on_cells(graph: &Graph, options: &Options, start: Start) -> Solved {
    let seed = start.seed();
    let no_ports = seed.is_some_and(|seed| seed.no_ports);
    let no_heads = seed.is_some_and(|seed| seed.no_heads_apart);
    let lay = |moves: Moves| {
        let mut solved = rooms_down(graph, options, start, moves);
        solved.picture.seed.no_ports = !moves.ports;
        solved.picture.seed.no_heads_apart = !moves.heads;
        solved
    };
    // The columns of the heads come first: a picture that is too wide with
    // and without them keeps them, for a caller that allows more width.
    // The picture of the file itself that kept them so holds still: its own
    // seed could give up the columns and fit.
    let held = seed.is_some_and(|seed| seed.complete && seed.no_ports && !seed.no_heads_apart);
    let mut widest = None;
    for (ports, heads) in [(true, true), (false, true), (true, false), (false, false)] {
        if (ports && no_ports) || (heads && no_heads) || (!heads && held) {
            continue;
        }
        let solved = lay(Moves { ports, heads });
        if drawn_width(graph, &solved.picture) <= real(crate::terminal::WIDTH) {
            return solved;
        }
        if !ports && (heads || no_heads) {
            widest = Some(solved);
        }
    }
    widest.expect("one set of moves has no port")
}

/// The columns that the text backend draws of a picture in whole cells: from
/// the first column that a box, a line or a label takes to the last one. The
/// scene moves a picture to its first column.
fn drawn_width(graph: &Graph, picture: &Layout) -> f64 {
    let boxes = picture.nodes.iter().chain(picture.groups.iter().flatten());
    let boxes = boxes.map(|r| (r.x, r.x + r.width));
    let lines = picture.paths.iter().flatten().map(|p| (p.x, p.x + 1.0));
    let labels = picture.labels.iter().enumerate().filter_map(|(link, at)| {
        let (at, size) = (at.as_ref()?, label(graph, link)?);
        let left = (at.x - size.width / 2.0 + 0.5).floor();
        Some((left, left + size.width))
    });
    let spans = boxes.chain(lines).chain(labels);
    let (left, right) = spans.fold((f64::INFINITY, 0.0_f64), |(left, right), span| {
        (left.min(span.0), right.max(span.1))
    });
    right - left.min(right)
}

/// The picture down on cells, with the moves of `moves`. The place
/// phase keeps room along the rank for
/// half of each label at each side of the items of its step
/// ([`label_rooms`]). A label that runs along a track between two items, or
/// beside a line that two links share, can still find no spot off the lines
/// of the other links: the items of the corridor stand too close. Each such
/// label then gets more room, half its length each round, and the graph is
/// laid out again. The picture whose labels cover the fewest lines stays, and of
/// two with as few, the first, which is the narrower.
///
/// Room for one label should cost about its own length across the rank. A
/// round that widens the picture more than the longest label that covered a
/// line in the first round moved the whole layout, and it can make a flow
/// that fits a terminal too wide for it, so such a round never stays.
///
/// With a seed, a label of the earlier picture keeps the room that the
/// earlier picture gave it. Only the label of a new link gets more: another
/// round for an earlier label would move a picture that the seed holds still.
fn rooms_down(graph: &Graph, options: &Options, start: Start, moves: Moves) -> Solved {
    let seed = start.seed();
    let turned = transposed(graph);
    let mut more = seed.map_or_else(|| vec![0.0; graph.links.len()], |seed| seed.rooms(graph));
    let mut best: Option<(usize, Solved)> = None;
    let mut widest = f64::INFINITY;
    for _ in 0..=ROOM_ROUNDS {
        let mut solved = lay_out(&turned, options, (&more, moves), start);
        let picture = &mut solved.picture;
        transpose(picture);
        picture.seed.rooms.clone_from(&more);
        to_whole(picture);
        let covering = covering_labels(graph, picture);
        let growing: Vec<usize> = (covering.iter().copied())
            .filter(|&link| seed.is_none_or(|seed| !seed.has_link(link)))
            .collect();
        if best.is_none() {
            let longest = growing
                .iter()
                .filter_map(|&link| label(graph, link))
                .map(|size| size.width)
                .fold(0.0, f64::max);
            widest = width(picture) + longest;
        }
        let keep = width(picture) <= widest
            && best
                .as_ref()
                .is_none_or(|(count, _)| covering.len() < *count);
        let done = growing.is_empty();
        if keep {
            best = Some((covering.len(), solved));
        }
        if done {
            break;
        }
        for link in growing {
            more[link] += label(graph, link).map_or(0.0, |size| (size.width / 2.0).ceil());
        }
    }
    best.map(|(_, solved)| solved)
        .expect("the first round lays the graph out")
}

/// The right edge of the furthest box or group of `picture`.
fn width(picture: &Layout) -> f64 {
    picture
        .nodes
        .iter()
        .chain(picture.groups.iter().flatten())
        .map(|r| r.x + r.width)
        .fold(0.0, f64::max)
}

/// Each link whose label, drawn in whole cells as the text backend draws it,
/// lies on a cell of the line of another link. A cell that the two links
/// share counts: a reader cannot tell which of them the label names.
fn covering_labels(graph: &Graph, picture: &Layout) -> Vec<usize> {
    let mut found = Vec::new();
    for (link, centre) in picture.labels.iter().enumerate() {
        let (Some(centre), Some(size)) = (centre, label(graph, link)) else {
            continue;
        };
        // The scene puts the first cell of a label where its centre rounds
        // to, less half its length (`scene::centred`).
        let left = (centre.x - size.width / 2.0 + 0.5).floor();
        let right = left + size.width - 1.0;
        let row = (centre.y - size.height / 2.0 + 0.5).floor();
        let covers = picture
            .paths
            .iter()
            .enumerate()
            .filter(|&(other, _)| other != link)
            .flat_map(|(_, path)| path.windows(2))
            .any(|pair| {
                let (a, b) = (pair[0], pair[1]);
                a.x.min(b.x) <= right
                    && left <= a.x.max(b.x)
                    && a.y.min(b.y) <= row
                    && row <= a.y.max(b.y)
            });
        if covers {
            found.push(link);
        }
    }
    found
}

/// The graph with the two axes of each size swapped.
fn transposed(graph: &Graph) -> Graph {
    let mut graph = graph.clone();
    for node in &mut graph.nodes {
        (node.width, node.height) = (node.height, node.width);
    }
    for size in graph.labels.iter_mut().flatten() {
        (size.width, size.height) = (size.height, size.width);
    }
    graph
}

/// Swaps the two axes of every position of the picture.
fn transpose(picture: &mut Layout) {
    let boxes = picture.nodes.iter_mut();
    for r in boxes.chain(picture.groups.iter_mut().flatten()) {
        *r = Rect {
            x: r.y,
            y: r.x,
            width: r.height,
            height: r.width,
        };
    }
    let points = picture.bends.iter_mut().chain(&mut picture.paths).flatten();
    for p in points.chain(picture.labels.iter_mut().flatten()) {
        *p = Point { x: p.y, y: p.x };
    }
}

/// Rounds every position down to a whole number. A box keeps its far edges
/// where they round to, so a box of a whole size keeps its size, and a path
/// that ends on a border still ends on it.
fn to_whole(picture: &mut Layout) {
    let boxes = picture.nodes.iter_mut();
    for r in boxes.chain(picture.groups.iter_mut().flatten()) {
        let (x, y) = (r.x.floor(), r.y.floor());
        *r = Rect {
            x,
            y,
            width: (r.x + r.width).floor() - x,
            height: (r.y + r.height).floor() - y,
        };
    }
    let points = picture.bends.iter_mut().chain(&mut picture.paths).flatten();
    for p in points.chain(picture.labels.iter_mut().flatten()) {
        *p = Point {
            x: p.x.floor(),
            y: p.y.floor(),
        };
    }
}

/// The layout. A graph laid out [`Direction::Down`] comes in with its axes swapped.
///
/// `more` holds, for each link, room along the rank that each item of the
/// step of its label keeps besides what [`label_rooms`] gives it. `moves`
/// holds the moves that the route phase can make (`route`).
fn lay_out(
    graph: &Graph,
    options: &Options,
    (more, moves): (&[f64], Moves),
    start: Start,
) -> Solved {
    let seed = start.seed();
    let chains = chains(&graph.groups);
    let held = held(graph, &chains);
    let sets: Vec<(Vec<usize>, Vec<usize>)> = graph
        .links
        .iter()
        .map(|&(from, to)| {
            let (from, to) = (nodes_of(&held, from), nodes_of(&held, to));
            assert!(
                !from.is_empty() && !to.is_empty(),
                "a link ends at a group that holds no node"
            );
            let alone = from.len() == 1 && from == to;
            assert!(
                alone || !from.iter().any(|node| to.contains(node)),
                "a link joins a group to itself or to what it holds"
            );
            (from, to)
        })
        .collect();
    let (reversed, ranks) = ranked(graph, &sets, seed);
    let forward_ends: Vec<(End, End)> = graph
        .links
        .iter()
        .zip(&reversed)
        .map(|(&(from, to), &back)| if back { (to, from) } else { (from, to) })
        .collect();
    let forward: Vec<(usize, usize)> = sets
        .iter()
        .zip(&reversed)
        .map(|((from, to), &back)| {
            let set = if back {
                (&to[..], &from[..])
            } else {
                (&from[..], &to[..])
            };
            stand_ins(set, &ranks)
        })
        .collect();
    let (loops, turns) = loops(graph, options);
    let mut net = build(
        graph,
        (&chains, options),
        &forward,
        &forward_ends,
        &ranks,
        &loops,
    );
    net.moves = moves;
    if net.down {
        label_rooms(graph, &mut net, more);
    }
    let ends = (&forward[..], &reversed[..]);
    let earlier = seed.and_then(|seed| Earlier::new(seed, &net, graph, ends, &ranks));
    let (work, swept) = match &earlier {
        Some(earlier) => {
            let tuck = matches!(start, Start::Tucked(_));
            let keys = order::kept(&mut net, &graph.groups, earlier, tuck);
            if matches!(start, Start::Swept(_)) {
                order::improve(&mut net, &graph.groups, keys)
            } else {
                (0, net.layers.clone())
            }
        }
        None => order::order(&mut net, &graph.groups),
    };
    let parts = Parts {
        earlier: earlier.as_ref(),
        chains: &chains,
        forward: &forward,
        turns: &turns,
        loops: &loops,
        reversed: &reversed,
        ranks: &ranks,
    };
    let mut picture = draw(graph, &net, &parts);
    // The exchange of neighbours counts the crossings of straight steps
    // between ranks, and the drawing routes each step through tracks, so the
    // exchange can leave more crossings in the drawing. With no group, the
    // order of the sweeps is drawn too, and the picture with fewer crossings
    // stays. With groups, a pass through a group has to be weighed against a
    // crossing first: item 0166. A kept order has no sweeps, so
    // it is the one drawing.
    if graph.groups.is_empty() && swept != net.layers {
        net.layers = swept;
        let other = draw(graph, &net, &parts);
        if crossings(&other.paths) < crossings(&picture.paths) {
            picture = other;
        }
    }
    let count = graph.nodes.len();
    let known = earlier.as_ref().map_or_else(
        || vec![false; count],
        |earlier| earlier.items[..count].iter().map(Option::is_some).collect(),
    );
    let links = 0..graph.links.len();
    let covered = earlier.is_some_and(|earlier| earlier.covers(&net))
        && seed.is_some_and(|seed| links.clone().all(|link| seed.has_link(link)));
    Solved {
        picture,
        work,
        known,
        covered,
    }
}

/// The links that the layout turns round, and the rank of each node. `sets`
/// holds the nodes at the two ends of each link.
fn ranked(
    graph: &Graph,
    sets: &[(Vec<usize>, Vec<usize>)],
    seed: Option<&Seed>,
) -> (Vec<bool>, Vec<usize>) {
    if let Some(pin) = &graph.pin {
        return (vec![false; sets.len()], pinned(graph, pin));
    }
    let count = graph.nodes.len();
    let (reversed, apart) = orient(&vec![None; sets.len()], &vec![None; count], sets);
    let Some(seed) = seed else {
        return (reversed, rank::rank(count, &apart));
    };
    let ranks = seed.ranks(count, &apart).unwrap_or_else(|| {
        let earlier = seed.known_ranks(count);
        let ways = rank::ways(sets, &earlier, &reversed);
        let (_, apart) = orient(&ways, &earlier, sets);
        rank::kept(&earlier, &apart)
    });
    let settled: Vec<Option<usize>> = ranks.iter().copied().map(Some).collect();
    let ways = rank::ways(sets, &settled, &reversed);
    let reversed = (ways.into_iter().zip(reversed))
        .map(|(way, fresh)| way.unwrap_or(fresh))
        .collect();
    (reversed, ranks)
}

/// The ranks of a pinned graph, after a check of the contract of [`Pin`].
fn pinned(graph: &Graph, pin: &Pin) -> Vec<usize> {
    assert_eq!(
        pin.ranks.len(),
        graph.nodes.len(),
        "a pin has one rank for each node"
    );
    for &ends in &graph.links {
        let (End::Node(from), End::Node(to)) = ends else {
            panic!("a link of a pinned graph joins two nodes");
        };
        assert!(
            from == to || pin.ranks[from] < pin.ranks[to],
            "a link of a pinned graph goes to a higher rank"
        );
    }
    pin.ranks.clone()
}

/// What the phases after the order phase read, besides the graph and the net.
struct Parts<'a> {
    earlier: Option<&'a Earlier>,
    chains: &'a [Vec<usize>],
    forward: &'a [(usize, usize)],
    turns: &'a [Option<Turn>],
    loops: &'a [Room],
    reversed: &'a [bool],
    ranks: &'a [usize],
}

/// Places, routes and draws the net in the order of its ranks.
fn draw(graph: &Graph, net: &Net, parts: &Parts) -> Layout {
    let &Parts {
        earlier,
        chains,
        forward,
        turns,
        loops,
        reversed,
        ranks,
    } = parts;
    let (centres, edges) = place::place(net, &graph.groups, (&graph.labels, chains), earlier);
    let keep_out = label_bands(graph, net, chains, &edges);
    let mut looped = vec![0; graph.nodes.len()];
    for &ends in &graph.links {
        if let (End::Node(from), End::Node(to)) = ends
            && from == to
        {
            looped[from] += 1;
        }
    }
    let labels = label_sizes(graph, net);
    let routes = route::route(net, &centres, &labels, &keep_out, &looped, reversed);
    let columns = columns(net, &graph.groups, chains, &routes.gaps);
    let (nodes, groups) = boxes(net, &centres, &edges, &columns, loops);
    let (paths, mut labels) = paths(
        graph,
        net,
        (&nodes, &groups),
        &columns,
        &routes,
        (turns, forward),
    );
    for link in 0..labels.len() {
        if let (Some(centre), Some(size)) = (labels[link], label(graph, link)) {
            let around = around_link(graph, chains, link);
            let other: Vec<Rect> = groups
                .iter()
                .enumerate()
                .filter(|(g, _)| !around.contains(g))
                .filter_map(|(_, group)| *group)
                .collect();
            let others: Vec<Rect> = (0..labels.len())
                .filter(|&other| other != link)
                .filter_map(|other| Some(around_label(labels[other]?, label(graph, other)?)))
                .collect();
            let y = off_borders(
                (centre, size, &paths[link]),
                &groups,
                (&other, &others),
                (net, net.spacing.label_clear),
            );
            labels[link] = Some(Point { x: centre.x, y });
        }
    }
    let bends = bends(net, &centres, &columns);
    let mut picture = Layout {
        nodes,
        groups,
        ranks: ranks.to_vec(),
        bends,
        paths,
        labels,
        seed: Seed::default(),
    };
    // A link that the layout turned round has its points in the order of the
    // link as the file states it.
    for (link, _) in reversed.iter().enumerate().filter(|(_, back)| **back) {
        picture.bends[link].reverse();
        picture.paths[link].reverse();
    }
    // Across, the corner of the boxes and the lines is the origin, and the
    // positions of the SVG picture rest on it. Down, a label can reach past
    // the side of every box, and a grid of cells has no column before its
    // first one.
    let sizes: &[Option<Size>] = if net.down { &graph.labels } else { &[] };
    let shift = to_origin(&mut picture, sizes, net.spacing.whole);
    let count = graph.nodes.len();
    picture.seed = seed::capture(net, count, reversed, (&centres, &edges), shift);
    picture
}

/// How many points two paths cross at: a level part of one path and an
/// upright part of another, each strictly inside the other.
fn crossings(paths: &[Vec<Point>]) -> usize {
    let mut level = Vec::new();
    let mut upright = Vec::new();
    for (link, path) in paths.iter().enumerate() {
        for pair in path.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if a.y - b.y == 0.0 {
                level.push((link, a.y, a.x.min(b.x), a.x.max(b.x)));
            } else if a.x - b.x == 0.0 {
                upright.push((link, a.x, a.y.min(b.y), a.y.max(b.y)));
            }
        }
    }
    let mut count = 0;
    for &(one, y, left, right) in &level {
        for &(other, x, top, bottom) in &upright {
            let inside = left < x && x < right && top < y && y < bottom;
            count += usize::from(one != other && inside);
        }
    }
    count
}

/// The nodes that each group holds, at any depth, in the order of the graph.
fn held(graph: &Graph, chains: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut held = vec![Vec::new(); graph.groups.len()];
    for (node, at) in graph.nodes.iter().enumerate() {
        for &g in at.group.map_or(&[][..], |g| &chains[g]) {
            held[g].push(node);
        }
    }
    held
}

/// The nodes that the rank phase reads for one end of a link.
fn nodes_of(held: &[Vec<usize>], end: End) -> Vec<usize> {
    match end {
        End::Node(node) => vec![node],
        End::Group(group) => held[group].clone(),
    }
}

/// The node at each end of a link that the order, place and route phases
/// read: the last node of the first end, and the first node of the second
/// end after it. When every node of the second end is after every node of
/// the first end, these are the nodes of the two ends that are nearest to
/// each other.
fn stand_ins((from, to): (&[usize], &[usize]), ranks: &[usize]) -> (usize, usize) {
    if let ([a], [b]) = (from, to)
        && a == b
    {
        return (*a, *b);
    }
    // `orient` gives each link one pair of nodes that it ranks in order, so
    // a node with a node of the second end after it exists. The first of the
    // highest rank is the stand-in, and so on, so the choice is the same on
    // every machine.
    let before = |a: usize| to.iter().any(|&b| ranks[a] < ranks[b]);
    let first = from.iter().copied().filter(|&a| before(a));
    let a = first.fold(None, |best: Option<usize>, a| match best {
        Some(b) if ranks[b] >= ranks[a] => Some(b),
        _ => Some(a),
    });
    let a = a.expect("a link has one pair of nodes in rank order");
    let last = to.iter().copied().filter(|&b| ranks[a] < ranks[b]);
    let b = last.fold(None, |best: Option<usize>, b| match best {
        Some(c) if ranks[c] <= ranks[b] => Some(c),
        _ => Some(b),
    });
    (
        a,
        b.expect("the stand-in of the first end has a node after it"),
    )
}

fn label(graph: &Graph, link: usize) -> Option<Size> {
    graph.labels.get(link).copied().flatten()
}

/// Grows each box of a pinned graph that starts several links, so that
/// `route::fans` can leave them at heights a whole fan step apart: the
/// space a label keeps from a line, and at least [`Spacing::bend_gap`].
/// A box of the usual height has room for few such heights, and nearer
/// heights put the label of one link on the lines of the others.
///
/// The box holds the fan with its level link at the middle and every other
/// link on one side, because the routes, not this function, find which link
/// is level. A box with less room moves the level link off the middle: its
/// line then bends back to the middle height, along the line of the label
/// of another link.
fn fan_room(graph: &Graph, links: &[(usize, usize)], spacing: &Spacing, items: &mut [Item]) {
    let mut fans = vec![(0_usize, spacing.bend_gap); items.len()];
    for (link, &(from, _)) in links.iter().enumerate() {
        let fan = &mut fans[from];
        fan.0 += 1;
        if let Some(size) = label(graph, link) {
            fan.1 = fan.1.max(fan_step(size, spacing));
        }
    }
    for (item, &(count, step)) in items.iter_mut().zip(&fans) {
        if count > 1 {
            let need = 2.0 * (spacing.close + real(count - 1) * step);
            item.height = item.height.max(need);
        }
    }
}

/// The distance between the heights of two links of a fan whose label has
/// `size`: half the label, and the space a label keeps from a line.
pub(crate) fn fan_step(size: Size, spacing: &Spacing) -> f64 {
    size.height / 2.0 + spacing.line_space
}

/// The box of a label of `size` centred at `centre`.
fn around_label(centre: Point, size: Size) -> Rect {
    Rect {
        x: centre.x - size.width / 2.0,
        y: centre.y - size.height / 2.0,
        width: size.width,
        height: size.height,
    }
}

/// The place of a link from a node to itself at the right side of its box.
#[derive(Clone, Copy, Debug)]
struct Turn {
    /// The distance from the box to the left edge of the column of the loop.
    start: f64,
    /// The width of the column.
    width: f64,
    /// The loop is under the middle of the box, not above it.
    below: bool,
    /// How far the loop reaches past the loops of the columns nearer the
    /// box: 0 for the first column, towards 1 for the last.
    spread: f64,
    /// The distance from the middle of the box to the centre of the label.
    label: f64,
}

/// The room that a node keeps free at each side of its box for its loops:
/// across the rank for the columns of the loops, and along the rank for the
/// labels that reach past the box.
#[derive(Clone, Copy, Debug, Default)]
struct Room {
    across: f64,
    along: f64,
}

/// The distances from the middle of the box to the two ends of a loop: the
/// end where the loop leaves, and the nearer end where it arrives.
///
/// The first loop is from the bend gap to a third of it off the middle. The
/// free height is from there to 1 unit inside the box and to 1 unit off the
/// middle, where the links to other nodes leave.
///
/// The near end is never less than 1 unit off the middle. On cells, a third
/// of the bend gap is less than 1 cell, and the floor of whole positions
/// would put the near end on the column of the middle.
fn reach(half: f64, gap: f64, spread: f64) -> (f64, f64) {
    let far = gap + spread * (half - 1.0 - gap).max(0.0);
    let near = (gap / 3.0 - spread * (gap / 3.0 - 1.0)).max(1.0);
    (far, near)
}

/// The room that each node keeps free at each side for its links to itself,
/// and the place of each such link.
///
/// The loops of a node stand in columns at the right side of its box, two in
/// each column: the first above the middle, where the links to other nodes
/// leave, and the second its mirror under the middle. The label of a loop is
/// centred on the upright line of the loop, so the column is as wide as its
/// widest label. The room is at both sides, so that the box stays in the
/// middle of its rank.
///
/// Down, a label lies along its upright line, and a label longer than the
/// loop would cover the middle of the box, where the other links leave. So
/// the label moves off the middle until it is the line space from it, and
/// the box keeps room along the rank for the part of the label past its
/// border.
fn loops(graph: &Graph, options: &Options) -> (Vec<Room>, Vec<Option<Turn>>) {
    let spacing = &options.spacing;
    let mut of_node: Vec<Vec<usize>> = vec![Vec::new(); graph.nodes.len()];
    for (link, &ends) in graph.links.iter().enumerate() {
        if let (End::Node(from), End::Node(to)) = ends
            && from == to
        {
            of_node[from].push(link);
        }
    }
    let mut rooms = vec![Room::default(); graph.nodes.len()];
    let mut turns = vec![None; graph.links.len()];
    let gap = spacing.bend_gap;
    for ((room, links), node) in rooms.iter_mut().zip(&of_node).zip(&graph.nodes) {
        let columns = links.len().div_ceil(2);
        let half = node.height / 2.0;
        for (column, pair) in links.chunks(2).enumerate() {
            let text = |&link: &usize| {
                label(graph, link).map_or(0.0, |size| size.width + 2.0 * spacing.label_pad)
            };
            let width = pair.iter().map(text).fold(2.0 * gap, f64::max);
            let spread = real(column) / real(columns);
            let (far, near) = reach(half, gap, spread);
            for (&link, below) in pair.iter().zip([false, true]) {
                let mut centre = f64::midpoint(far, near);
                if options.direction == Direction::Down
                    && let Some(size) = label(graph, link)
                {
                    centre = centre.max(size.height / 2.0 + spacing.line_space);
                    room.along = room.along.max(centre + size.height / 2.0 - half);
                }
                turns[link] = Some(Turn {
                    start: room.across,
                    width,
                    below,
                    spread,
                    label: centre,
                });
            }
            room.across += width;
        }
    }
    (rooms, turns)
}

/// The step of a link that holds its label: the middle step. A link with
/// one end at a port inside its group box leaves out what is inside the box
/// (ADR-191), and only the step at its other end meets the border, so that
/// step holds the label.
fn label_step(net: &Net, link: usize) -> Option<usize> {
    let path = &net.paths[link];
    let steps = path.len().checked_sub(1)?;
    let first = net.first_steps[link];
    let ends = (inner_port(net, path, true), inner_port(net, path, false));
    Some(match ends {
        (Some(_), None) => first + steps - 1,
        (None, Some(_)) => first,
        _ => first + (steps - 1) / 2,
    })
}

/// The group of the port at the start or at the end of a path, when the
/// port is inside the group box: in a rank of the group that is not the
/// last one, for a start, or not the first one, for an end.
fn inner_port(net: &Net, path: &[usize], start: bool) -> Option<usize> {
    let &end = if start { path.first() } else { path.last() }?;
    let item = &net.items[end];
    if item.kind != Kind::Bend {
        return None;
    }
    let &g = item.chain.last()?;
    let (low, high) = net.spans[g]?;
    let side = if start { high } else { low };
    (item.rank != side).then_some(g)
}

/// Whether `step` is the last step of a link that ends at a port inside its
/// group box.
fn enters_box(net: &Net, step: usize) -> bool {
    // A link from a node to itself has no step, so the last link that starts
    // at or before `step` holds it.
    let link = net.first_steps.partition_point(|&first| first <= step) - 1;
    let path = &net.paths[link];
    step + 2 == net.first_steps[link] + path.len() && inner_port(net, path, false).is_some()
}

/// For each step, the size of the label that sits on it.
fn label_sizes(graph: &Graph, net: &Net) -> Vec<Option<Size>> {
    let mut sizes = vec![None; net.steps.len()];
    for link in 0..graph.links.len() {
        if let Some(step) = label_step(net, link) {
            sizes[step] = label(graph, link);
        }
    }
    sizes
}

/// Down, gives each item at an end of a step with a label the room along
/// the rank for half the label at each side of its middle, and the space
/// that a label keeps from a line. Down, a label lies along the rank, so it
/// is as long as its text there, and a box of a short name is narrower. The
/// place phase keeps the neighbours of the item and the borders of its
/// groups out of that room, so the label covers no box, no border and no
/// line of a neighbour where it is centred on the line of the item.
///
/// Two links between the same two items leave and arrive in lanes inside
/// the box (`route::lanes`), and a box can be narrower than a label. A label
/// of a lane then lies beside its line, past the outermost lane, so such an
/// item keeps room for the whole label at each side of its box.
fn label_rooms(graph: &Graph, net: &mut Net, more: &[f64]) {
    let mut rooms = Vec::new();
    for (link, laned) in laned(net).into_iter().enumerate() {
        let (Some(step), Some(size)) = (label_step(net, link), label(graph, link)) else {
            continue;
        };
        let (a, b) = net.steps[step];
        for i in [a, b] {
            let item = &net.items[i];
            let mut room = size.height / 2.0 + net.spacing.line_space - item.height / 2.0;
            if laned && item.kind == Kind::Node {
                room = room.max(size.height + net.spacing.close);
            }
            rooms.push((i, room + more.get(link).copied().unwrap_or(0.0)));
        }
    }
    for (i, room) in rooms {
        net.items[i].margin = net.items[i].margin.max(room);
    }
}

/// Whether each link has the same two ends as another link, so that the
/// two leave and arrive in lanes (`route::lanes`). A port stands for its
/// group there.
fn laned(net: &Net) -> Vec<bool> {
    let end = |item: usize| match net.items[item].kind {
        Kind::Node => (false, item),
        Kind::Bend | Kind::Marker => (true, net.items[item].chain.last().copied().unwrap_or(item)),
    };
    let ends = |path: &[usize]| Some((end(*path.first()?), end(*path.last()?)));
    let mut by_ends: BTreeMap<_, usize> = BTreeMap::new();
    for key in net.paths.iter().filter_map(|path| ends(path)) {
        *by_ends.entry(key).or_default() += 1;
    }
    net.paths
        .iter()
        .map(|path| ends(path).is_some_and(|key| by_ends[&key] > 1))
        .collect()
}

/// The groups that hold an end of `link`, at any depth.
fn around_link(graph: &Graph, chains: &[Vec<usize>], link: usize) -> Vec<usize> {
    let group_of = |end: End| match end {
        End::Node(node) => graph.nodes[node].group,
        End::Group(group) => Some(group),
    };
    let (from, to) = graph.links[link];
    [group_of(from), group_of(to)]
        .iter()
        .flatten()
        .flat_map(|&g| &chains[g])
        .copied()
        .collect()
}

/// For each step that holds a label, the heights that the label keeps out
/// of. A group spans the corridor after a rank when it has that rank and the
/// next one, and only such a group has a border or a box in the corridor.
fn label_bands(
    graph: &Graph,
    net: &Net,
    chains: &[Vec<usize>],
    edges: &[(f64, f64)],
) -> Vec<Bands> {
    let mut bands = vec![Bands::default(); net.steps.len()];
    for link in (0..graph.links.len()).filter(|&link| label(graph, link).is_some()) {
        let Some(step) = label_step(net, link) else {
            continue;
        };
        let rank = net.items[net.steps[step].0].rank;
        // The part of the path inside the box of a port is not drawn.
        let path = &net.paths[link];
        for g in [true, false].map(|start| inner_port(net, path, start)) {
            bands[step].cut.extend(g.map(|g| edges[g]));
        }
        let around = around_link(graph, chains, link);
        let spanning = net
            .spans
            .iter()
            .enumerate()
            .filter(|&(_, span)| span.is_some_and(|(low, high)| low <= rank && rank < high));
        for (g, _) in spanning {
            let (top, bottom) = edges[g];
            bands[step].borders.extend(net.borders(top, bottom));
            if !around.contains(&g) {
                bands[step].others.push((top, bottom));
            }
        }
    }
    bands
}

/// A count as a number to average. A rank holds far fewer than 2^52 items,
/// so the number is exact.
#[expect(clippy::cast_precision_loss, reason = "a count of items is small")]
fn real(count: usize) -> f64 {
    count as f64
}

/// Marks the links to turn round so that no loop remains, and gives the
/// pairs of nodes that the rank phase puts in order.
///
/// Each end of a link is the nodes it stands for: one node, or every node
/// of a group. The links are read in the order of the file. A link that
/// closes a loop with the links before it is the one that turns, so the
/// first statements of a file decide which way the picture reads. A link
/// with a way in `ways` points that way (`true` turns it) and is read before
/// every link with none: see [`rank::ways`]. A link
/// that turns can still close a loop through a group, when a node of the
/// group is before the other end and a node is after it. Each pair of nodes
/// that would close a loop is left out, so the group then ranks on both
/// sides of the other end.
///
/// A link that has a path in the `earlier` ranks needs no more order than
/// they have: each pair of its nodes that they do not put in order is left
/// out too.
fn orient(
    ways: &[Option<bool>],
    earlier: &[Option<usize>],
    links: &[(Vec<usize>, Vec<usize>)],
) -> (Vec<bool>, Vec<(usize, usize)>) {
    let mut out: Vec<Vec<usize>> = vec![Vec::new(); earlier.len()];
    let mut pairs = Vec::new();
    let mut reversed = vec![false; links.len()];
    let (known, free): (Vec<usize>, Vec<usize>) =
        (0..links.len()).partition(|&link| ways[link].is_some());
    for link in known.into_iter().chain(free) {
        let (from, to) = &links[link];
        if from == to {
            continue;
        }
        let back = ways[link].unwrap_or_else(|| {
            to.iter()
                .any(|&b| from.iter().any(|&a| reaches(&out, b, a)))
        });
        reversed[link] = back;
        let (from, to) = if back { (to, from) } else { (from, to) };
        let lowest = from.iter().filter_map(|&a| earlier[a]).min();
        let highest = to.iter().filter_map(|&b| earlier[b]).max();
        let has_path = lowest.zip(highest).is_some_and(|(a, b)| a < b);
        let against = |a: usize, b: usize| earlier[a].zip(earlier[b]).is_some_and(|(a, b)| a >= b);
        for &a in from {
            for &b in to {
                let loose = has_path && against(a, b);
                if !loose && !reaches(&out, b, a) {
                    out[a].push(b);
                    pairs.push((a, b));
                }
            }
        }
    }
    (reversed, pairs)
}

fn reaches(out: &[Vec<usize>], from: usize, to: usize) -> bool {
    let mut seen = vec![false; out.len()];
    let mut stack = vec![from];
    while let Some(at) = stack.pop() {
        if at == to {
            return true;
        }
        if !seen[at] {
            seen[at] = true;
            stack.extend(&out[at]);
        }
    }
    false
}

/// The groups around each group, outermost first, ending with the group.
fn chains(groups: &[Group]) -> Vec<Vec<usize>> {
    (0..groups.len())
        .map(|group| {
            let mut chain = vec![group];
            while let Some(parent) = groups[chain[chain.len() - 1]].parent {
                chain.push(parent);
            }
            chain.reverse();
            chain
        })
        .collect()
}

fn build(
    graph: &Graph,
    (chains, options): (&[Vec<usize>], &Options),
    links: &[(usize, usize)],
    ends: &[(End, End)],
    ranks: &[usize],
    loops: &[Room],
) -> Net {
    let mut items: Vec<Item> = graph
        .nodes
        .iter()
        .zip(ranks.iter().zip(loops))
        .map(|(node, (&rank, room))| Item {
            kind: Kind::Node,
            width: node.width + 2.0 * room.across,
            height: node.height,
            margin: room.along,
            rank,
            chain: node.group.map_or_else(Vec::new, |g| chains[g].clone()),
        })
        .collect();
    let mut spans: Vec<Option<(usize, usize)>> = vec![None; graph.groups.len()];
    for item in &items {
        for &g in &item.chain {
            let (low, high) = spans[g].unwrap_or((item.rank, item.rank));
            spans[g] = Some((low.min(item.rank), high.max(item.rank)));
        }
    }
    // A lane is as wide as the picture, so each of its boxes stands in one
    // band across every rank.
    let lanes = graph.pin.is_some();
    if lanes {
        fan_room(graph, links, &options.spacing, &mut items);
        let last = ranks.iter().copied().max().unwrap_or(0);
        for (span, group) in spans.iter_mut().zip(&graph.groups) {
            // A lane that holds no node keeps no span, so it draws no box.
            if group.parent.is_none() && span.is_some() {
                *span = Some((0, last));
            }
        }
    }

    let mut steps = Vec::new();
    let mut paths = Vec::new();
    let mut first_steps = Vec::new();
    for (&(a, b), &(from, to)) in links.iter().zip(ends) {
        first_steps.push(steps.len());
        if a == b {
            paths.push(Vec::new());
            continue;
        }
        // A link that starts or ends at a group has a port there: a point of
        // the group in the rank of the node that stands in for the group,
        // outside every group inside it. The port of a link that starts at a
        // group is in the last rank of the group, so the link leaves through
        // the border and crosses no box inside the group. A link that ends at
        // a group arrives at a port in its first rank. A group with nodes on
        // both sides of the other end has a port in a middle rank, inside the
        // group box, and `paths` cuts the path at the border of the box.
        let mut port = |end: End, node: usize| match end {
            End::Group(g) => {
                items.push(Item {
                    kind: Kind::Bend,
                    width: 0.0,
                    height: 0.0,
                    margin: 0.0,
                    rank: ranks[node],
                    chain: chains[g].clone(),
                });
                items.len() - 1
            }
            End::Node(_) => node,
        };
        let (a, b) = (port(from, a), port(to, b));
        // A bend lies in every group that holds both ends of its link. It
        // also lies in a group of one end while that group has the rank of
        // the bend: the link enters or leaves the group at its side, and
        // crosses no group inside it on the way to its end.
        let shared = shared(&items[a].chain, &items[b].chain);
        let mut path = vec![a];
        for rank in items[a].rank + 1..items[b].rank {
            let here =
                |g: &&usize| spans[**g].is_some_and(|(low, high)| low <= rank && rank <= high);
            let depth =
                |end: usize| shared + items[end].chain[shared..].iter().take_while(here).count();
            let chain = match (depth(a), depth(b)) {
                (_, to) if to > shared => items[b].chain[..to].to_vec(),
                (from, _) => items[a].chain[..from].to_vec(),
            };
            path.push(items.len());
            items.push(Item {
                kind: Kind::Bend,
                width: 0.0,
                height: 0.0,
                margin: 0.0,
                rank,
                chain: chain.clone(),
            });
        }
        path.push(b);
        steps.extend(path.windows(2).map(|pair| (pair[0], pair[1])));
        paths.push(path);
    }

    let rank_count = ranks.iter().map(|rank| rank + 1).max().unwrap_or(0);
    add_markers(&mut items, chains, &spans, rank_count);
    let mut layers = vec![Vec::new(); rank_count];
    for (i, item) in items.iter().enumerate() {
        layers[item.rank].push(i);
    }
    Net {
        items,
        layers,
        steps,
        paths,
        first_steps,
        spans,
        lanes,
        spacing: options.spacing,
        down: options.direction == Direction::Down,
        moves: Moves::default(),
    }
}

/// How many groups two chains have in common from the outside in.
fn shared(a: &[usize], b: &[usize]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

/// Gives each group a marker in each rank of its span where it has no item.
///
/// A marker is the only item of its group in its rank. So no marker lies
/// between two items of one group, and the gap of a marker never replaces the
/// gap between two nodes.
fn add_markers(
    items: &mut Vec<Item>,
    chains: &[Vec<usize>],
    spans: &[Option<(usize, usize)>],
    rank_count: usize,
) {
    let mut present = vec![vec![false; rank_count]; chains.len()];
    for item in items.iter() {
        for &g in &item.chain {
            present[g][item.rank] = true;
        }
    }
    // Innermost first: the marker of a group is also an item of the groups
    // around it.
    let mut inner_first: Vec<usize> = (0..chains.len()).collect();
    sort::by_key(&mut inner_first, |&g| std::cmp::Reverse(chains[g].len()));
    for g in inner_first {
        let Some((low, high)) = spans[g] else {
            continue;
        };
        for rank in low..=high {
            if !present[g][rank] {
                for &around in &chains[g] {
                    present[around][rank] = true;
                }
                items.push(Item {
                    kind: Kind::Marker,
                    width: 0.0,
                    height: 0.0,
                    margin: 0.0,
                    rank,
                    chain: chains[g].clone(),
                });
            }
        }
    }
}

/// The left edge and the width of each rank.
struct Columns {
    left: Vec<f64>,
    width: Vec<f64>,
    /// The left edge of the corridor after each rank: the room between two
    /// ranks that holds no box and no border of a group that ends there.
    corridor: Vec<f64>,
    /// How far the border of each group is from its first rank: one pad for
    /// the group and one for each level of groups inside it. Down, the name
    /// of the group is there, so each level takes the room of a name.
    start: Vec<f64>,
    /// How far the border of each group is from its last rank.
    end: Vec<f64>,
}

fn columns(net: &Net, groups: &[Group], chains: &[Vec<usize>], gaps: &[f64]) -> Columns {
    let pad = net.spacing.group_pad;
    let first = if net.down {
        net.spacing.group_title
    } else {
        pad
    };
    let mut start = vec![first; groups.len()];
    let mut end = vec![pad; groups.len()];
    let mut inner_first: Vec<usize> = (0..groups.len()).collect();
    sort::by_key(&mut inner_first, |&g| std::cmp::Reverse(chains[g].len()));
    for &g in &inner_first {
        if let Some(parent) = groups[g].parent {
            start[parent] = f64::max(start[parent], start[g] + first);
            end[parent] = f64::max(end[parent], end[g] + pad);
        }
    }
    // The room that the group borders need before and after each rank.
    let rank_count = net.layers.len();
    let mut before = vec![0.0; rank_count];
    let mut after = vec![0.0; rank_count];
    for (g, span) in net.spans.iter().enumerate() {
        if let Some((low, high)) = *span {
            before[low] = f64::max(before[low], start[g]);
            after[high] = f64::max(after[high], end[g]);
        }
    }
    let mut width: Vec<f64> = net
        .layers
        .iter()
        .map(|layer| {
            layer
                .iter()
                .map(|&i| net.items[i].width)
                .fold(0.0, f64::max)
        })
        .collect();
    // A group with a name wider than its box gets the missing width in its
    // first rank. Only the first rank grows, so a group whose name fits
    // keeps its place. An inner group goes first: its growth can make the
    // box of the group around it wide enough. Down, the name is across the
    // ranks, and the place phase keeps the box wide enough.
    for &g in inner_first.iter().filter(|_| !net.down) {
        let Some((low, high)) = net.spans[g] else {
            continue;
        };
        let inside: f64 = (low..=high).map(|rank| width[rank]).sum();
        let between: f64 = (low..high)
            .map(|rank| gaps[rank] + before[rank + 1] + after[rank])
            .sum();
        let missing = groups[g].width + 2.0 * pad - (inside + between + start[g] + end[g]);
        if missing > 0.0 {
            width[low] += missing;
        }
    }
    let mut left = vec![0.0; rank_count];
    let mut corridor = vec![0.0; rank_count];
    for rank in 0..rank_count {
        if rank > 0 {
            left[rank] = corridor[rank - 1] + gaps[rank - 1] + before[rank];
        }
        corridor[rank] = left[rank] + width[rank] + after[rank];
    }
    Columns {
        left,
        width,
        corridor,
        start,
        end,
    }
}

impl Columns {
    /// The left edge of an item: the item is in the middle of its rank.
    fn x(&self, item: &Item) -> f64 {
        self.left[item.rank] + (self.width[item.rank] - item.width) / 2.0
    }
}

/// Joins the two axes into the box of each node and of each group.
fn boxes(
    net: &Net,
    centres: &[f64],
    edges: &[(f64, f64)],
    columns: &Columns,
    loops: &[Room],
) -> (Vec<Rect>, Vec<Option<Rect>>) {
    let nodes = net
        .items
        .iter()
        .zip(centres)
        .zip(loops)
        .map(|((item, centre), room)| Rect {
            x: columns.x(item) + room.across,
            y: centre - item.height / 2.0,
            width: item.width - 2.0 * room.across,
            height: item.height,
        })
        .collect();
    let groups = net
        .spans
        .iter()
        .enumerate()
        .map(|(g, span)| {
            span.map(|(low, high)| {
                let x = columns.left[low] - columns.start[g];
                let right = columns.left[high] + columns.width[high] + columns.end[g];
                Rect {
                    x,
                    y: edges[g].0,
                    width: right - x,
                    height: edges[g].1 - edges[g].0,
                }
            })
        })
        .collect();
    (nodes, groups)
}

/// The point where each link passes each rank between its two ends, lower
/// rank first.
fn bends(net: &Net, centres: &[f64], columns: &Columns) -> Vec<Vec<Point>> {
    let point = |&i: &usize| Point {
        x: columns.x(&net.items[i]),
        y: centres[i],
    };
    net.paths
        .iter()
        .map(|path| {
            let inner = path.get(1..path.len().saturating_sub(1)).unwrap_or(&[]);
            inner.iter().map(point).collect()
        })
        .collect()
}

/// The path of each link, lower rank first, and the centre of each label.
fn paths(
    graph: &Graph,
    net: &Net,
    (nodes, groups): (&[Rect], &[Option<Rect>]),
    columns: &Columns,
    routes: &Routes,
    (turns, stand_ins): (&[Option<Turn>], &[(usize, usize)]),
) -> (Vec<Vec<Point>>, Vec<Option<Point>>) {
    // The left and the right side of the box of a node. A port has the
    // border of its group on the side where the group ends in its rank, and
    // its own place on the other side.
    let sides = |i: usize| {
        if i < nodes.len() {
            return (nodes[i].x, nodes[i].x + nodes[i].width);
        }
        let item = &net.items[i];
        let at = columns.x(item);
        let g = *item.chain.last().expect("a port is in its group");
        match (net.spans[g], groups[g]) {
            (Some((low, high)), Some(r)) => (
                if item.rank == low { r.x } else { at },
                if item.rank == high { r.x + r.width } else { at },
            ),
            _ => (at, at),
        }
    };
    let middle = |rank: usize| columns.corridor[rank] + routes.gaps[rank] / 2.0;
    let mut paths = Vec::new();
    let mut labels = Vec::new();
    for (link, path) in net.paths.iter().enumerate() {
        let (Some(&first), Some(&last)) = (path.first(), path.last()) else {
            let node = stand_ins[link].0;
            let turn = turns[link].expect("a link with no path is a loop");
            let (points, centre) = turn_back(&nodes[node], turn, net.spacing.bend_gap);
            paths.push(points);
            labels.push(label(graph, link).map(|_| centre));
            continue;
        };
        let start = net.first_steps[link];
        let mut points = vec![Point {
            x: sides(first).1,
            y: routes.from[start],
        }];
        for (step, pair) in (start..).zip(path.windows(2)) {
            if let Some(track) = routes.track[step] {
                let x = middle(net.items[pair[0]].rank) + track;
                points.push(Point {
                    x,
                    y: routes.from[step],
                });
                points.push(Point {
                    x,
                    y: routes.into[step],
                });
            }
        }
        points.push(Point {
            x: sides(last).0,
            y: routes.into[start + path.len() - 2],
        });
        // A port in a middle rank of its group is inside the group box. The
        // link stops where it meets the border on the way there (ADR-191).
        for start in [true, false] {
            if let Some(r) = inner_port(net, path, start).and_then(|g| groups[g]) {
                if !start {
                    points.reverse();
                }
                points = from_border(points, &r);
                if !start {
                    points.reverse();
                }
            }
        }
        let centre = label_step(net, link).and_then(|step| {
            let rank = net.items[net.steps[step].0].rank;
            routes.labels[step].map(|at| Point {
                x: middle(rank) + at.x,
                y: at.y,
            })
        });
        labels.push(centre);
        paths.push(points);
    }
    (paths, labels)
}

/// The path from the point where it leaves `r` for the last time when it
/// starts inside `r`, and the whole path otherwise. Each part of the path
/// is level or upright, so the point where a part leaves the box is its
/// outer end moved onto the border.
fn from_border(points: Vec<Point>, r: &Rect) -> Vec<Point> {
    let inside = |p: &Point| r.x < p.x && p.x < r.x + r.width && r.y < p.y && p.y < r.y + r.height;
    if !points.first().is_some_and(inside) {
        return points;
    }
    let out = points.iter().rposition(inside).map_or(0, |last| last + 1);
    let Some(&outer) = points.get(out) else {
        return points;
    };
    let border = Point {
        x: outer.x.clamp(r.x, r.x + r.width),
        y: outer.y.clamp(r.y, r.y + r.height),
    };
    let mut kept = Vec::with_capacity(points.len() - out + 1);
    if border != outer {
        kept.push(border);
    }
    kept.extend_from_slice(&points[out..]);
    kept
}

/// The height of a label that lies across no border of a group.
///
/// A label is at the middle of an upright line, and a line that leaves a
/// group through its top or its bottom has that border somewhere on it. The
/// name of a group is drawn in the band under its top border, so the top
/// border is that whole band here (`Net::borders`). A label that lies
/// across a border moves along its upright line to the nearest height where
/// it is `clear` from every border that it would lie across. It stays where
/// it is when the line has no such height.
///
/// `other` has the groups that hold neither end of the link. A height
/// outside all of them comes before a nearer height inside one: a label
/// inside such a group reads as a label of that group, and the overlap
/// detector does not see it there. `labels` has the boxes of the other
/// labels. The route phase put the label where it covers none of them. A
/// height that covers none of them comes before every other height, but a
/// label across a border is worse than a label on a label, so the label
/// still moves when each height off the borders covers one.
fn off_borders(
    (centre, size, path): (Point, Size, &[Point]),
    groups: &[Option<Rect>],
    (other, labels): (&[Rect], &[Rect]),
    (net, clear): (&Net, f64),
) -> f64 {
    let half = size.width / 2.0;
    let beside =
        |group: &&Rect| group.x < centre.x + half && centre.x - half < group.x + group.width;
    let other: Vec<(f64, f64)> = other
        .iter()
        .filter(beside)
        .map(|group| (group.y, group.y + group.height))
        .collect();
    let borders: Vec<(f64, f64)> = groups
        .iter()
        .flatten()
        .filter(beside)
        .flat_map(|group| net.borders(group.y, group.y + group.height))
        .collect();
    let labels: Vec<(f64, f64)> = labels
        .iter()
        .filter(beside)
        .map(|label| (label.y, label.y + label.height))
        .collect();
    let half = size.height / 2.0;
    let across = |y: f64| {
        let mut borders = borders.iter();
        borders.any(|&(top, bottom)| top - half < y && y < bottom + half)
    };
    if !across(centre.y) {
        return centre.y;
    }
    let covers = |y: f64| {
        let mut labels = labels.iter();
        labels.any(|&(top, bottom)| top - half < y && y < bottom + half)
    };
    // The upright line that holds the label.
    let line = path.windows(2).find_map(|pair| {
        let (top, bottom) = (pair[0].y.min(pair[1].y), pair[0].y.max(pair[1].y));
        let holds = pair[0].x - centre.x == 0.0 && pair[1].x - centre.x == 0.0;
        (holds && top <= centre.y && centre.y <= bottom).then_some((top, bottom))
    });
    let Some((top, bottom)) = line else {
        return centre.y;
    };
    let reach = half + clear;
    let inside = |y: f64| {
        let mut other = other.iter();
        other.any(|&(top, bottom)| top < y + half && y - half < bottom)
    };
    borders
        .iter()
        .chain(&labels)
        .flat_map(|&(top, bottom)| [top - reach, bottom + reach])
        .filter(|&y| top <= y && y <= bottom && !across(y))
        .min_by(|a, b| {
            let far = (a - centre.y).abs().total_cmp(&(b - centre.y).abs());
            let worse = |y: f64| (covers(y), inside(y));
            worse(*a).cmp(&worse(*b)).then(far)
        })
        .unwrap_or(centre.y)
}

/// A link from a node to itself: a loop in its column at the right side of
/// the box. Returns its points and the centre of its label.
///
/// The first loop is just above the middle of the box. A loop of a further
/// column reaches higher and nearer the middle than the loops nearer the
/// box, and stays inside the height of the box, so that no two loops lie on
/// each other. A loop under the middle is the mirror of the loop above it.
fn turn_back(node: &Rect, turn: Turn, gap: f64) -> (Vec<Point>, Point) {
    let right = node.x + node.width;
    let out = right + turn.start + turn.width / 2.0;
    let middle = node.y + node.height / 2.0;
    let (far, near) = reach(node.height / 2.0, gap, turn.spread);
    let side = if turn.below { 1.0 } else { -1.0 };
    let (first, last) = (middle + side * far, middle + side * near);
    let points = [(right, first), (out, first), (out, last), (right, last)];
    let centre = Point {
        x: out,
        y: middle + side * turn.label,
    };
    (points.map(|(x, y)| Point { x, y }).to_vec(), centre)
}

/// Moves the picture to `0, 0`, and returns how far it moved up. `sizes`
/// holds the size of the label of each link whose label counts toward the
/// corner.
fn to_origin(picture: &mut Layout, sizes: &[Option<Size>], whole: bool) -> f64 {
    // A path is between the ranks of two nodes, so the boxes alone give the
    // left edge of the picture. A bend can be the first item of its rank, and
    // a path can pass it a few pixels higher, so the top edge needs both. A
    // label of `sizes` can reach higher still.
    let boxes = || picture.nodes.iter().chain(picture.groups.iter().flatten());
    let points = || picture.bends.iter().chain(&picture.paths).flatten();
    let labels = picture.labels.iter().zip(sizes);
    let label_tops =
        labels.filter_map(|(centre, size)| Some(centre.as_ref()?.y - size.as_ref()?.height / 2.0));
    let x = boxes().map(|r| r.x).fold(f64::INFINITY, f64::min);
    let tops = boxes().map(|r| r.y);
    let y = tops
        .chain(points().map(|point| point.y))
        .chain(label_tops)
        .fold(f64::INFINITY, f64::min);
    if !x.is_finite() || !y.is_finite() {
        return 0.0;
    }
    // On cells, the phases keep a label off the cells that a border and a
    // line round down to. A move by a whole number of cells keeps each
    // position in its cell, so those cells stay the same.
    let (x, y) = if whole {
        (x.floor(), y.floor())
    } else {
        (x, y)
    };
    let boxes = picture.nodes.iter_mut();
    for r in boxes.chain(picture.groups.iter_mut().flatten()) {
        r.x -= x;
        r.y -= y;
    }
    let points = picture.bends.iter_mut().chain(&mut picture.paths).flatten();
    for point in points.chain(picture.labels.iter_mut().flatten()) {
        point.x -= x;
        point.y -= y;
    }
    y
}

#[cfg(test)]
mod tests {
    use super::{
        Direction, End, Graph, Group, MOST_AREA, Moves, Node, Options, Point, Rect, Seed, Size,
        Solved, Start, area, candidates, choose, crossings, lay_out, layout, orient, real, solve,
    };

    // A net of 100 nodes in 10 groups with 390 links has hundreds of passes
    // that no order removes, so the pass search must stop at its limit. The
    // test reads the search, not a clock, so a slow runner cannot fail it.
    #[test]
    fn a_dense_graph_stops_the_pass_search_at_its_limit() {
        let mut state: u32 = 9;
        let mut next = |below: usize| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 16) as usize % below
        };
        let graph = Graph {
            nodes: (0..100)
                .map(|i| Node {
                    width: 50.0,
                    height: 36.0,
                    group: Some(i % 10),
                })
                .collect(),
            groups: vec![
                Group {
                    parent: None,
                    width: 0.0
                };
                10
            ],
            labels: Vec::new(),
            pin: None,
            links: (0..390)
                .map(|_| (End::Node(next(100)), End::Node(next(100))))
                .collect(),
        };
        let work = lay_out(
            &graph,
            &Options::PIXELS,
            (&[], Moves::default()),
            Start::Fresh,
        )
        .work;
        // The numbers are literals, so a change to `LIMIT` fails this test
        // and the person who makes it must read it. The search checks the
        // limit before each move, so it can end a little past 1 000 000.
        assert!(work > 1_000_000, "the search ended early, after {work}");
        assert!(work < 2_000_000, "the search passed its limit: {work}");
    }

    fn turned(count: usize, links: &[(usize, usize)]) -> Vec<bool> {
        let sets: Vec<(Vec<usize>, Vec<usize>)> =
            links.iter().map(|&(a, b)| (vec![a], vec![b])).collect();
        orient(&vec![None; sets.len()], &vec![None; count], &sets).0
    }

    #[test]
    fn the_link_that_closes_a_loop_is_the_one_that_turns() {
        assert_eq!(turned(3, &[(0, 1), (1, 2), (2, 0)]), [false, false, true]);
        assert_eq!(turned(3, &[(2, 0), (0, 1), (1, 2)]), [false, false, true]);
    }

    #[test]
    fn a_link_from_a_node_to_itself_does_not_turn() {
        assert_eq!(turned(2, &[(0, 0), (0, 1), (1, 0)]), [false, false, true]);
    }

    // Node 1 is before node 0 and node 2 after it, so the link from node 0
    // to the group of nodes 1 and 2 turns, and only the pair that closes no
    // loop orders the ranks.
    #[test]
    fn a_link_to_a_group_on_both_sides_of_its_start_orders_one_pair() {
        let sets = vec![
            (vec![1], vec![0]),
            (vec![0], vec![2]),
            (vec![0], vec![1, 2]),
        ];
        let (reversed, pairs) = orient(&vec![None; sets.len()], &[None; 3], &sets);
        assert_eq!(reversed, [false, false, true]);
        assert_eq!(pairs, [(1, 0), (0, 2), (1, 0)]);
    }

    /// Two chains of three boxes, and the seed of their picture with each
    /// centre three times as far down.
    fn spread() -> (Graph, Seed) {
        let node = Node {
            width: 50.0,
            height: 36.0,
            group: None,
        };
        let links = [(0, 1), (1, 2), (3, 4), (4, 5)];
        let graph = Graph {
            nodes: vec![node; 6],
            links: links.map(|(a, b)| (End::Node(a), End::Node(b))).to_vec(),
            labels: vec![None; 4],
            ..Graph::default()
        };
        let mut seed = layout(&graph, &Options::PIXELS, None).seed;
        for node in seed.nodes.iter_mut().flatten() {
            node.1 *= 3.0;
        }
        (graph, seed)
    }

    // The counts are the calls of the solver: `candidates` returns every
    // picture that it draws.
    #[test]
    fn a_sweep_runs_only_after_an_edit() {
        let (graph, _) = spread();
        let own = layout(&graph, &Options::PIXELS, None).seed;
        assert_eq!(candidates(&graph, &Options::PIXELS, &own).len(), 2);
        // Every entry has a place, but the earlier picture had another link.
        let partial = Seed {
            complete: false,
            ..own.clone()
        };
        assert_eq!(candidates(&graph, &Options::PIXELS, &partial).len(), 3);
        // A seed that calls itself complete and has no entry for a link.
        let mut short = own;
        short.bends[3] = None;
        assert_eq!(candidates(&graph, &Options::PIXELS, &short).len(), 3);
    }

    #[test]
    fn a_wider_label_does_not_keep_a_picture_that_is_much_too_large() {
        let (mut graph, seed) = spread();
        graph.labels[0] = Some(Size {
            width: 120.0,
            height: 14.0,
        });
        let options = &Options::PIXELS;
        let drawn = candidates(&graph, options, &seed);
        assert_eq!(drawn.len(), 2);
        assert!(area(&drawn[0].picture) > MOST_AREA * area(&drawn[1].picture));
        assert_eq!(
            layout(&graph, options, Some(&seed)),
            layout(&graph, options, None)
        );
    }

    #[test]
    fn a_link_that_goes_does_not_keep_a_picture_that_is_much_too_large() {
        let (mut graph, mut seed) = spread();
        graph.links.pop();
        graph.labels.pop();
        seed.bends.pop();
        seed.ports.pop();
        seed.complete = false;
        let options = &Options::PIXELS;
        let drawn = candidates(&graph, options, &seed);
        assert_eq!(drawn.len(), 3);
        assert!(area(&drawn[0].picture) > MOST_AREA * area(&drawn[2].picture));
        let picture = layout(&graph, options, Some(&seed));
        assert_ne!(picture, drawn[0].picture);
    }

    // The seed has an entry for every link, but lacks one node, bend or group.
    #[test]
    fn a_seed_that_misses_a_place_calls_for_a_sweep() {
        let (mut graph, _) = spread();
        graph.links.push((End::Node(0), End::Node(2)));
        graph.labels.push(None);
        graph.groups.push(Group {
            parent: None,
            width: 20.0,
        });
        graph.nodes[5].group = Some(0);
        let options = &Options::PIXELS;
        let own = layout(&graph, options, None).seed;
        let drawn = |seed: &Seed| candidates(&graph, options, seed).len();
        assert_eq!(drawn(&own), 2);
        let mut lost = own.clone();
        lost.nodes[3] = None;
        assert_eq!(drawn(&lost), 3, "a node");
        let mut lost = own.clone();
        assert_ne!(lost.bends[4], Some(vec![]));
        lost.bends[4] = Some(vec![]);
        assert_eq!(drawn(&lost), 3, "a bend");
        let mut lost = own;
        lost.groups[0] = None;
        assert_eq!(drawn(&lost), 3, "a group");
    }

    // The seed has the second chain above the first and no link crosses, so
    // the sweeps leave that order alone. The fresh picture has the first
    // chain on top.
    #[test]
    fn the_swept_picture_starts_from_the_earlier_order() {
        let (graph, _) = spread();
        let options = &Options::PIXELS;
        let mut seed = layout(&graph, options, None).seed;
        for chain in 0..3 {
            seed.nodes.swap(chain, chain + 3);
        }
        seed.complete = false;
        let drawn = candidates(&graph, options, &seed);
        let first_on_top = |at: usize| {
            let nodes = &drawn[at].picture.nodes;
            nodes[0].y < nodes[3].y
        };
        assert_eq!([0, 1, 2].map(first_on_top), [false, false, true]);
    }

    /// Six boxes in one rank, each where [`column_seed`] has it but for the
    /// first `moved`, with this many crossings and this many times the area.
    fn drawn(moved: usize, crossed: usize, times: f64) -> Solved {
        let point = |x: f64, y: f64| Point { x, y };
        let (graph, _) = spread();
        let mut picture = solve(&graph, &Options::PIXELS, Start::Fresh).picture;
        picture.ranks = vec![0; 6];
        picture.nodes = (0..6)
            .map(|n| {
                // Each moves by its own distance, so that no shift but 0 is
                // the most common one.
                let shift = if n < moved { real(n + 1) } else { 0.0 };
                Rect {
                    x: 0.0,
                    y: 100.0 * real(n) + shift,
                    width: 50.0 * times,
                    height: 36.0,
                }
            })
            .collect();
        let end = real(crossed) + 1.0;
        picture.paths = vec![vec![point(0.0, 0.0), point(end, 0.0)]];
        picture.paths.extend((0..crossed).map(|n| {
            let x = real(n) + 1.0;
            vec![point(x, -1.0), point(x, 1.0)]
        }));
        assert_eq!(crossings(&picture.paths), crossed);
        Solved {
            picture,
            work: 0,
            known: vec![true; 6],
            covered: false,
        }
    }

    fn column_seed() -> Seed {
        Seed {
            nodes: (0..6).map(|n| Some((0, 100.0 * real(n) + 18.0))).collect(),
            ..Seed::default()
        }
    }

    /// The index of the picture that stays.
    fn chosen(pictures: &[(usize, usize, f64)]) -> usize {
        let make = || -> Vec<Solved> {
            let draw = |&(moved, crossed, times)| drawn(moved, crossed, times);
            pictures.iter().map(draw).collect()
        };
        let stays = choose(make(), &column_seed(), &Options::PIXELS);
        let found = make().iter().position(|one| one.picture == stays);
        found.expect("one of the pictures")
    }

    // A moved thing costs half a crossing.
    #[test]
    fn the_picture_with_the_least_cost_stays() {
        assert_eq!(chosen(&[(0, 3, 1.0), (4, 0, 1.0), (5, 1, 1.0)]), 1);
        assert_eq!(chosen(&[(0, 1, 1.0), (4, 0, 1.0), (5, 1, 1.0)]), 0);
        assert_eq!(chosen(&[(0, 3, 1.0), (1, 3, 1.0), (4, 0, 1.0)]), 2);
    }

    #[test]
    fn the_first_of_two_pictures_with_equal_costs_stays() {
        assert_eq!(chosen(&[(0, 2, 1.0), (4, 0, 1.0), (2, 1, 1.0)]), 0);
        assert_eq!(chosen(&[(0, 9, 1.0), (4, 0, 1.0), (2, 1, 1.0)]), 1);
    }

    #[test]
    fn a_picture_that_is_much_too_large_does_not_stay() {
        assert_eq!(chosen(&[(0, 0, 1.4), (1, 0, 1.0), (4, 0, 1.0)]), 1);
        assert_eq!(chosen(&[(0, 0, 1.4), (1, 0, 1.4), (4, 9, 1.0)]), 2);
        assert_eq!(chosen(&[(0, 0, 1.2), (1, 0, 1.0), (4, 0, 1.0)]), 0);
    }

    // With no swept picture the graph is the earlier one.
    #[test]
    fn the_kept_picture_of_the_same_graph_stays_whatever_it_crosses() {
        assert_eq!(chosen(&[(0, 9, 1.0), (1, 0, 1.0)]), 0);
        assert_eq!(chosen(&[(0, 9, 1.4), (1, 0, 1.0)]), 1);
    }

    // The seed has a centre before it is rounded, and the picture after.
    #[test]
    fn a_box_that_a_cell_picture_rounds_has_not_moved() {
        let mut picture = drawn(0, 0, 1.0).picture;
        for node in &mut picture.nodes {
            node.height = 3.0;
        }
        let mut seed = column_seed();
        for (n, node) in seed.nodes.iter_mut().flatten().enumerate() {
            node.1 = 100.0 * real(n) + 1.5;
        }
        seed.nodes[2] = Some((0, 201.5 + 0.7));
        let known = [true; 6];
        let across = Options {
            direction: Direction::Across,
            ..Options::CELLS
        };
        assert_eq!(seed.moved(&picture, &known, &across), 0);
        // Down, the rank runs along x.
        let mut down = picture.clone();
        for node in &mut down.nodes {
            (node.x, node.y) = (node.y, node.x);
            (node.width, node.height) = (node.height, node.width);
        }
        assert_eq!(seed.moved(&down, &known, &Options::CELLS), 0);
        assert_eq!(seed.moved(&picture, &known, &Options::PIXELS), 1);
    }

    #[test]
    fn a_seed_with_keep_gives_the_kept_picture() {
        let (graph, mut seed) = spread();
        let options = &Options::PIXELS;
        let kept = solve(&graph, options, Start::Kept(&seed)).picture;
        assert_ne!(layout(&graph, options, Some(&seed)), kept);
        seed.keep = true;
        assert_eq!(layout(&graph, options, Some(&seed)), kept);
    }
}
