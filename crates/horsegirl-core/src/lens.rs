//! The lenses: which field of the facts each channel of a picture shows.
//!
//! A lens is data. It names a question, binds a field to each channel, states
//! the facts it needs and picks a solver. [`bind`] reads those dials and turns
//! a model into what the solver places, so the solver knows no lens: the
//! layered layout reads boxes, groups and links, and nothing tells it that the
//! picture is a flow.

mod seed;
mod seed_text;
pub mod weight;

use std::fmt;

use crate::layout::{self, End, Graph, Group, Layout, Node, radial};
use crate::model::{Fact, Link, Model, Rule, Show, Step, Story, Thing, ThingId};
use crate::scene::{self, Band, Occurrence, Placement, Routed, Scene, Unit};
use crate::text::Style;

pub use seed::{LinkKey, LinkSeed, NamedSeed, SeedUnit, StepKey};

/// A property of a picture that a field can set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// The position from left to right.
    X,
    /// The position from top to bottom.
    Y,
    /// The box that holds a thing.
    Inside,
    /// The palette slot of a thing.
    Colour,
    /// The distance of a thing from the centre of the picture.
    Radius,
    /// What one box of the picture stands for.
    Thing,
    /// The size of a box.
    Size,
    /// The width of a line.
    Thickness,
    /// What sits in a cell of a grid.
    Mark,
    /// The area of a box.
    Area,
}

/// What a channel shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// How many links lead to a thing on the longest path to it.
    Depth,
    /// The thing that holds a thing, as braces state it.
    Group,
    /// The value of the fact with this key, such as `owner`.
    Fact(&'static str),
    /// Each thing that a step of the story names, in the order of the model.
    Thing,
    /// The place of a step in its story.
    Step,
    /// The two things of each step are neighbours in the slot of the step.
    Closeness,
    /// How many links lie between a thing and the focus that `from` names,
    /// in either direction.
    Hops,
    /// How many things of the file a box stands for.
    Owned,
    /// How many links of the file run from the things of one box to the
    /// things of another.
    Crossing,
    /// The target of a link, along the columns of a grid.
    To,
    /// The source of a link, down the rows of a grid.
    From,
    /// A link between the thing of its row and the thing of its column.
    Link,
}

/// One binding of a field to a channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dial {
    pub channel: Channel,
    pub field: Field,
}

/// The program that places the shapes of a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Solver {
    /// Ranks from left to right, as `horsegirl_core::layout` places them.
    Layered,
    /// A column for each thing of a story and a row for each step, as
    /// `layout::sequence` places them.
    Sequence,
    /// A ring around a centre for each value of the field on the radius, as
    /// `layout::radial` places them.
    Radial,
    /// A row and a column for each thing and a mark in the cell of each link,
    /// as `layout::grid` places them.
    Grid,
    /// A rectangle for each group, divided among its parts in proportion to
    /// their numbers, as `layout::nested` places them.
    Nested,
    /// A line for each thing of a story, from left to right, as
    /// `layout::storyline` places them.
    Storyline,
}

/// A fact that a lens cannot draw without.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// At least one link.
    Links,
    /// At least one story.
    Story,
    /// A thing that `from` names, at the centre of the picture.
    Focus,
    /// At least two things that state an `owner`, or the key after `by`.
    Owner,
    /// A thing that states a number above 0 for the area, under the key
    /// after `area`, or `size`.
    Size,
}

/// A lens: the question it answers, its dials, the facts it needs and its
/// solver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lens {
    /// The word after `show`.
    pub name: &'static str,
    pub question: &'static str,
    pub dials: &'static [Dial],
    pub needs: &'static [Need],
    pub solver: Solver,
    /// The most boxes that a picture of this lens draws. Past it, the
    /// picture folds groups into one box each. See [`folds`].
    pub budget: usize,
}

/// The budget of every lens: the most boxes that one picture draws, where a
/// thing and a group are one box each. A picture with more is too dense to
/// read. The largest file of the layout corpus draws 43 boxes, and stays whole.
pub const BUDGET: usize = 60;

/// The widest that a lanes picture draws, in px, without the margin. A lanes
/// picture adds a box to the right for each step, so a long story is wider
/// than a screen, and the screen shows it scaled down. A screen 1920 px wide
/// shows a picture of 2400 px with its 14 px labels at 11 px, the smallest
/// text that stays easy to read. The sign-in story of LENS-58 has 11 steps
/// and draws 1857 px wide, so a story of about 14 such steps fits.
pub const LANES_WIDTH: f64 = 2400.0;

/// The flow lens: what depends on what.
pub const FLOW: Lens = Lens {
    name: "flow",
    question: "What depends on what.",
    dials: &[
        Dial {
            channel: Channel::X,
            field: Field::Depth,
        },
        Dial {
            channel: Channel::Inside,
            field: Field::Group,
        },
        Dial {
            channel: Channel::Colour,
            field: Field::Fact("owner"),
        },
    ],
    needs: &[Need::Links],
    solver: Solver::Layered,
    budget: BUDGET,
};

/// The sequence lens: who calls whom, in what order.
pub const SEQUENCE: Lens = Lens {
    name: "sequence",
    question: "Who calls whom, in what order.",
    dials: &[
        Dial {
            channel: Channel::X,
            field: Field::Thing,
        },
        Dial {
            channel: Channel::Y,
            field: Field::Step,
        },
    ],
    needs: &[Need::Story],
    solver: Solver::Sequence,
    budget: BUDGET,
};

/// The lanes lens: where the handoffs between owners are.
pub const LANES: Lens = Lens {
    name: "lanes",
    question: "Where the handoffs between owners are.",
    dials: &[
        Dial {
            channel: Channel::X,
            field: Field::Step,
        },
        Dial {
            channel: Channel::Y,
            field: Field::Fact("owner"),
        },
    ],
    needs: &[Need::Story],
    solver: Solver::Layered,
    budget: BUDGET,
};

/// The matrix lens: every link, with no line to cross.
pub const MATRIX: Lens = Lens {
    name: "matrix",
    question: "Every link, with no line to cross.",
    dials: &[
        Dial {
            channel: Channel::X,
            field: Field::To,
        },
        Dial {
            channel: Channel::Y,
            field: Field::From,
        },
        Dial {
            channel: Channel::Mark,
            field: Field::Link,
        },
    ],
    needs: &[Need::Links],
    solver: Solver::Grid,
    budget: BUDGET,
};

/// The rings lens: how far a failure spreads from one thing.
pub const RINGS: Lens = Lens {
    name: "rings",
    question: "How far a failure spreads from one thing.",
    dials: &[
        Dial {
            channel: Channel::Radius,
            field: Field::Hops,
        },
        Dial {
            channel: Channel::Colour,
            field: Field::Fact("owner"),
        },
    ],
    needs: &[Need::Focus],
    solver: Solver::Radial,
    budget: BUDGET,
};

/// The seams lens: where owners depend on each other.
pub const SEAMS: Lens = Lens {
    name: "seams",
    question: "Where owners depend on each other.",
    dials: &[
        Dial {
            channel: Channel::Thing,
            field: Field::Fact(OWNER),
        },
        Dial {
            channel: Channel::Size,
            field: Field::Owned,
        },
        Dial {
            channel: Channel::Thickness,
            field: Field::Crossing,
        },
    ],
    needs: &[Need::Owner],
    solver: Solver::Radial,
    budget: BUDGET,
};

/// The weight lens: what is big.
pub const WEIGHT: Lens = Lens {
    name: "weight",
    question: "What is big.",
    dials: &[
        Dial {
            channel: Channel::Inside,
            field: Field::Group,
        },
        Dial {
            channel: Channel::Area,
            field: Field::Fact(weight::SIZE),
        },
    ],
    needs: &[Need::Size],
    solver: Solver::Nested,
    budget: BUDGET,
};

/// The storyline lens: who works with whom, and when.
pub const STORYLINE: Lens = Lens {
    name: "storyline",
    question: "Who works with whom, and when.",
    dials: &[
        Dial {
            channel: Channel::X,
            field: Field::Step,
        },
        Dial {
            channel: Channel::Y,
            field: Field::Closeness,
        },
    ],
    needs: &[Need::Story],
    solver: Solver::Storyline,
    budget: BUDGET,
};

/// Every lens that this version draws.
pub const DRAWN: &[Lens] = &[
    FLOW, SEQUENCE, LANES, MATRIX, RINGS, SEAMS, WEIGHT, STORYLINE,
];

/// The lens that `show <name>` picks, when this version draws it.
#[must_use]
pub fn find(name: &str) -> Option<&'static Lens> {
    DRAWN.iter().find(|lens| lens.name == name)
}

/// The width of the room between the name of a thing and each side of its box.
pub const NAME_PAD: f64 = 14.0;
/// The height of the box of a thing.
pub const BOX_HEIGHT: f64 = 36.0;

/// The room between the name of a thing and each side of its box, on cells:
/// a border and a space.
pub const NAME_PAD_CELLS: f64 = 2.0;
/// The height of the box of a thing on cells: a border, the name and a
/// border.
pub const BOX_HEIGHT_CELLS: f64 = 3.0;

impl Lens {
    /// The field that this lens binds to `channel`.
    #[must_use]
    pub fn field(&self, channel: Channel) -> Option<Field> {
        let dial = self.dials.iter().find(|dial| dial.channel == channel);
        dial.map(|dial| dial.field)
    }

    /// The first dial that the solver of this lens cannot show.
    #[must_use]
    pub fn unshown(&self) -> Option<Dial> {
        // The layered solver ranks along x by the links, so x can show depth.
        // It can show the steps of a story too, when the lens pins each box
        // to the rank of its step and each lane to a value of the fact on y.
        // The sequence solver puts the things of a story along x and its
        // steps down y, and draws no group and no colour. The radial solver
        // puts each thing on a ring by its hops from the focus, or each owner
        // in a box on one ring. The storyline solver puts the steps along x
        // and brings the two things of each step together along y.
        let pins = self.pins_steps();
        let shown = |dial: &&Dial| match self.solver {
            Solver::Layered => match (dial.channel, dial.field) {
                (Channel::X, Field::Depth)
                | (Channel::Inside, Field::Group)
                | (Channel::Colour, Field::Fact(_)) => true,
                (Channel::X, Field::Step) | (Channel::Y, Field::Fact(_)) => pins,
                _ => false,
            },
            Solver::Sequence => matches!(
                (dial.channel, dial.field),
                (Channel::X, Field::Thing) | (Channel::Y, Field::Step)
            ),
            Solver::Radial => matches!(
                (dial.channel, dial.field),
                (Channel::Radius, Field::Hops)
                    | (Channel::Colour | Channel::Thing, Field::Fact(_))
                    | (Channel::Size, Field::Owned)
                    | (Channel::Thickness, Field::Crossing)
            ),
            Solver::Grid => matches!(
                (dial.channel, dial.field),
                (Channel::X, Field::To) | (Channel::Y, Field::From) | (Channel::Mark, Field::Link)
            ),
            Solver::Nested => matches!(
                (dial.channel, dial.field),
                (Channel::Inside, Field::Group) | (Channel::Area, Field::Fact(_))
            ),
            Solver::Storyline => matches!(
                (dial.channel, dial.field),
                (Channel::X, Field::Step) | (Channel::Y, Field::Closeness)
            ),
        };
        self.dials.iter().find(|dial| !shown(dial)).copied()
    }

    /// Whether the lens binds x to the steps of a story, so that the layered
    /// solver takes pinned ranks: a box for each step, in the rank of the
    /// step, and a lane for each value of the fact on y. A storyline binds
    /// x to the steps too, but its own solver places them.
    #[must_use]
    pub fn pins_steps(&self) -> bool {
        self.solver == Solver::Layered && self.field(Channel::X) == Some(Field::Step)
    }

    /// Whether the picture file of this lens keeps a [`NamedSeed`]: the layered
    /// solver draws it, without pinned steps.
    #[must_use]
    pub fn takes_seed(&self) -> bool {
        self.solver == Solver::Layered && !self.pins_steps()
    }

    /// Whether the solver of this lens places in character cells, so the text
    /// backend can draw it. The sequence solver, the lanes and the radial
    /// solver place in px only.
    #[must_use]
    pub fn draws_cells(&self) -> bool {
        self.takes_seed()
    }

    /// The key of the fact whose values are the boxes of a picture of this
    /// lens: the key after `by`, or the key of the dial on `thing`. `None`
    /// for a lens that draws a box for each thing.
    #[must_use]
    pub fn grouped_by<'a>(&self, arg: Option<&'a str>) -> Option<&'a str> {
        match self.field(Channel::Thing) {
            Some(Field::Fact(key)) => Some(arg.unwrap_or(key)),
            _ => None,
        }
    }

    /// The needs of this lens that `model` does not meet, in the order of
    /// [`Lens::needs`]. `arg` is the name after `of`, `from` or `by`.
    #[must_use]
    pub fn missing(&self, model: &Model, arg: Option<&str>) -> Vec<Need> {
        missing_of(self.needs, model, arg)
    }
}

/// The members of `needs` that `model` does not meet, in order. `arg` is the
/// name after `of`, `from` or `by`. A model meets [`Need::Focus`] when it
/// has a thing to name after `from`; the check reads the name itself, with
/// `E0307`. A model meets [`Need::Owner`] when the things that a seams
/// picture draws state two values of the key `arg`, or of `owner` when
/// `arg` is `None`; the check says what to add, with `E0309`.
#[must_use]
pub fn missing_of(needs: &[Need], model: &Model, arg: Option<&str>) -> Vec<Need> {
    let met = |need: &Need| match need {
        Need::Links => !model.links.is_empty(),
        Need::Story => !model.stories.is_empty(),
        Need::Focus => !model.things.is_empty(),
        Need::Owner => seams_values(model, arg.unwrap_or(OWNER)).len() >= 2,
        Need::Size => {
            let key = arg.unwrap_or(weight::SIZE);
            // A number on a group is not read: a group is the sum of its parts.
            let holding = model.holding();
            (0..model.things.len()).any(|thing| {
                !holding[thing]
                    && weight::stated(model, thing, key)
                        .and_then(weight::amount)
                        .is_some_and(|number| number > 0.0)
            })
        }
    };
    needs.iter().filter(|need| !met(need)).copied().collect()
}

/// The key that a seams picture groups by when its line has no `by`.
const OWNER: &str = "owner";

/// The fact of a seams box that holds how many things it stands for.
pub const THINGS: &str = "things";

/// The fact of a seams line that holds how many links it stands for. The
/// scene binds thickness to it, so the line is as wide as its links.
pub const LINKS: &str = "links";

/// Whether a seams picture of `model` draws each thing in a box: a thing
/// that holds no part always, and a group only when it has a link of its
/// own. A group with no link stands for nothing that the picture shows
/// (ADR-279), though its parts take its `owner` (ADR-288).
#[must_use]
pub fn seams_drawn(model: &Model) -> Vec<bool> {
    let mut drawn = vec![true; model.things.len()];
    for thing in &model.things {
        if let Some(group) = thing.parent {
            drawn[group] = false;
        }
    }
    for link in &model.links {
        drawn[link.from] = true;
        drawn[link.to] = true;
    }
    drawn
}

/// The value of the fact `key` that each thing of `model` states itself, or
/// `None`. A part does not take the value of its group.
pub(crate) fn own_values<'a>(model: &'a Model, key: &str) -> Vec<Option<&'a str>> {
    let value = |thing: &'a Thing| {
        (thing.facts.iter())
            .find(|fact| fact.key == key)
            .map(|fact| fact.value.as_str())
    };
    model.things.iter().map(value).collect()
}

/// Each distinct value of `key` that a thing of a seams picture of `model`
/// states itself, in the order of the things. The box of no value is not
/// one of them.
#[must_use]
pub fn seams_values<'a>(model: &'a Model, key: &str) -> Vec<&'a str> {
    let drawn = seams_drawn(model);
    let mut values: Vec<&str> = Vec::new();
    for (thing, value) in own_values(model, key).into_iter().enumerate() {
        if let Some(value) = value.filter(|value| drawn[thing] && !values.contains(value)) {
            values.push(value);
        }
    }
    values
}

/// A model as the solver reads it, with the thing or the link of the model
/// that each entry of the graph stands for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bound {
    pub graph: Graph,
    /// The thing of each node of the graph.
    pub nodes: Vec<ThingId>,
    /// The thing of each group of the graph.
    pub groups: Vec<ThingId>,
    /// The index in the model of each link of the graph.
    pub links: Vec<usize>,
}

/// Reads the dials of `lens` and turns `model` into the graph of its solver.
///
/// A thing that holds something is a group when the lens binds `inside` to
/// `group`; every other thing is a box as wide as its name. A link that starts
/// or ends at a group meets the border of the group box. A link between a
/// group and itself or a thing inside it is left out, and the check reports
/// it as `W0110`.
///
/// # Panics
///
/// When `lens` binds a channel to a field that its solver cannot show. The
/// lenses are constants, and a test binds each one.
#[must_use]
pub fn bind(model: &Model, lens: &Lens, style: Style) -> Bound {
    bind_in(model, lens, Unit::Px(style))
}

/// [`bind`], with each box and label sized in `unit`.
///
/// # Panics
///
/// As [`bind`].
#[must_use]
pub fn bind_in(model: &Model, lens: &Lens, unit: Unit) -> Bound {
    let (pad, height) = match unit {
        Unit::Px(_) => (NAME_PAD, BOX_HEIGHT),
        Unit::Cell => (NAME_PAD_CELLS, BOX_HEIGHT_CELLS),
    };
    if let Some(dial) = lens.unshown() {
        panic!("the {} solver cannot show {dial}", lens.solver);
    }
    let groups = if lens.field(Channel::Inside) == Some(Field::Group) {
        model.groups()
    } else {
        Vec::new()
    };
    let group_of = |thing: ThingId| groups.iter().position(|&g| g == thing);
    let nodes: Vec<ThingId> = (0..model.things.len())
        .filter(|&thing| group_of(thing).is_none())
        .collect();
    let node_of = |thing: ThingId| nodes.iter().position(|&n| n == thing);
    let parent = |thing: ThingId| model.things[thing].parent.and_then(group_of);
    let end = |thing: ThingId| match group_of(thing) {
        Some(group) => End::Group(group),
        None => End::Node(node_of(thing).expect("a thing that is no group is a node")),
    };
    let links: Vec<(usize, (End, End))> = model
        .links
        .iter()
        .enumerate()
        .filter(|(_, link)| {
            let holds = |group: ThingId, thing: ThingId| {
                group_of(group).is_some() && model.within(thing, group)
            };
            !holds(link.from, link.to) && !holds(link.to, link.from)
        })
        .map(|(id, link)| (id, (end(link.from), end(link.to))))
        .collect();
    let label = |&(id, _): &(usize, _)| {
        let labels = &model.links[id].labels;
        (!labels.is_empty()).then(|| unit.measure(&labels.join(", ")))
    };
    let graph = Graph {
        nodes: nodes
            .iter()
            .map(|&thing| Node {
                width: unit.measure(&model.things[thing].name).width + 2.0 * pad,
                height,
                group: parent(thing),
            })
            .collect(),
        groups: groups
            .iter()
            .map(|&thing| Group {
                parent: parent(thing),
                width: unit.measure(&model.things[thing].name).width,
            })
            .collect(),
        labels: links.iter().map(label).collect(),
        links: links.iter().map(|&(_, ends)| ends).collect(),
        pin: None,
    };
    Bound {
        graph,
        nodes,
        groups,
        links: links.iter().map(|&(id, _)| id).collect(),
    }
}

/// Where a picture of the solver puts each thing and each link of the model.
#[must_use]
pub fn place(model: &Model, bound: &Bound, picture: &Layout) -> Placement {
    let mut placement = Placement {
        things: vec![None; model.things.len()],
        links: vec![Vec::new(); model.links.len()],
        labels: vec![None; model.links.len()],
        ..Placement::default()
    };
    for (&thing, node) in bound.nodes.iter().zip(&picture.nodes) {
        placement.things[thing] = Some(*node);
    }
    for (&thing, group) in bound.groups.iter().zip(&picture.groups) {
        placement.things[thing] = *group;
    }
    for (link, &id) in bound.links.iter().enumerate() {
        placement.links[id].clone_from(&picture.paths[link]);
        placement.labels[id] = picture.labels[link];
    }
    placement
}

/// The groups that a picture folds into one box each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folds {
    /// The groups at the last level that `at depth` draws, in the order of
    /// first mention.
    pub depth: Vec<ThingId>,
    /// The groups that keep the picture within the budget of its lens, in
    /// the order of folding: innermost, then largest, first. Each has the number of things
    /// inside it that the picture would draw without the fold.
    pub budget: Vec<(ThingId, usize)>,
    /// The groups that stay open, in the order of first mention, each with
    /// the number of things inside it that the picture draws.
    pub open: Vec<(ThingId, usize)>,
    /// The boxes that the picture would draw with the depth folds alone.
    pub boxes: usize,
}

impl Folds {
    /// Every folded group: the depth folds, then the budget folds.
    #[must_use]
    pub fn all(&self) -> Vec<ThingId> {
        let budget = self.budget.iter().map(|&(group, _)| group);
        self.depth.iter().copied().chain(budget).collect()
    }
}

/// The groups that a picture of `model` through `lens` folds.
///
/// `at depth n` draws `n` levels of things: a top-level thing is at level 1,
/// and a group at level `n` is one box. Then, while the picture has more boxes
/// than the budget of the lens, the open group with the most things inside
/// folds, the first mentioned of equal groups first. Only a group that holds
/// no open group can fold, so a group folds after the groups inside it. A lens
/// that draws no group folds nothing.
#[must_use]
pub fn folds(model: &Model, lens: &Lens, depth: Option<usize>) -> Folds {
    let count = model.things.len();
    if lens.field(Channel::Inside) != Some(Field::Group) {
        return Folds {
            boxes: count,
            ..Folds::default()
        };
    }
    let ancestors: Vec<Vec<ThingId>> = (0..count)
        .map(|thing| {
            std::iter::successors(model.things[thing].parent, |&p| model.things[p].parent).collect()
        })
        .collect();
    let groups = model.groups();
    // `check` refuses `at depth 0`, which would draw nothing.
    let folds_at = depth.map(|n| n.max(1));
    let depth: Vec<ThingId> = groups
        .iter()
        .copied()
        .filter(|&group| Some(ancestors[group].len() + 1) == folds_at)
        .collect();
    let mut folded = vec![false; count];
    for &group in &depth {
        folded[group] = true;
    }
    // The things that the picture draws, and the things inside each group
    // that it draws.
    let mut inside = vec![0; count];
    let mut boxes = 0;
    let hidden: Vec<bool> = ancestors
        .iter()
        .map(|chain| chain.iter().any(|&a| folded[a]))
        .collect();
    for (chain, _) in ancestors
        .iter()
        .zip(&hidden)
        .filter(|(_, hidden)| !**hidden)
    {
        boxes += 1;
        for &a in chain {
            inside[a] += 1;
        }
    }
    // A group is open when it is drawn with its parts inside. `held` counts
    // the open groups that each group holds, so that a fold costs one walk up
    // and one look at each group, not one look at every pair of them.
    let mut open: Vec<bool> = (0..count).map(|id| !folded[id] && !hidden[id]).collect();
    let mut held = vec![0; count];
    for &group in groups.iter().filter(|&&group| open[group]) {
        if let Some(holder) = model.things[group].parent {
            held[holder] += 1;
        }
    }
    let mut budget = Vec::new();
    let mut now = boxes;
    while now > lens.budget {
        // A group counts the things of every group inside it, so an outer
        // group would always win and fold the picture into one box. Only the
        // innermost open groups can fold. The first of equal groups wins, so
        // the reverse of the id breaks a tie.
        let Some(largest) = groups
            .iter()
            .copied()
            .filter(|&group| open[group] && held[group] == 0)
            .max_by_key(|&group| (inside[group], std::cmp::Reverse(group)))
        else {
            break;
        };
        let gone = inside[largest];
        budget.push((largest, gone));
        open[largest] = false;
        inside[largest] = 0;
        now -= gone;
        for &a in &ancestors[largest] {
            inside[a] -= gone;
        }
        if let Some(holder) = model.things[largest].parent {
            held[holder] -= 1;
        }
    }
    let open = groups
        .iter()
        .copied()
        .filter(|&group| open[group])
        .map(|group| (group, inside[group]))
        .collect();
    Folds {
        depth,
        budget,
        open,
        boxes,
    }
}

/// `model` with each group of `folded` as one box: the things inside it are
/// gone, and a link or a rule that ends inside it ends at the group. Two
/// links that become one are one link with the labels of both, and a link
/// that the fold puts inside one box is gone. With nothing folded, the model
/// is the same.
#[must_use]
pub fn fold(model: &Model, folded: &[ThingId]) -> Model {
    if folded.is_empty() {
        return Model {
            misplaced: Vec::new(),
            ..model.clone()
        };
    }
    // The outermost folded group that holds a thing stands for it.
    let stand_in = |thing: ThingId| {
        std::iter::successors(Some(thing), |&p| model.things[p].parent)
            .filter(|at| folded.contains(at))
            .last()
            .unwrap_or(thing)
    };
    let kept: Vec<ThingId> = (0..model.things.len())
        .filter(|&thing| stand_in(thing) == thing)
        .collect();
    let mut index = vec![0; model.things.len()];
    for (new, &old) in kept.iter().enumerate() {
        index[old] = new;
    }
    let id = |thing: ThingId| index[stand_in(thing)];
    let things = kept
        .iter()
        .map(|&thing| Thing {
            parent: model.things[thing].parent.map(id),
            ..model.things[thing].clone()
        })
        .collect();
    let mut links: Vec<Link> = Vec::new();
    for link in &model.links {
        let (from, to) = (id(link.from), id(link.to));
        // A link that a fold puts inside one box is gone. A link that the
        // file states from a thing to itself stays.
        if from == to && link.from != link.to {
            continue;
        }
        match links.iter_mut().find(|l| (l.from, l.to) == (from, to)) {
            Some(same) => {
                for label in &link.labels {
                    if !same.labels.contains(label) {
                        same.labels.push(label.clone());
                    }
                }
                same.guess &= link.guess;
                for evidence in &link.evidence {
                    crate::model::cite(&mut same.evidence, Some(evidence));
                }
                crate::data::add_facts(&mut same.facts, &link.facts);
            }
            None => links.push(Link {
                from,
                to,
                ..link.clone()
            }),
        }
    }
    let mut rules: Vec<Rule> = Vec::new();
    for rule in &model.rules {
        let (from, to) = (id(rule.from), id(rule.to));
        let inside = from == to && rule.from != rule.to;
        if !inside && !rules.iter().any(|r| (r.from, r.to) == (from, to)) {
            rules.push(Rule {
                from,
                to,
                ..rule.clone()
            });
        }
    }
    Model {
        things,
        links,
        rules,
        shows: model.shows.clone(),
        loads: model.loads.clone(),
        // A fold renumbers the links, so a story's steps would point at the
        // wrong ones. A picture does not read a story.
        stories: if folded.is_empty() {
            model.stories.clone()
        } else {
            Vec::new()
        },
        // The checks read misplaced names, and a picture does not.
        misplaced: Vec::new(),
    }
}

/// `model` with only the things that state `fact`, as `where field is value`
/// selects them, and the links and the rules among them. A thing that states
/// the fact is in the nearest group around it that states it too, or at the
/// top. Of the facts of a group, only `owner` is in its parts too
/// ([`Model::inherit_owners`]).
#[must_use]
pub fn select(model: &Model, fact: &Fact) -> Model {
    let kept: Vec<ThingId> = (0..model.things.len())
        .filter(|&thing| model.things[thing].facts.contains(fact))
        .collect();
    let index = |thing: ThingId| kept.iter().position(|&k| k == thing);
    let things = kept
        .iter()
        .map(|&thing| Thing {
            parent: std::iter::successors(model.things[thing].parent, |&p| model.things[p].parent)
                .find_map(index),
            ..model.things[thing].clone()
        })
        .collect();
    // The position in the selection of each link of `model` that it keeps.
    let mut renumbered: Vec<Option<usize>> = Vec::with_capacity(model.links.len());
    let mut links = Vec::new();
    for link in &model.links {
        let kept = index(link.from).zip(index(link.to));
        renumbered.push(kept.map(|_| links.len()));
        if let Some((from, to)) = kept {
            links.push(Link {
                from,
                to,
                ..link.clone()
            });
        }
    }
    // A step of a link that the selection drops is no step of the picture.
    let stories = model
        .stories
        .iter()
        .map(|story| Story {
            steps: story
                .steps
                .iter()
                .filter_map(|step| {
                    Some(Step {
                        link: renumbered[step.link]?,
                        ..step.clone()
                    })
                })
                .collect(),
            ..story.clone()
        })
        .collect();
    let rules = model
        .rules
        .iter()
        .filter_map(|rule| {
            Some(Rule {
                from: index(rule.from)?,
                to: index(rule.to)?,
                ..rule.clone()
            })
        })
        .collect();
    Model {
        things,
        links,
        rules,
        shows: model.shows.clone(),
        loads: model.loads.clone(),
        stories,
        // The checks read misplaced names, and a picture does not.
        misplaced: Vec::new(),
    }
}

/// The model that the picture of `show` draws: `model`, or the things that
/// its `where` clause selects, with only the story that `of` names. A file
/// with no `show` line draws all of `model`.
#[must_use]
pub fn shown(model: &Model, show: Option<&Show>) -> Model {
    let mut shown = match show.and_then(|show| show.select.as_ref()) {
        Some(select) => self::select(model, &select.fact),
        None => model.clone(),
    };
    if show.is_some_and(|show| show.lens == WEIGHT.name && show.select.is_some()) {
        weight::prune(&mut shown, model);
    }
    if let Some((_, name)) = show.and_then(|show| show.arg.as_ref()) {
        shown.stories.retain(|story| &story.name == name);
    }
    shown
}

/// The picture of `model` through `lens`: fold, bind, solve, place, and mark
/// the fact that picks the colour of each thing. `depth` is the number after
/// `at depth` on the `show` line.
///
/// [`RINGS`] draws around a focus, which this function does not take, so it
/// gives an empty picture here. Draw it through [`draw_in`] with the name
/// after `from`. [`SEAMS`] groups by `owner` here, and by another key
/// through [`draw_in`].
#[must_use]
pub fn draw(model: &Model, lens: &Lens, depth: Option<usize>, style: Style) -> Scene {
    debug_assert!(
        !lens.needs.contains(&Need::Focus),
        "the `{}` lens needs a focus: draw it through `draw_in`",
        lens.name
    );
    draw_in(model, lens, depth, None, Unit::Px(style), None).0
}

/// The picture of [`draw`] in `unit`, and its [`NamedSeed`] when the lens
/// draws with the layered solver (without pinned steps) or the storyline
/// solver. In px it reads
/// across, for the SVG backend. In cells it reads down with whole positions,
/// for the text backend, because a terminal is wide enough for the widest
/// rank of a flow and not for the sum of its ranks (SPIKE-187).
///
/// When `seed` is given and matches `lens` and `unit`, the layered solver
/// starts from it. A seed of another lens or unit is ignored.
///
/// A lens of a story, such as sequence or lanes, draws the first story of
/// `model`, which [`shown`] leaves as the story that `of` names. A model
/// with no story draws nothing. `arg` is the name after `of`, `from` or `by`.
/// For the weight lens, `arg` is the key that `area` names, or `None` for
/// `size`. The rings lens draws around the thing of that name, and draws nothing
/// when no thing has it. The seams lens groups by the fact with that key,
/// or by `owner` when `arg` is `None`.
///
/// # Panics
///
/// When `lens` draws a story, rings or seams and `unit` is cells. Those
/// pictures place in px only, and [`Lens::draws_cells`] says so.
#[must_use]
pub fn draw_in(
    model: &Model,
    lens: &Lens,
    depth: Option<usize>,
    arg: Option<&str>,
    unit: Unit,
    seed: Option<&NamedSeed>,
) -> (Scene, Option<NamedSeed>) {
    draw_folded(
        model,
        lens,
        &folds(model, lens, depth).all(),
        arg,
        unit,
        seed,
    )
}

/// [`draw_in`], with each group of `folded` as one box and no other fold.
pub(crate) fn draw_folded(
    model: &Model,
    lens: &Lens,
    folded: &[ThingId],
    arg: Option<&str>,
    unit: Unit,
    seed: Option<&NamedSeed>,
) -> (Scene, Option<NamedSeed>) {
    let px = |unit: Unit| match unit {
        Unit::Px(style) => style,
        Unit::Cell => panic!("the `{}` lens places in px only", lens.name),
    };
    // A lane is coloured as the things of its owner are, so the fact on y
    // picks the colour of a lanes picture.
    let colour = match (lens.solver, lens.pins_steps()) {
        (Solver::Layered, true) => lens.field(Channel::Y),
        _ => lens.field(Channel::Colour),
    };
    let (mut scene, next) = match (lens.solver, colour) {
        (Solver::Layered, Some(Field::Fact(key))) if lens.pins_steps() => {
            (lanes(model, key, px(unit)), None)
        }
        (Solver::Layered, _) => {
            let (scene, next) = layered(model, lens, folded, unit, seed);
            (scene, Some(next))
        }
        (Solver::Sequence, _) => (sequence(model, px(unit)), None),
        (Solver::Radial, _) => (
            match lens.grouped_by(arg) {
                Some(key) => seams(model, key, px(unit)),
                None => rings(model, arg, px(unit)),
            },
            None,
        ),
        (Solver::Grid, _) => (matrix(model, px(unit)), None),
        (Solver::Nested, _) => {
            let key = arg.unwrap_or(weight::SIZE);
            (weight::picture(model, key, folded, px(unit)).0, None)
        }
        (Solver::Storyline, _) => {
            px(unit);
            let (scene, next) = storyline(model, lens, unit, seed);
            (scene, Some(next))
        }
    };
    scene.colour = match colour {
        Some(Field::Fact(key)) => Some(key.to_owned()),
        _ => None,
    };
    (scene, next)
}

/// The picture of the layered solver: fold, bind, solve and place.
fn layered(
    model: &Model,
    lens: &Lens,
    folded: &[ThingId],
    unit: Unit,
    seed: Option<&NamedSeed>,
) -> (Scene, NamedSeed) {
    let model = &fold(model, folded);
    let bound = bind_in(model, lens, unit);
    let options = match unit {
        Unit::Px(_) => &layout::Options::PIXELS,
        Unit::Cell => &layout::Options::CELLS,
    };
    let mapped = seed.and_then(|seed| seed.map(model, &bound, lens, unit));
    let picture = layout::layout(&bound.graph, options, mapped.as_ref());
    let next = NamedSeed::from_seed(model, &bound, lens, unit, &picture.seed);
    let scene = scene::build_in(model, &place(model, &bound, &picture), unit);
    (scene, next)
}

/// The picture of the grid solver: a row and a column for each thing, and a
/// mark in the cell of each link. The lens binds no `inside`, so a group is
/// a row and a column like any other thing.
fn matrix(model: &Model, style: Style) -> Scene {
    let mut flat = model.clone();
    for thing in &mut flat.things {
        thing.parent = None;
    }
    let placement = layout::grid::place(&flat, style);
    scene::build(&flat, &placement, style)
}

/// The picture of the sequence solver: the first story of `model`, with a
/// head box for each thing that it names. A lens of this solver binds no
/// `inside`, so no thing is a group: a group that a step names is a column
/// like any other thing.
fn sequence(model: &Model, style: Style) -> Scene {
    let mut flat = model.clone();
    for thing in &mut flat.things {
        thing.parent = None;
    }
    let placement = if flat.stories.is_empty() {
        Placement::default()
    } else {
        layout::sequence::place(&flat, 0, style)
    };
    scene::build(&flat, &placement, style)
}

/// The picture of the storyline solver: a track for each thing that a step of
/// the first story of `model` names, and a link for each step. The lens binds
/// no `inside`, so a group that a step names has a track like any other thing.
///
/// A step that `seed` holds keeps its order (SPIKE-75 keeps an earlier
/// picture the same way).
fn storyline(
    model: &Model,
    lens: &Lens,
    unit: Unit,
    seed: Option<&NamedSeed>,
) -> (Scene, NamedSeed) {
    let Unit::Px(style) = unit else {
        unreachable!("a storyline places in px only")
    };
    let mut flat = model.clone();
    for thing in &mut flat.things {
        thing.parent = None;
    }
    let keys = seed::step_keys(&flat);
    let mut things = Vec::new();
    let mut orders = Vec::new();
    let mut placement = Placement::default();
    if let Some(story) = flat.stories.first_mut() {
        number_labels(story);
        let lines = layout::storyline::lines(&flat, 0);
        things = lines.things;
        let earlier = seed.and_then(|seed| seed.orders(&flat, lens, unit, &keys, &things));
        orders = match earlier {
            Some(earlier) => {
                layout::storyline::order_from(things.len(), &lines.pairs, &earlier).orders
            }
            None => layout::storyline::order(things.len(), &lines.pairs).orders,
        };
        placement = layout::storyline::place_orders(&flat, 0, style, &orders);
    }
    let next = NamedSeed::from_orders(&flat, lens, unit, keys, &things, &orders);
    (scene::build(&flat, &placement, style), next)
}

/// Starts the label of each step with its number, because a reader follows
/// the numbers across the lanes of a lanes picture and along the tracks of a
/// storyline.
fn number_labels(story: &mut Story) {
    for step in &mut story.steps {
        step.label = Some(match &step.label {
            Some(label) => format!("{}. {label}", step.number),
            None => format!("{}.", step.number),
        });
    }
}

/// The picture of the radial solver: the focus at the centre, and each thing
/// that a path of links reaches on the ring of its hops from the focus
/// (ADR-271). A link counts in either direction, because a failure reaches a
/// caller and a callee. A thing that no path reaches is not drawn. The lens
/// binds no `inside`, so a group is a box like any other thing.
///
/// The solver lists each link whose label it could not place clean in
/// `crowded`. The picture draws such a label where the solver put it: a
/// dropped label would lose a fact, and the read-back counts the collision.
fn rings(model: &Model, focus: Option<&str>, style: Style) -> Scene {
    let mut flat = model.clone();
    for thing in &mut flat.things {
        thing.parent = None;
    }
    let start = focus.and_then(|name| flat.things.iter().position(|t| t.name == name));
    let Some(start) = start else {
        return scene::build(&flat, &Placement::default(), style);
    };
    let hops = hops(&flat, start);
    let things: Vec<ThingId> = (0..flat.things.len())
        .filter(|&t| hops[t].is_some())
        .collect();
    let mut node = vec![None; flat.things.len()];
    for (index, &thing) in things.iter().enumerate() {
        node[thing] = Some(index);
    }
    // A path reaches both ends of a link or neither, so a link is drawn
    // when its start is reached.
    let drawn: Vec<usize> = (0..flat.links.len())
        .filter(|&id| node[flat.links[id].from].is_some())
        .collect();
    let unit = Unit::Px(style);
    let graph = radial::Graph {
        nodes: things
            .iter()
            .map(|&thing| radial::Node {
                width: unit.measure(&flat.things[thing].name).width + 2.0 * NAME_PAD,
                height: BOX_HEIGHT,
                ring: hops[thing].expect("a drawn thing is reached"),
            })
            .collect(),
        links: drawn
            .iter()
            .map(|&id| {
                let link = &flat.links[id];
                let end = |thing: ThingId| node[thing].expect("both ends are reached");
                (end(link.from), end(link.to))
            })
            .collect(),
        labels: drawn
            .iter()
            .map(|&id| {
                let labels = &flat.links[id].labels;
                (!labels.is_empty()).then(|| unit.measure(&labels.join(", ")))
            })
            .collect(),
    };
    let picture = radial::layout(&graph);
    let mut placement = Placement {
        things: vec![None; flat.things.len()],
        links: vec![Vec::new(); flat.links.len()],
        labels: vec![None; flat.links.len()],
        ..Placement::default()
    };
    for (&thing, rect) in things.iter().zip(&picture.nodes) {
        placement.things[thing] = Some(*rect);
    }
    for (k, &id) in drawn.iter().enumerate() {
        placement.links[id].clone_from(&picture.paths[k]);
        placement.labels[id] = picture.labels[k];
    }
    let mut scene = scene::build(&flat, &placement, style);
    scene.focus = Some(flat.things[start].name.clone());
    scene
}

/// The picture of the seams lens: a box for each value of the fact `key`,
/// on one ring, and a line from one box to another for the links that run
/// from the things of the first to the things of the second (ADR-279).
///
/// A box holds the things of [`seams_drawn`] that state the value
/// themselves. A thing that states no value goes in the box of
/// [`no_value_lane`], such as `no owner`, last. The box of a value is larger
/// for more things, and has their number as the fact [`THINGS`]. A line has
/// the number of its links as the fact [`LINKS`] and as its label, and the
/// scene binds thickness to that fact. A link between two things of one box
/// is no seam and is not drawn. A line is a guess when each of its links is
/// a guess.
///
/// Every box is on one ring, because no owner is the centre of the question.
/// The solver puts the boxes with the most lines between them next to each
/// other.
fn seams(model: &Model, key: &str, style: Style) -> Scene {
    let drawn = seams_drawn(model);
    let value = own_values(model, key);
    let none = no_value_lane(key, value.iter().flatten().copied());
    let name = |thing: ThingId| value[thing].unwrap_or(none.as_str());
    let mut boxes: Vec<(&str, usize)> = Vec::new();
    // The box of no value comes last, after every stated value.
    let things = || (0..model.things.len()).filter(|&thing| drawn[thing]);
    let stated = things().filter(|&thing| value[thing].is_some());
    let unstated = things().filter(|&thing| value[thing].is_none());
    for thing in stated.chain(unstated) {
        match boxes.iter_mut().find(|(n, _)| *n == name(thing)) {
            Some((_, owned)) => *owned += 1,
            None => boxes.push((name(thing), 1)),
        }
    }
    // Both ends of a link are drawn, so each is in a box.
    let box_of = |thing: ThingId| {
        boxes
            .iter()
            .position(|&(n, _)| n == name(thing))
            .expect("each end of a link is in a box")
    };
    // Each seam: its two boxes, its links and whether each is a guess.
    let mut seams: Vec<(usize, usize, usize, bool)> = Vec::new();
    for link in &model.links {
        let (from, to) = (box_of(link.from), box_of(link.to));
        if from == to {
            continue;
        }
        match seams.iter_mut().find(|s| (s.0, s.1) == (from, to)) {
            Some(seam) => {
                seam.2 += 1;
                seam.3 &= link.guess;
            }
            None => seams.push((from, to, 1, link.guess)),
        }
    }
    let count = |key: &str, n: usize| Fact {
        key: key.to_owned(),
        value: n.to_string(),
    };
    let flat = Model {
        things: boxes
            .iter()
            .map(|&(name, owned)| Thing {
                name: name.to_owned(),
                mentions: Vec::new(),
                parent: None,
                facts: vec![count(THINGS, owned)],
            })
            .collect(),
        links: seams
            .iter()
            .map(|&(from, to, links, guess)| Link {
                from,
                to,
                labels: vec![links.to_string()],
                span: 0..0,
                guess,
                evidence: Vec::new(),
                facts: vec![count(LINKS, links)],
            })
            .collect(),
        ..Model::default()
    };
    let unit = Unit::Px(style);
    let graph = radial::Graph {
        nodes: boxes
            .iter()
            .map(|&(name, owned)| {
                let side = owned_side(owned);
                radial::Node {
                    width: (unit.measure(name).width + 2.0 * NAME_PAD).max(side),
                    height: side,
                    ring: 0,
                }
            })
            .collect(),
        links: seams.iter().map(|&(from, to, _, _)| (from, to)).collect(),
        labels: flat
            .links
            .iter()
            .map(|link| Some(unit.measure(&link.labels[0])))
            .collect(),
    };
    let picture = radial::layout(&graph);
    let placement = Placement {
        things: picture.nodes.iter().copied().map(Some).collect(),
        links: picture.paths,
        labels: picture.labels,
        ..Placement::default()
    };
    let mut scene = scene::build(&flat, &placement, style);
    scene.thickness = Some(LINKS.to_owned());
    scene.by = Some(key.to_owned());
    scene
}

/// The side of the box of a value that `owned` things state: the height of
/// a box of one thing, times the square root of the count, so the area of
/// the box grows as the count does. A box is at least as wide as its name.
fn owned_side(owned: usize) -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "a count of things is small")]
    let owned = owned as f64;
    // A square root is exact to the last bit on every platform.
    BOX_HEIGHT * owned.sqrt()
}

/// The hops from `start` to each thing of `model` along links in either
/// direction, or `None` for a thing that no path reaches.
pub(crate) fn hops(model: &Model, start: ThingId) -> Vec<Option<usize>> {
    let mut neighbours: Vec<Vec<ThingId>> = vec![Vec::new(); model.things.len()];
    for link in &model.links {
        neighbours[link.from].push(link.to);
        neighbours[link.to].push(link.from);
    }
    let mut hops = vec![None; model.things.len()];
    hops[start] = Some(0);
    let mut queue = std::collections::VecDeque::from([(start, 0)]);
    while let Some((thing, n)) = queue.pop_front() {
        for &next in &neighbours[thing] {
            if hops[next].is_none() {
                hops[next] = Some(n + 1);
                queue.push_back((next, n + 1));
            }
        }
    }
    hops
}

/// The lane of a thing that states no `key`, such as `no owner`.
#[must_use]
pub fn no_value(key: &str) -> String {
    format!("no {key}")
}

/// The lane of the things that state no `key`, given the values that the
/// things state. A thing may state the value `no owner` itself. The lane of
/// the things with no value then takes a longer name, so the picture keeps
/// the two apart.
#[must_use]
pub fn no_value_lane<'a>(key: &str, stated: impl IntoIterator<Item = &'a str>) -> String {
    let stated: Vec<&str> = stated.into_iter().collect();
    let mut lane = no_value(key);
    while stated.contains(&lane.as_str()) {
        lane.push_str(" stated");
    }
    lane
}

/// The lane of each thing in `drawn` for the fact `key`: the stated value,
/// or the lane of the things with no value.
fn lane_of<'a>(
    model: &'a Model,
    key: &'a str,
    drawn: impl Iterator<Item = ThingId> + Clone,
) -> impl Fn(ThingId) -> String + 'a {
    let stated = move |thing: ThingId| {
        (model.things[thing].facts.iter())
            .find(|fact| fact.key == key)
            .map(|fact| fact.value.as_str())
    };
    let none = no_value_lane(key, drawn.filter_map(stated));
    move |thing| stated(thing).map_or_else(|| none.clone(), str::to_owned)
}

/// The picture of the first story of `model` in lanes: a lane for each value
/// of the fact `key`, from top to bottom in the order that the story first
/// meets it, and a box for each step, in the rank of the step (SPIKE-186).
///
/// Rank 0 holds the source of the first step. Step `k`, from 1, runs from
/// the latest box of its source to a new box of its target in rank `k`; a
/// source with no box yet gets one in rank `k - 1`. So every step runs to
/// the right, and a thing that the story reaches three times has three
/// boxes. Each label starts with the number of its step.
fn lanes(model: &Model, key: &str, style: Style) -> Scene {
    let mut model = model.clone();
    let Some(story) = model.stories.first_mut() else {
        return scene::build(&model, &Placement::default(), style);
    };
    number_labels(story);
    let model = &model;
    let steps = &model.stories[0].steps;
    // Each box: its thing, and the index of the step that reaches it, or
    // `None` for the box of a source that no earlier step reached.
    let mut boxes: Vec<(ThingId, Option<usize>, usize)> = Vec::new();
    let mut links = Vec::with_capacity(steps.len());
    let mut latest: Vec<Option<usize>> = vec![None; model.things.len()];
    for (k, step) in steps.iter().enumerate() {
        let link = &model.links[step.link];
        let from = latest[link.from].unwrap_or_else(|| {
            boxes.push((link.from, None, k));
            boxes.len() - 1
        });
        latest[link.from] = Some(from);
        boxes.push((link.to, Some(k), k + 1));
        latest[link.to] = Some(boxes.len() - 1);
        links.push((End::Node(from), End::Node(boxes.len() - 1)));
    }
    let value = lane_of(model, key, boxes.iter().map(|&(thing, _, _)| thing));
    let mut values: Vec<String> = Vec::new();
    for &(thing, _, _) in &boxes {
        let value = value(thing);
        if !values.contains(&value) {
            values.push(value);
        }
    }
    let unit = Unit::Px(style);
    let graph = Graph {
        nodes: boxes
            .iter()
            .map(|&(thing, _, _)| Node {
                width: unit.measure(&model.things[thing].name).width + 2.0 * NAME_PAD,
                height: BOX_HEIGHT,
                group: values.iter().position(|v| *v == value(thing)),
            })
            .collect(),
        groups: values
            .iter()
            .map(|value| Group {
                parent: None,
                width: unit.measure(value).width,
            })
            .collect(),
        links,
        labels: steps
            .iter()
            .map(|step| step.label.as_deref().map(|text| unit.measure(text)))
            .collect(),
        pin: Some(layout::Pin {
            ranks: boxes.iter().map(|&(_, _, rank)| rank).collect(),
        }),
    };
    let picture = layout::layout(&graph, &layout::Options::PIXELS, None);
    let placement = Placement {
        story: Some(0),
        steps: picture
            .paths
            .iter()
            .zip(&picture.labels)
            .map(|(points, &label)| Routed {
                points: points.clone(),
                label,
                reply: false,
            })
            .collect(),
        // Every value names the lane of a box, so every lane has a box.
        lanes: values
            .iter()
            .zip(&picture.groups)
            .filter_map(|(owner, rect)| {
                Some(Band {
                    owner: owner.clone(),
                    rect: (*rect)?,
                })
            })
            .collect(),
        occurrences: boxes
            .iter()
            .zip(&picture.nodes)
            .map(|(&(thing, step, _), &rect)| Occurrence { thing, step, rect })
            .collect(),
        ..Placement::default()
    };
    scene::build(model, &placement, style)
}

impl fmt::Display for Channel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Inside => "inside",
            Self::Colour => "colour",
            Self::Radius => "radius",
            Self::Thing => "thing",
            Self::Size => "size",
            Self::Thickness => "thickness",
            Self::Mark => "mark",
            Self::Area => "area",
        })
    }
}

impl fmt::Display for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Depth => "depth",
            Self::Group => "group",
            Self::Fact(key) => key,
            Self::Thing => "thing",
            Self::Step => "step",
            Self::Closeness => "closeness",
            Self::Hops => "hops from focus",
            Self::Owned => "things owned",
            Self::Crossing => "crossing links",
            Self::To => "to",
            Self::From => "from",
            Self::Link => "link",
        })
    }
}

impl fmt::Display for Dial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.channel, self.field)
    }
}

impl fmt::Display for Solver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Layered => "layered",
            Self::Sequence => "sequence",
            Self::Radial => "radial",
            Self::Grid => "grid",
            Self::Nested => "nested",
            Self::Storyline => "storyline",
        })
    }
}

impl fmt::Display for Need {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Links => "links",
            Self::Story => "story",
            Self::Focus => "focus",
            Self::Owner => "owner",
            Self::Size => "size",
        })
    }
}

/// The lenses as a Markdown table, as `docs/lenses.md` holds it.
#[must_use]
pub fn reference_markdown() -> String {
    let header = "| Lens | Question | Dials | Needs | Solver |\n| --- | --- | --- | --- | --- |\n";
    let rows = DRAWN.iter().map(|lens| {
        let dials: Vec<String> = lens.dials.iter().map(|d| format!("`{d}`")).collect();
        let needs: Vec<String> = lens.needs.iter().map(ToString::to_string).collect();
        format!(
            "| `{}` | {} | {} | {} | {} |\n",
            lens.name,
            lens.question,
            dials.join(", "),
            needs.join(", "),
            lens.solver
        )
    });
    std::iter::once(header.to_owned()).chain(rows).collect()
}
