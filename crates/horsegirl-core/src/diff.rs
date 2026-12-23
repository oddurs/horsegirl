//! One picture of what changed between two versions of a file.
//!
//! The picture draws the union of the two versions: what the later one
//! states, and what only the earlier one stated. A thing is the same in both
//! when its name is, and a link when the names of its two ends are.

use std::collections::{BTreeMap, BTreeSet};

use crate::lens::{self, Lens};
use crate::model::{Fact, Link, Model, Rule, Step, Story, Thing, ThingId};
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
    /// The change of each thing that only one version states, by its name.
    things: BTreeMap<String, Change>,
    /// The same for each link, by the names of its two ends.
    links: BTreeMap<(String, String), Change>,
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
            if old.guess != link.guess
                || sorted(&old.labels) != sorted(&link.labels)
                || facts(&old.facts) != facts(&link.facts)
            {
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
    let rules = rules_of(after, &now);

    restated.things = restated_things(before, after);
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
    let changed_things = (things.iter().zip(&thing_changes))
        .filter_map(|(thing, &change)| Some((thing.name.clone(), change?)))
        .collect();
    let changed_links = (links.iter().zip(&link_changes))
        .filter_map(|(link, &change)| Some((ends(link), change?)))
        .collect();
    Union {
        model: Model {
            things,
            links,
            stories,
            rules,
            shows: after.shows.clone(),
            ..Model::default()
        },
        things: changed_things,
        links: changed_links,
        steps,
        changes,
    }
}

/// The rules of `after` alone, with the ids of the union: a matrix shows
/// them, and they hold now.
fn rules_of(after: &Model, ids: &[ThingId]) -> Vec<Rule> {
    (after.rules.iter())
        .map(|rule| Rule {
            from: ids[rule.from],
            to: ids[rule.to],
            ..rule.clone()
        })
        .collect()
}

/// The things of both versions with other facts or in another group.
fn restated_things(before: &Model, after: &Model) -> Vec<String> {
    let parent = |model: &Model, thing: &Thing| thing.parent.map(|p| model.things[p].name.clone());
    let mut restated = Vec::new();
    for old in &before.things {
        let new = after.find(&old.name).map(|id| &after.things[id]);
        if new.is_some_and(|new| {
            facts(&old.facts) != facts(&new.facts) || parent(before, old) != parent(after, new)
        }) {
            restated.push(old.name.clone());
        }
    }
    restated
}

/// The labels in one order, because a file can state them in any.
fn sorted(labels: &[String]) -> BTreeSet<&str> {
    labels.iter().map(String::as_str).collect()
}

/// The facts in one order, because a file can state them in any.
fn facts(facts: &[Fact]) -> BTreeMap<&str, &str> {
    (facts.iter())
        .map(|fact| (fact.key.as_str(), fact.value.as_str()))
        .collect()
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
    /// The groups that the picture of `shown` folds, which is what a `show`
    /// line selects of the union: those at the last level of `at depth`, and
    /// those that `was`, the earlier picture, folds to keep its budget. A
    /// group with a change inside it stays open, so that the picture shows
    /// the change. The budget folds no other group, because the boxes of the
    /// earlier picture stay.
    pub(crate) fn folds(
        &self,
        shown: &Model,
        was: &Model,
        lens: &Lens,
        depth: Option<usize>,
    ) -> Vec<ThingId> {
        let mut changed: BTreeSet<ThingId> = BTreeSet::new();
        for (id, thing) in shown.things.iter().enumerate() {
            if self.thing(&thing.name).is_some() {
                changed.insert(id);
            }
        }
        for link in &shown.links {
            if self.link(shown, link).is_some() {
                changed.extend([link.from, link.to]);
            }
        }
        let mut open: BTreeSet<ThingId> = BTreeSet::new();
        for id in changed {
            open.extend(std::iter::successors(shown.things[id].parent, |&at| {
                shown.things[at].parent
            }));
        }
        let mut folded = lens::folds(shown, lens, depth).depth;
        let earlier = lens::folds(was, lens, depth).budget;
        let groups = shown.groups();
        for (group, _) in earlier {
            let group = shown.find(&was.things[group].name);
            folded.extend(group.filter(|id| groups.contains(id) && !open.contains(id)));
        }
        folded
    }

    /// The union as a weight picture by `key` sizes it. A group of the
    /// earlier version that holds nothing now, and states a number, is one
    /// box of that number: what it held goes to the top with no number, so the
    /// picture leaves it out and only the list of what was removed names it.
    pub(crate) fn weighed(&self, key: &str) -> Model {
        let mut model = self.model.clone();
        let above = |at: ThingId| {
            std::iter::successors(self.model.things[at].parent, |&p| {
                self.model.things[p].parent
            })
        };
        let removed =
            |at: ThingId| self.thing(&self.model.things[at].name) == Some(Change::Removed);
        // Whether each thing holds a thing that is there now.
        let mut holds_now = vec![false; model.things.len()];
        for id in (0..model.things.len()).filter(|&id| !removed(id)) {
            for at in above(id) {
                holds_now[at] = true;
            }
        }
        let now: Vec<bool> = (0..model.things.len())
            .map(|id| {
                let number = lens::weight::stated(&self.model, id, key);
                !removed(id)
                    && !holds_now[id]
                    && number
                        .and_then(lens::weight::amount)
                        .is_some_and(|n| n > 0.0)
            })
            .collect();
        for (id, thing) in model.things.iter_mut().enumerate() {
            if above(id).any(|at| now[at]) {
                thing.parent = None;
                thing.facts.retain(|fact| fact.key != key);
            }
        }
        model
    }

    /// `shown` with no number `key` on a removed thing that `folded` hides in
    /// a group that is there now: the box of such a group states what it holds
    /// now. A removed group keeps the sum of what it held.
    pub(crate) fn sized(&self, mut shown: Model, folded: &[ThingId], key: &str) -> Model {
        let removed = |model: &Model, at: ThingId| {
            self.thing(&model.things[at].name) == Some(Change::Removed)
        };
        let hidden: Vec<bool> = (0..shown.things.len())
            .map(|id| {
                let above = |&at: &ThingId| shown.things[at].parent;
                // The outermost folded group is the box that is drawn.
                let drawn = std::iter::successors(above(&id), above)
                    .filter(|at| folded.contains(at))
                    .last();
                removed(&shown, id) && drawn.is_some_and(|at| !removed(&shown, at))
            })
            .collect();
        for (thing, hidden) in shown.things.iter_mut().zip(hidden) {
            if hidden {
                thing.facts.retain(|fact| fact.key != key);
            }
        }
        shown
    }

    fn thing(&self, name: &str) -> Option<Change> {
        self.things.get(name).copied()
    }

    /// The change of a link of `model`, which holds things of the union.
    fn link(&self, model: &Model, link: &Link) -> Option<Change> {
        let name = |thing: ThingId| model.things[thing].name.clone();
        self.links.get(&(name(link.from), name(link.to))).copied()
    }

    /// Marks each shape of `scene`, the picture of `shown`, with its change.
    ///
    /// A line can stand for several links, from or to a folded group or a box
    /// of the seams lens. It has a change only when all of those have the
    /// same, and so has the box of a seams picture for its things.
    pub(crate) fn mark(&self, scene: &mut Scene, shown: &Model) {
        // The name of the shape that stands for each thing, if any.
        let stands = match &scene.by {
            Some(key) => boxes(shown, key),
            None => stand_ins(shown, scene),
        };
        let mut things: BTreeMap<&str, Vec<Option<Change>>> = BTreeMap::new();
        for (thing, stand) in shown.things.iter().zip(&stands) {
            // A folded group has a change of its own, not that of its parts.
            if let Some(name) = stand
                && (scene.by.is_some() || *name == thing.name)
            {
                let change = self.thing(&thing.name);
                things.entry(name).or_default().push(change);
            }
        }
        let mut links: BTreeMap<(&str, &str), Vec<Option<Change>>> = BTreeMap::new();
        for link in &shown.links {
            if let (Some(from), Some(to)) = (&stands[link.from], &stands[link.to]) {
                // A link inside one box is not drawn, but a link from a thing
                // to itself is.
                if from != to || link.from == link.to {
                    let change = self.link(shown, link);
                    links.entry((from, to)).or_default().push(change);
                }
            }
        }
        let story = scene.story.clone().unwrap_or_default();
        // A lane has the name of an owner, which can be the name of a thing
        // too. The scene has the label of each lane before those of things.
        let mut lanes: BTreeSet<Vec<String>> = (scene.shapes.iter())
            .filter(|shape| shape.role == Role::Lane)
            .map(|shape| shape.of.clone())
            .collect();
        for shape in &mut scene.shapes {
            let step = (shape.step)
                .and_then(|step| self.steps.get(&(story.clone(), step.number)).copied());
            let of_lane =
                shape.role == Role::Lane || shape.role == Role::Label && lanes.remove(&shape.of);
            shape.change = match shape.of.as_slice() {
                _ if of_lane => None,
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
}

/// The name of each thing, or of the group around it that the picture
/// folds into one box.
fn stand_ins(model: &Model, scene: &Scene) -> Vec<Option<String>> {
    let roles = [Role::Thing, Role::Group, Role::Lifeline, Role::Label];
    let drawn: BTreeSet<&str> = (scene.shapes.iter())
        .filter(|shape| roles.contains(&shape.role) && shape.of.len() == 1)
        .map(|shape| shape.of[0].as_str())
        .collect();
    let things = &model.things;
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
fn boxes(model: &Model, key: &str) -> Vec<Option<String>> {
    let values = lens::own_values(model, key);
    let none = lens::no_value_lane(key, values.iter().flatten().copied());
    (values.iter().zip(lens::seams_drawn(model)))
        .map(|(value, drawn)| drawn.then(|| value.unwrap_or(&none).to_owned()))
        .collect()
}
