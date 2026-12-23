//! The named seed: what an earlier picture says about each entry of a model,
//! keyed by name so that it survives an edit that changes graph indices.

use std::collections::BTreeMap;

use crate::layout;
use crate::layout::storyline::Order;
use crate::model::{Model, ThingId};
use crate::scene::Unit;

use super::{Bound, Lens};

/// The unit of a [`NamedSeed`]: pixels or character cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedUnit {
    Px,
    Cells,
}

impl SeedUnit {
    /// The unit as one lower-case word, as the SVG seed writes it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Px => "px",
            Self::Cells => "cells",
        }
    }
}

impl From<Unit> for SeedUnit {
    fn from(unit: Unit) -> Self {
        match unit {
            Unit::Px(_) => Self::Px,
            Unit::Cell => Self::Cells,
        }
    }
}

/// The key of a link in a [`NamedSeed`]: the names of its two ends, and its
/// 1-based place among the links with those two names.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LinkKey {
    pub from: String,
    pub to: String,
    pub place: usize,
}

/// The key of a step of a story in a [`NamedSeed`]: the names of its two
/// ends, its label as the file writes it, and its 1-based place among the
/// steps with those three. A step added or removed moves the place only of a
/// step that is the same in all three.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StepKey {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub place: usize,
}

/// What an earlier picture says about one link.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LinkSeed {
    /// The rank and the centre along the rank of each bend, from the start of
    /// the link to its end.
    pub bends: Vec<(usize, f64)>,
    /// The centre along the rank of the port at each end that is a group: the
    /// start of the link, then its end. An end at a node has `None`.
    pub ports: [Option<f64>; 2],
    /// On cells, the extra room along the rank of the label of the link.
    pub room: f64,
}

/// What an earlier picture says about each entry of a model, keyed by name.
///
/// A thing that is a node is keyed by its name, a group by its name, and a
/// link by the names of its two ends and its 1-based place among the links
/// with those two names. A seed of another lens or unit is not used.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedSeed {
    /// The name of the lens that drew the earlier picture, such as `"flow"`.
    pub lens: String,
    /// The unit of the earlier picture, px or cells.
    pub unit: SeedUnit,
    /// The rank and the centre along the rank of each node, keyed by its name.
    pub nodes: BTreeMap<String, (usize, f64)>,
    /// The top and the bottom edge along the rank of each group, keyed by its
    /// name.
    pub groups: BTreeMap<String, (f64, f64)>,
    /// The bends, ports and label room of each link.
    pub links: BTreeMap<LinkKey, LinkSeed>,
    /// The layout keeps this picture, as [`layout::Seed::keep`] says.
    pub keep: bool,
    /// See [`layout::Seed::no_ports`].
    pub no_ports: bool,
    /// The order of the lines of a storyline in the slot of each step, from
    /// top to bottom, as names. In step order, and not a map, which adds
    /// kilobytes to the WebAssembly package for a key of this type.
    pub slots: Vec<(StepKey, Vec<String>)>,
    /// See [`layout::Seed::no_heads_apart`].
    pub no_heads_apart: bool,
}

impl NamedSeed {
    /// Keys `seed`, a [`layout::Seed`] in the indices of `bound`, by the names
    /// of `model`.
    #[must_use]
    pub fn from_seed(
        model: &Model,
        bound: &Bound,
        lens: &Lens,
        unit: Unit,
        seed: &layout::Seed,
    ) -> Self {
        let mut nodes = BTreeMap::new();
        for (&thing, &entry) in bound.nodes.iter().zip(&seed.nodes) {
            if let Some(entry) = entry {
                nodes.insert(model.things[thing].name.clone(), entry);
            }
        }
        let mut groups = BTreeMap::new();
        for (&thing, &entry) in bound.groups.iter().zip(&seed.groups) {
            if let Some(entry) = entry {
                groups.insert(model.things[thing].name.clone(), entry);
            }
        }
        let mut links = BTreeMap::new();
        for (i, key) in link_keys(model, bound).into_iter().enumerate() {
            let Some(Some(bends)) = seed.bends.get(i) else {
                continue;
            };
            let ports = seed.ports.get(i).copied().unwrap_or([None, None]);
            let room = seed.rooms.get(i).copied().unwrap_or(0.0);
            links.insert(
                key,
                LinkSeed {
                    bends: bends.clone(),
                    ports,
                    room,
                },
            );
        }
        Self {
            lens: lens.name.to_owned(),
            unit: SeedUnit::from(unit),
            nodes,
            groups,
            links,
            keep: false,
            no_ports: seed.no_ports,
            slots: Vec::new(),
            no_heads_apart: seed.no_heads_apart,
        }
    }

    /// The seed of a storyline of `model` whose steps have the keys `keys`,
    /// whose lines are `things` and whose slots have the orders `orders`.
    pub(super) fn from_orders(
        model: &Model,
        lens: &Lens,
        unit: Unit,
        keys: Vec<StepKey>,
        things: &[ThingId],
        orders: &[Order],
    ) -> Self {
        let name = |&line: &usize| model.things[things[line]].name.clone();
        let slots = keys
            .into_iter()
            .zip(orders)
            .map(|(key, order)| (key, order.iter().map(name).collect()))
            .collect();
        Self {
            lens: lens.name.to_owned(),
            unit: SeedUnit::from(unit),
            nodes: BTreeMap::new(),
            groups: BTreeMap::new(),
            links: BTreeMap::new(),
            slots,
            no_heads_apart: false,
            keep: false,
            no_ports: false,
        }
    }

    /// The earlier order of each step with a key of `keys`, in the
    /// line numbers of `things`, as [`layout::storyline::order_from`] takes
    /// it. A name that is no line any more is left out. Returns `None` when
    /// this seed is for another lens or another unit.
    pub(super) fn orders(
        &self,
        model: &Model,
        lens: &Lens,
        unit: Unit,
        keys: &[StepKey],
        things: &[ThingId],
    ) -> Option<Vec<Option<Order>>> {
        if self.lens != lens.name || self.unit != SeedUnit::from(unit) {
            return None;
        }
        let line = |name: &String| {
            things
                .iter()
                .position(|&thing| &model.things[thing].name == name)
        };
        let earlier = keys
            .iter()
            .map(|key| {
                let (_, names) = self.slots.iter().find(|(kept, _)| kept == key)?;
                Some(names.iter().filter_map(line).collect())
            })
            .collect();
        Some(earlier)
    }

    /// Maps this seed onto `bound`, in the indices of its graph. Returns
    /// `None` when this seed is for another lens or another unit.
    ///
    /// An entry of `bound` with no earlier entry of the same name and the same
    /// kind gets `None`. [`layout::Seed::complete`] is set when no name of the
    /// graph is new and no name of this seed is gone.
    #[must_use]
    pub fn map(
        &self,
        model: &Model,
        bound: &Bound,
        lens: &Lens,
        unit: Unit,
    ) -> Option<layout::Seed> {
        if self.lens != lens.name || self.unit != SeedUnit::from(unit) {
            return None;
        }
        let nodes: Vec<Option<(usize, f64)>> = bound
            .nodes
            .iter()
            .map(|&thing| self.nodes.get(&model.things[thing].name).copied())
            .collect();
        let groups: Vec<Option<(f64, f64)>> = bound
            .groups
            .iter()
            .map(|&thing| self.groups.get(&model.things[thing].name).copied())
            .collect();
        let keys = link_keys(model, bound);
        let mut bends = Vec::with_capacity(keys.len());
        let mut ports = Vec::with_capacity(keys.len());
        let mut rooms = if self.unit == SeedUnit::Cells {
            Vec::with_capacity(keys.len())
        } else {
            Vec::new()
        };
        let mut all_links = true;
        for key in &keys {
            if let Some(entry) = self.links.get(key) {
                bends.push(Some(entry.bends.clone()));
                ports.push(entry.ports);
                if self.unit == SeedUnit::Cells {
                    rooms.push(entry.room);
                }
            } else {
                all_links = false;
                bends.push(None);
                ports.push([None, None]);
                if self.unit == SeedUnit::Cells {
                    rooms.push(0.0);
                }
            }
        }
        let complete = nodes.iter().all(Option::is_some)
            && nodes.len() == self.nodes.len()
            && groups.iter().all(Option::is_some)
            && groups.len() == self.groups.len()
            && all_links
            && keys.len() == self.links.len();
        Some(layout::Seed {
            nodes,
            bends,
            ports,
            groups,
            rooms,
            no_ports: self.no_ports,
            no_heads_apart: self.no_heads_apart,
            complete,
            keep: self.keep,
        })
    }
}

/// The [`LinkKey`] of each link in `bound`, in the order of `bound.links`.
pub(crate) fn link_keys(model: &Model, bound: &Bound) -> Vec<LinkKey> {
    let mut seen: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    bound
        .links
        .iter()
        .map(|&id| {
            let link = &model.links[id];
            let from = model.things[link.from].name.as_str();
            let to = model.things[link.to].name.as_str();
            let place = seen.entry((from, to)).or_insert(0);
            *place += 1;
            LinkKey {
                from: from.to_owned(),
                to: to.to_owned(),
                place: *place,
            }
        })
        .collect()
}

/// The [`StepKey`] of each step of the first story of `model`, in step order.
/// Take them before the lens numbers the labels: a number changes when a step
/// is added before it.
pub(super) fn step_keys(model: &Model) -> Vec<StepKey> {
    let mut keys: Vec<StepKey> = Vec::new();
    for step in model.stories.first().iter().flat_map(|story| &story.steps) {
        let link = &model.links[step.link];
        let mut key = StepKey {
            from: model.things[link.from].name.clone(),
            to: model.things[link.to].name.clone(),
            label: step.label.clone(),
            place: 1,
        };
        let same = |k: &&StepKey| (&k.from, &k.to, &k.label) == (&key.from, &key.to, &key.label);
        key.place += keys.iter().filter(same).count();
        keys.push(key);
    }
    keys
}
