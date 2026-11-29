//! The read-back: a picture as text, for an agent that cannot see it.
//!
//! [`describe`] reads a scene, as a backend does, so it states what the lens
//! drew and not what the file says. A link that the lens leaves out is not in
//! the text. The SVG backend writes the same text into the `desc` of the
//! document, so a picture carries its own read-back.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::format;
use crate::overlap;
use crate::scene::{Role, Scene, number};

/// A picture, counted and read back.
#[derive(Clone, Debug, PartialEq)]
pub struct Description {
    /// The things that hold nothing, the groups and the links that the
    /// picture draws.
    pub things: usize,
    pub groups: usize,
    pub links: usize,
    /// The names along the longest chain of links, from its start to its end.
    /// Empty when the picture has no link.
    pub deepest: Vec<String>,
    /// The thing with the most links, and how many it has.
    pub busiest: Option<(String, usize)>,
    /// Each link whose two ends have different `owner` values.
    pub handoffs: Vec<Handoff>,
    /// The size of the picture in pixels, without the margin of a backend.
    pub width: f64,
    pub height: f64,
    /// How many collisions [`overlap::overlaps`] finds.
    pub overlaps: usize,
    /// How many points two links cross at, from [`overlap::crossings`].
    pub crossings: usize,
}

/// A link from a thing of one owner to a thing of another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handoff {
    pub from: String,
    pub to: String,
    pub from_owner: String,
    pub to_owner: String,
}

/// Reads `scene` back.
///
/// The deepest path is the longest chain of links with no thing on it twice.
/// A link that closes a loop with the links before it is left out of the
/// chains, as the flow lens turns it. Of two chains of one length, the first
/// in the sort order of their names wins. The busiest thing has the most
/// links, and a tie goes to the first name in sort order.
#[must_use]
pub fn describe(scene: &Scene) -> Description {
    let count = |role: Role| scene.shapes.iter().filter(|s| s.role == role).count();
    let links: Vec<(&str, &str)> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Link)
        .filter_map(|s| match s.of.as_slice() {
            [from, to] => Some((from.as_str(), to.as_str())),
            _ => None,
        })
        .collect();
    let owner = |name: &str| {
        let shape = scene
            .shapes
            .iter()
            .find(|s| matches!(s.role, Role::Thing | Role::Group) && s.of == [name]);
        let facts = shape.into_iter().flat_map(|s| &s.facts);
        facts
            .filter(|fact| fact.key == "owner")
            .map(|fact| fact.value.clone())
            .next()
    };
    let handoffs = links
        .iter()
        .filter_map(|&(from, to)| match (owner(from), owner(to)) {
            (Some(from_owner), Some(to_owner)) if from_owner != to_owner => Some(Handoff {
                from: from.to_owned(),
                to: to.to_owned(),
                from_owner,
                to_owner,
            }),
            _ => None,
        })
        .collect();
    Description {
        things: count(Role::Thing),
        groups: count(Role::Group),
        links: count(Role::Link),
        deepest: deepest(&links).into_iter().map(str::to_owned).collect(),
        busiest: busiest(&links).map(|(name, n)| (name.to_owned(), n)),
        handoffs,
        width: scene.width,
        height: scene.height,
        overlaps: overlap::overlaps(scene).len(),
        crossings: overlap::crossings(scene),
    }
}

/// The longest chain of `links`, as the names along it.
fn deepest<'a>(links: &[(&'a str, &'a str)]) -> Vec<&'a str> {
    // A map from each name to the names that its kept links lead to. The
    // sets are sorted, so every walk below visits names in one order.
    let mut onward: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for &(from, to) in links {
        if from != to && !reaches(&onward, to, from) {
            onward.entry(from).or_default().insert(to);
        }
    }
    let mut best: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let starts: Vec<&str> = onward.keys().copied().collect();
    let mut found: Vec<&str> = Vec::new();
    for start in starts {
        let chain = longest(&onward, start, &mut best);
        if better(&chain, &found) {
            found = chain;
        }
    }
    found
}

/// A chain is better than another when it is longer, or as long and first in
/// sort order.
fn better(chain: &[&str], than: &[&str]) -> bool {
    chain.len() > than.len() || chain.len() == than.len() && chain < than
}

/// The longest chain from `name`, with `best` holding each chain found so
/// far. The kept links hold no loop, so the walk ends.
fn longest<'a>(
    onward: &BTreeMap<&'a str, BTreeSet<&'a str>>,
    name: &'a str,
    best: &mut BTreeMap<&'a str, Vec<&'a str>>,
) -> Vec<&'a str> {
    if let Some(chain) = best.get(name) {
        return chain.clone();
    }
    let mut tail: Vec<&str> = Vec::new();
    for &next in onward.get(name).into_iter().flatten() {
        let chain = longest(onward, next, best);
        if better(&chain, &tail) {
            tail = chain;
        }
    }
    let mut chain = vec![name];
    chain.extend(tail);
    best.insert(name, chain.clone());
    chain
}

/// A chain of kept links leads from `from` to `to`.
fn reaches(onward: &BTreeMap<&str, BTreeSet<&str>>, from: &str, to: &str) -> bool {
    let mut seen = BTreeSet::new();
    let mut open = vec![from];
    while let Some(name) = open.pop() {
        if name == to {
            return true;
        }
        if seen.insert(name) {
            open.extend(onward.get(name).into_iter().flatten());
        }
    }
    false
}

/// The name with the most links, and how many. A link from a thing to itself
/// counts once.
fn busiest<'a>(links: &[(&'a str, &'a str)]) -> Option<(&'a str, usize)> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for &(from, to) in links {
        *counts.entry(from).or_default() += 1;
        if to != from {
            *counts.entry(to).or_default() += 1;
        }
    }
    // The map is in sort order, and only a higher count replaces the first.
    let mut found: Option<(&str, usize)> = None;
    for (name, n) in counts {
        if found.is_none_or(|(_, most)| n > most) {
            found = Some((name, n));
        }
    }
    found
}

/// A name as a file writes it: in quotes when a bare name would read as
/// something else, so a name such as `Hub, main` stays one name in the text.
fn written(name: &str) -> String {
    if format::bare(name) {
        name.to_owned()
    } else {
        format!("\"{name}\"")
    }
}

fn noun(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

impl Description {
    /// The read-back as lines of text, with no newline after the last. Each
    /// name is written as a file writes it.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = format!(
            "{}, {} and {}.\n",
            noun(self.things, "thing", "things"),
            noun(self.groups, "group", "groups"),
            noun(self.links, "link", "links"),
        );
        let write = |out: &mut String, line: String| {
            out.push_str(&line);
            out.push('\n');
        };
        if self.deepest.is_empty() {
            write(&mut out, "Deepest path: none.".to_owned());
        } else {
            let length = noun(self.deepest.len() - 1, "link", "links");
            let names: Vec<String> = self.deepest.iter().map(|n| written(n)).collect();
            write(
                &mut out,
                format!("Deepest path: {}, {length}.", names.join(" -> ")),
            );
        }
        match &self.busiest {
            None => write(&mut out, "Busiest thing: none.".to_owned()),
            Some((name, n)) => write(
                &mut out,
                format!(
                    "Busiest thing: {}, {}.",
                    written(name),
                    noun(*n, "link", "links")
                ),
            ),
        }
        let handoffs = noun(self.handoffs.len(), "handoff", "handoffs");
        if self.handoffs.is_empty() {
            write(&mut out, format!("{handoffs}."));
        } else {
            let each: Vec<String> = self
                .handoffs
                .iter()
                .map(|h| {
                    format!(
                        "{} -> {} ({} to {})",
                        written(&h.from),
                        written(&h.to),
                        written(&h.from_owner),
                        written(&h.to_owner)
                    )
                })
                .collect();
            write(&mut out, format!("{handoffs}: {}.", each.join(", ")));
        }
        write(
            &mut out,
            format!(
                "Drawn size: {} by {} pixels.",
                number(self.width),
                number(self.height)
            ),
        );
        write!(
            out,
            "{} and {}.",
            noun(self.overlaps, "overlap", "overlaps"),
            noun(self.crossings, "crossing", "crossings"),
        )
        .expect("a String takes any write");
        out
    }

    /// The read-back as one JSON object on one line. The fields come in a
    /// fixed order, so the bytes are the same on every machine.
    #[must_use]
    pub fn to_json(&self) -> String {
        let strings = |names: &[String]| {
            let quoted: Vec<String> = names.iter().map(|n| json_string(n)).collect();
            format!("[{}]", quoted.join(","))
        };
        let busiest = self.busiest.as_ref().map_or_else(
            || "null".to_owned(),
            |(name, n)| format!("{{\"name\":{},\"links\":{n}}}", json_string(name)),
        );
        let handoffs: Vec<String> = self
            .handoffs
            .iter()
            .map(|h| {
                format!(
                    "{{\"from\":{},\"to\":{},\"from_owner\":{},\"to_owner\":{}}}",
                    json_string(&h.from),
                    json_string(&h.to),
                    json_string(&h.from_owner),
                    json_string(&h.to_owner)
                )
            })
            .collect();
        format!(
            "{{\"things\":{},\"groups\":{},\"links\":{},\"deepest_path\":{},\"busiest\":{busiest},\
             \"handoffs\":[{}],\"width\":{},\"height\":{},\"overlaps\":{},\"crossings\":{}}}",
            self.things,
            self.groups,
            self.links,
            strings(&self.deepest),
            handoffs.join(","),
            number(self.width),
            number(self.height),
            self.overlaps,
            self.crossings,
        )
    }
}

/// A JSON string.
fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                write!(out, "\\u{:04x}", u32::from(c)).expect("a String takes any write");
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::{busiest, deepest};

    #[test]
    fn the_deepest_path_is_the_longest_chain_and_the_first_in_sort_order() {
        let links = [("a", "b"), ("b", "c"), ("x", "y"), ("y", "z")];
        assert_eq!(deepest(&links), ["a", "b", "c"]);
        assert_eq!(deepest(&[("a", "b"), ("b", "c"), ("c", "d")]).len(), 4);
        assert_eq!(deepest(&[]), [] as [&str; 0]);
    }

    #[test]
    fn a_link_that_closes_a_loop_is_left_out_of_the_chains() {
        assert_eq!(
            deepest(&[("a", "b"), ("b", "c"), ("c", "a")]),
            ["a", "b", "c"]
        );
        assert_eq!(deepest(&[("a", "a")]), Vec::<&str>::new());
    }

    #[test]
    fn a_tie_for_the_busiest_thing_goes_to_the_first_name() {
        assert_eq!(busiest(&[("b", "a"), ("c", "d")]), Some(("a", 1)));
        assert_eq!(busiest(&[("b", "a"), ("b", "c")]), Some(("b", 2)));
        assert_eq!(busiest(&[("a", "a")]), Some(("a", 1)));
        assert_eq!(busiest(&[]), None);
    }
}
