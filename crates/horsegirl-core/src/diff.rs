//! One picture of what changed between two versions of a file.
//!
//! The picture draws the union of the two versions: what the later one
//! states, and what only the earlier one stated. A thing is the same in both
//! when its name is, and a link when the names of its two ends are.

use std::collections::{BTreeMap, BTreeSet};

use crate::lens;
use crate::model::{Link, Model, Step, Story, Thing, ThingId};
use crate::scene::{Role, Scene};

/// Whether only one of the two versions states a shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Only the later version states it.
    Added,
    /// Only the earlier version states it.
    Removed,
}

impl Change {
    /// The change as one lower-case word, as the class of a shape writes it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Removed => "removed",
        }
    }
}

/// The names of things and links, each in the order of the union.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Named {
    pub things: Vec<String>,
    /// The two ends of each link.
    pub links: Vec<(String, String)>,
}

impl Named {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.things.is_empty() && self.links.is_empty()
    }
}

/// What differs between the two versions, read from the files. So it holds a
/// change that the lens does not draw, such as one inside a folded group.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub added: Named,
    pub removed: Named,
    /// What both versions state in a different way: a thing with other facts
    /// or in another group, and a link with another label, facts or `?`.
    pub changed: Named,
    /// The name of each story whose steps differ.
    pub stories: Vec<String>,
}

impl Changes {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.added.is_empty()
            && self.removed.is_empty()
            && self.changed.is_empty()
            && self.stories.is_empty()
    }
}

/// The union of two versions, and where each part of it comes from.
pub struct Union {
    pub model: Model,
    things: Vec<Option<Change>>,
    links: Vec<Option<Change>>,
    /// The change of each step, by the name of its story and its number.
    steps: BTreeMap<(String, usize), Option<Change>>,
    pub changes: Changes,
}

/// The union of `before` and `after`. A thing or a link of both has the
/// facts, the group and the labels that `after` states, and so do the `show`
/// lines. The things of `before` come first, in their order.
#[must_use]
pub fn union(before: &Model, after: &Model) -> Union {
    let mut ids: BTreeMap<&str, ThingId> = BTreeMap::new();
    for thing in before.things.iter().chain(&after.things) {
        let next = ids.len();
        ids.entry(&thing.name).or_insert(next);
    }
    let count = ids.len();
    let of = |model: &Model| -> Vec<ThingId> {
        let id = |thing: &Thing| ids[thing.name.as_str()];
        model.things.iter().map(id).collect()
    };
    let (was, now) = (of(before), of(after));
    let mut things: Vec<Option<Thing>> = vec![None; count];
    let mut thing_changes = vec![None; count];
    // `after` last, so that what it states stays.
    for (model, ids) in [(before, &was), (after, &now)] {
        for (thing, &id) in model.things.iter().zip(ids) {
            things[id] = Some(Thing {
                parent: thing.parent.map(|parent| ids[parent]),
                ..thing.clone()
            });
        }
    }
    for (ids, others, change) in [(&was, &now, Change::Removed), (&now, &was, Change::Added)] {
        for &id in ids {
            if !others.contains(&id) {
                thing_changes[id] = Some(change);
            }
        }
    }

    let moved = |link: &Link, ids: &[ThingId]| Link {
        from: ids[link.from],
        to: ids[link.to],
        ..link.clone()
    };
    let mut links: Vec<Link> = before.links.iter().map(|l| moved(l, &was)).collect();
    let mut link_changes = vec![Some(Change::Removed); links.len()];
    let mut restated = Named::default();
    let mut link_of = Vec::with_capacity(after.links.len());
    for link in &after.links {
        let link = moved(link, &now);
        let same = |l: &Link| (l.from, l.to) == (link.from, link.to);
        if let Some(at) = links.iter().position(same) {
            let old = &links[at];
            if (&old.labels, old.guess, &old.facts) != (&link.labels, link.guess, &link.facts) {
                let name = |id: ThingId| things[id].as_ref().map(|t| t.name.clone());
                restated.links.extend(name(link.from).zip(name(link.to)));
            }
            link_changes[at] = None;
            links[at] = link;
            link_of.push(at);
        } else {
            link_of.push(links.len());
            links.push(link);
            link_changes.push(Some(Change::Added));
        }
    }
    let things: Vec<Thing> = things.into_iter().flatten().collect();

    let parent = |model: &Model, thing: &Thing| thing.parent.map(|p| model.things[p].name.clone());
    for old in &before.things {
        let new = after.things.iter().find(|new| new.name == old.name);
        if new
            .is_some_and(|new| old.facts != new.facts || parent(before, old) != parent(after, new))
        {
            restated.things.push(old.name.clone());
        }
    }
    let (stories, steps, differ) = stories(before, after, &link_of);
    let ends = |link: &Link| (things[link.from].name.clone(), things[link.to].name.clone());
    let named = |change: Change| Named {
        things: (things.iter().zip(&thing_changes))
            .filter(|&(_, &of)| of == Some(change))
            .map(|(thing, _)| thing.name.clone())
            .collect(),
        links: (links.iter().zip(&link_changes))
            .filter(|&(_, &of)| of == Some(change))
            .map(|(link, _)| ends(link))
            .collect(),
    };
    let changes = Changes {
        added: named(Change::Added),
        removed: named(Change::Removed),
        changed: restated,
        stories: differ,
    };
    Union {
        model: Model {
            things,
            links,
            stories,
            shows: after.shows.clone(),
            ..Model::default()
        },
        things: thing_changes,
        links: link_changes,
        steps,
        changes,
    }
}

type Steps = BTreeMap<(String, usize), Option<Change>>;

/// The stories of the union, the change of each of their steps, and the
/// names of the stories that differ. The stories of `after` come first,
/// because a lens draws the first story. A story of both has the steps of
/// both, in order. `link_of` gives the link of the union for each of `after`;
/// a link of `before` keeps its index.
fn stories(before: &Model, after: &Model, link_of: &[usize]) -> (Vec<Story>, Steps, Vec<String>) {
    let none = Story {
        name: String::new(),
        span: 0..0,
        steps: Vec::new(),
    };
    let gone =
        (before.stories.iter()).filter(|old| after.stories.iter().all(|s| s.name != old.name));
    let mut stories = Vec::new();
    let mut changes = Steps::new();
    let mut differ = Vec::new();
    for story in after.stories.iter().chain(gone) {
        let find = |model: &Model| model.stories.iter().find(|s| s.name == story.name).cloned();
        let old = find(before).unwrap_or_else(|| none.clone()).steps;
        let mut new = find(after).unwrap_or_else(|| none.clone()).steps;
        for step in &mut new {
            step.link = link_of[step.link];
        }
        let merged = merge(old, new);
        if merged.iter().any(|(_, change)| change.is_some()) {
            differ.push(story.name.clone());
        }
        let mut steps = Vec::with_capacity(merged.len());
        for (index, (step, change)) in merged.into_iter().enumerate() {
            let number = index + 1;
            changes.insert((story.name.clone(), number), change);
            steps.push(Step { number, ..step });
        }
        stories.push(Story {
            steps,
            ..story.clone()
        });
    }
    (stories, changes, differ)
}

/// The steps of both lists in order: a longest common run of steps, with the
/// steps of one list only between them. A step is the same when its link and
/// its label are. A removed step comes before an added one at the same place.
fn merge(old: Vec<Step>, new: Vec<Step>) -> Vec<(Step, Option<Change>)> {
    let same = |a: &Step, b: &Step| (a.link, &a.label) == (b.link, &b.label);
    // `longest[i][j]`: the common steps of `old[i..]` and `new[j..]`.
    let mut longest = vec![vec![0_usize; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            longest[i][j] = if same(&old[i], &new[j]) {
                longest[i + 1][j + 1] + 1
            } else {
                longest[i + 1][j].max(longest[i][j + 1])
            };
        }
    }
    let mut merged = Vec::new();
    let (mut i, mut j) = (0, 0);
    let (olds, news) = (old.len(), new.len());
    let (mut old, mut new) = (old.into_iter().peekable(), new.into_iter().peekable());
    while i < olds || j < news {
        let both = matches!((old.peek(), new.peek()), (Some(a), Some(b)) if same(a, b));
        if both {
            old.next();
            merged.extend(new.next().map(|step| (step, None)));
            (i, j) = (i + 1, j + 1);
        } else if j == news || (i < olds && longest[i + 1][j] >= longest[i][j + 1]) {
            merged.extend(old.next().map(|step| (step, Some(Change::Removed))));
            i += 1;
        } else {
            merged.extend(new.next().map(|step| (step, Some(Change::Added))));
            j += 1;
        }
    }
    merged
}

/// The change of the whole, when each of its parts has the same.
fn common(parts: &[Option<Change>]) -> Option<Change> {
    let first = *parts.first()?;
    parts.iter().all(|part| *part == first).then_some(first)?
}

impl Union {
    /// Marks each shape of `scene`, a picture of the union, with its change.
    ///
    /// A line can stand for several links, from or to a folded group or a box
    /// of the seams lens. It has a change only when all of those have the
    /// same, and so has the box of a seams picture for its things.
    pub(crate) fn mark(&self, scene: &mut Scene) {
        // The name of the shape that stands for each thing, if any.
        let stands = match &scene.by {
            Some(key) => self.boxes(key),
            None => self.stand_ins(scene),
        };
        let mut things: BTreeMap<&str, Vec<Option<Change>>> = BTreeMap::new();
        for ((thing, &change), stand) in (self.model.things.iter().zip(&self.things)).zip(&stands) {
            // A folded group has a change of its own, not that of its parts.
            if let Some(name) = stand
                && (scene.by.is_some() || *name == thing.name)
            {
                things.entry(name).or_default().push(change);
            }
        }
        let mut links: BTreeMap<(&str, &str), Vec<Option<Change>>> = BTreeMap::new();
        for (link, &change) in self.model.links.iter().zip(&self.links) {
            if let (Some(from), Some(to)) = (&stands[link.from], &stands[link.to]) {
                links.entry((from, to)).or_default().push(change);
            }
        }
        let story = scene.story.clone().unwrap_or_default();
        for shape in &mut scene.shapes {
            let step = (shape.step)
                .and_then(|step| self.steps.get(&(story.clone(), step.number)).copied());
            shape.change = match shape.of.as_slice() {
                // A lane is named by an owner, which can be the name of a
                // thing too.
                _ if shape.role == Role::Lane => None,
                [name] => {
                    let thing = things.get(name.as_str()).and_then(|parts| common(parts));
                    thing.or(step.flatten())
                }
                [from, to] => step.unwrap_or_else(|| {
                    let parts = links.get(&(from.as_str(), to.as_str()));
                    parts.and_then(|parts| common(parts))
                }),
                _ => None,
            };
        }
    }

    /// The name of each thing, or of the group around it that the picture
    /// folds into one box.
    fn stand_ins(&self, scene: &Scene) -> Vec<Option<String>> {
        let roles = [Role::Thing, Role::Group, Role::Lifeline, Role::Label];
        let drawn: BTreeSet<&str> = (scene.shapes.iter())
            .filter(|shape| roles.contains(&shape.role) && shape.of.len() == 1)
            .map(|shape| shape.of[0].as_str())
            .collect();
        let things = &self.model.things;
        (0..things.len())
            .map(|thing| {
                std::iter::successors(Some(thing), |&at| things[at].parent)
                    .map(|at| &things[at].name)
                    .find(|name| drawn.contains(name.as_str()))
                    .cloned()
            })
            .collect()
    }

    /// The name of the box that holds each thing in the seams picture by the
    /// fact `key`.
    fn boxes(&self, key: &str) -> Vec<Option<String>> {
        let values = lens::own_values(&self.model, key);
        let none = lens::no_value_lane(key, values.iter().flatten().copied());
        (values.iter().zip(lens::seams_drawn(&self.model)))
            .map(|(value, drawn)| drawn.then(|| value.unwrap_or(&none).to_owned()))
            .collect()
    }
}
