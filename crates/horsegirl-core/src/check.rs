//! The checks: what the model says about a file that the parser cannot see.
//!
//! A thing exists from its first mention, so a typo makes a new thing with no
//! error from the parser. The checks read the model and report a typo, a thing
//! with no link, a part that the model leaves out of a group, a link that
//! breaks a `-x` rule, a link between a group and what it holds, a guess, an unknown lens and a lens whose facts the
//! file does not state. They also report a story that is not at the top level,
//! two stories with one name and a line in a story that is not a link.

use crate::sort;
use std::fmt::Write as _;
use std::ops::Range;

use crate::data::{self, Files};
use crate::diagnostic::{Confidence, Diagnostic, Edit, Fix, Fixed, LineIndex, apply_safe};
use crate::lens::{Channel, Field, Need, weight};
use crate::model::{Model, Show, Thing, ThingId, Why, lower};
use crate::scene::Role;
use crate::syntax::{Element, Node, NodeKind, TokenKind, parse};

/// Every lens that a `show` line can pick, as the language card lists them.
pub const LENSES: &[&str] = &[
    "flow",
    "sequence",
    "lanes",
    "matrix",
    "rings",
    "seams",
    "weight",
    "storyline",
];

/// Every diagnostic for a file: the parser's and the checks', sorted by the
/// start of the span and then by code.
#[must_use]
pub fn check(source: &str) -> Vec<Diagnostic> {
    checked(source, None)
}

/// The diagnostics of [`check`]. With `files`, the checks read the model
/// with the facts of the tables that it loads, and the diagnostics of the
/// tables come too. Without, a `load` line adds nothing and reports nothing.
pub(crate) fn checked(source: &str, files: Option<&Files>) -> Vec<Diagnostic> {
    let parse = parse(source);
    let mut diagnostics = parse.diagnostics;
    let mut model = lower(&parse.tree);
    if let Some(files) = files {
        diagnostics.extend(data::join(&mut model, files));
    }
    model.inherit_owners();
    diagnostics.extend(of_model(source, &model));
    diagnostics.extend(paths(&parse.tree));
    diagnostics.extend(label_links(source, &parse.tree));
    diagnostics.extend(story_lines(&parse.tree));
    sort(&mut diagnostics);
    diagnostics
}

/// The diagnostics of the checks alone, for a model lowered from `source`,
/// sorted as [`check`] sorts them.
#[must_use]
pub fn of_model(source: &str, model: &Model) -> Vec<Diagnostic> {
    let typos = typos(source, model);
    let mut diagnostics = orphans(model, &typos);
    diagnostics.extend(typos.into_iter().map(|(_, diagnostic)| diagnostic));
    diagnostics.extend(misplaced(model));
    diagnostics.extend(broken_rules(source, model));
    diagnostics.extend(inward(model));
    diagnostics.extend(guesses(model));
    diagnostics.extend(story_names(source, model));
    diagnostics.extend(lenses(model));
    diagnostics.extend(dials(model));
    diagnostics.extend(weights(model));
    diagnostics.extend(load_names(source, model));
    diagnostics.extend(needs(model));
    diagnostics.extend(stories(model));
    diagnostics.extend(focuses(model));
    diagnostics.extend(owned(source, model));
    diagnostics.extend(selects(model));
    diagnostics.extend(empty_stories(model));
    diagnostics.extend(no_lane(model));
    diagnostics.extend(budgets(model));
    diagnostics.extend(wide_lanes(model));
    sort(&mut diagnostics);
    diagnostics
}

/// The most passes of `check` and `apply_safe` that `fix` makes. Each pass
/// that applies a fix removes a diagnostic, so a real file stops long before.
const FIX_PASSES: usize = 16;

/// `source` with every safe fix made, as `horsegirl fix` makes them.
///
/// One fix can reveal another: a fix that overlaps an earlier one is left out
/// of a pass, so this checks again until a pass applies none.
#[must_use]
pub fn fix_all(source: &str) -> Fixed {
    fix_all_in(source, None)
}

/// [`fix_all`], with the checks reading the facts of `files`, as
/// [`crate::data::check`] reads them.
#[must_use]
pub fn fix_all_with(source: &str, files: &Files) -> Fixed {
    fix_all_in(source, Some(files))
}

fn fix_all_in(source: &str, files: Option<&Files>) -> Fixed {
    let mut fixed = Fixed {
        text: source.to_owned(),
        applied: 0,
    };
    for _ in 0..FIX_PASSES {
        let pass = apply_safe(&fixed.text, &checked(&fixed.text, files));
        if pass.applied == 0 {
            break;
        }
        fixed.text = pass.text;
        fixed.applied += pass.applied;
    }
    fixed
}

fn sort(diagnostics: &mut [Diagnostic]) {
    // A stable sort, and every check pushes in model order, so equal keys
    // keep one order on every run.
    sort::by(diagnostics, |a, b| {
        (a.span.start, a.code).cmp(&(b.span.start, b.code))
    });
}

/// E0412: a name written once that is one edit from a name written more
/// often. The name written more often is taken as the one the file means.
/// Two names written once each give nothing, because neither is more likely.
/// When more than one name written more often is one edit away, the check
/// cannot choose, so the error names each of them and carries no fix.
///
/// The fix is suggested and never safe (ADR-253). One edit apart is as often
/// two things as one: on the corpus, 9 of the 15 merges that a safe fix made
/// joined two different things, such as `APP` and `API`. Only the writer
/// knows, and `fix` applies a safe fix with no question.
fn typos(source: &str, model: &Model) -> Vec<(ThingId, Diagnostic)> {
    let mut found = Vec::new();
    // Picked once, because a large file has thousands of names on each side.
    let often: Vec<&Thing> = (model.things.iter())
        .filter(|thing| thing.mentions.len() > 1)
        .collect();
    for (id, thing) in model.things.iter().enumerate() {
        let [mention] = thing.mentions.as_slice() else {
            continue;
        };
        let near: Vec<&Thing> = (often.iter().copied())
            .filter(|known| {
                one_edit(&thing.name, &known.name) && !siblings(&thing.name, &known.name)
            })
            .collect();
        let diagnostic = match near.as_slice() {
            [] => continue,
            [known] => {
                // The first mention is a way the file already writes the name,
                // so it parses, with its quotes where the name needs them.
                let written = &source[known.mentions[0].clone()];
                Diagnostic {
                    code: "E0412",
                    span: mention.clone(),
                    message: format!(
                        "`{}` is written once and is one edit from `{}`. A thing exists from its first mention, so this makes a new thing. Write `{}` if you mean that thing; if not, choose a name that differs by more than one character.",
                        thing.name, known.name, known.name
                    ),
                    fix: Some(Fix {
                        confidence: Confidence::Suggested,
                        description: format!("Replace `{}` with `{}`.", thing.name, known.name),
                        edits: vec![Edit {
                            span: mention.clone(),
                            text: written.to_owned(),
                        }],
                    }),
                }
            }
            many => {
                let names: Vec<String> = many
                    .iter()
                    .map(|known| format!("`{}`", known.name))
                    .collect();
                Diagnostic {
                    code: "E0412",
                    span: mention.clone(),
                    message: format!(
                        "`{}` is written once and is one edit from each of {}. A thing exists from its first mention, so this makes a new thing. Write the one of those names that you mean; if you mean none of them, choose a name that differs by more than one character.",
                        thing.name,
                        names.join(" and ")
                    ),
                    fix: None,
                }
            }
        };
        found.push((id, diagnostic));
    }
    found
}

/// Whether [`distance`] is 1. It reads each name once and allocates nothing,
/// where the table of `distance` for every pair of a large file takes seconds.
fn one_edit(a: &str, b: &str) -> bool {
    let start: usize = (a.chars().zip(b.chars()))
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    let (a, b) = (&a[start..], &b[start..]);
    let end: usize = (a.chars().rev().zip(b.chars().rev()))
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    let (mut a, mut b) = (a[..a.len() - end].chars(), b[..b.len() - end].chars());
    // What is left starts and ends with a difference.
    match [a.next(), a.next(), a.next(), b.next(), b.next(), b.next()] {
        [Some(_), None, _, None, _, _]
        | [None, _, _, Some(_), None, _]
        | [Some(_), None, _, Some(_), None, _] => true,
        [
            Some(first),
            Some(second),
            None,
            Some(third),
            Some(fourth),
            None,
        ] => first == fourth && second == third,
        _ => false,
    }
}

/// Two names that differ only in a final word that is a number, one letter or
/// a version (`Service A` and `Service B`, `Deploy #1` and `Deploy #2`,
/// `Billing v1` and `Billing v2`), or that are both
/// shorter than three characters, are a numbered or lettered series, not a typo.
/// A name and the same name with a final `s` (`Agent` and `Agents`) are two
/// things too: a fix that merged them would be a guess, and the corpus holds
/// no plural that is a typo.
/// The exception is a stem that ends in `s`: `Addres` beside `Address` stays a typo.
/// Two names whose one edit changes, adds or removes a digit anywhere
/// (`Block0` and `Block2`, `BB0_state` and `BB2_state`) are a series too.
fn siblings(a: &str, b: &str) -> bool {
    if a.chars().count() < 3 && b.chars().count() < 3 {
        return true;
    }
    // No diagnostic, not a suggested fix: a digit that changes is more often
    // a sequence than a typo, and E0412 is an error, so a correct file of
    // numbered blocks would fail `check` with no way to quiet it but a rename.
    // The final-word rule above already gives nothing for `Service 1` and
    // `Service 2`; a digit with no space before it is the same series.
    if differ_in_a_digit(a, b) {
        return true;
    }
    // A stem that ends in `s` is excluded: `Addres` beside `Address` is a
    // dropped letter, not a plural.
    let plural_of =
        |long: &str, short: &str| long.strip_suffix('s') == Some(short) && !short.ends_with('s');
    if plural_of(a, b) || plural_of(b, a) {
        return true;
    }
    let is_marker = |word: &str| {
        let digits = word.strip_prefix('#').unwrap_or(word);
        let version = word.strip_prefix(['v', 'V']).unwrap_or("");
        let is_number = |text: &str| !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
        is_number(digits) || is_number(version) || word.chars().count() == 1
    };
    match (a.rsplit_once(' '), b.rsplit_once(' ')) {
        (Some((head_a, last_a)), Some((head_b, last_b))) => {
            head_a == head_b && is_marker(last_a) && is_marker(last_b)
        }
        _ => false,
    }
}

/// Whether every character that differs between `a` and `b`, once their
/// common start and end are taken away, is an ASCII digit.
fn differ_in_a_digit(a: &str, b: &str) -> bool {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[start..], &b[start..]);
    let end = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (a, b) = (&a[..a.len() - end], &b[..b.len() - end]);
    !(a.is_empty() && b.is_empty()) && a.iter().chain(b).all(|c| c.is_numeric())
}

/// W0107: a thing that no link and no rule names, and that no group around it
/// at any depth is named by either: the picture draws such a thing inside a box
/// that a link reaches. A group needs no link of its own, because its parts
/// carry them. A typo is reported once, as E0412.
fn orphans(model: &Model, typos: &[(ThingId, Diagnostic)]) -> Vec<Diagnostic> {
    // A link that W0110 reports is out of the picture, so it does not reach
    // the parts of a group. It still names the thing at its end.
    // Each thing that a link or a rule names, and each that one names which
    // reaches its parts. Found once, so a deep chart of groups stays fast.
    let mut named_directly = vec![false; model.things.len()];
    let mut named_around = vec![false; model.things.len()];
    for link in &model.links {
        let reaches = inward_ends(model, link.from, link.to).is_none();
        for id in [link.from, link.to] {
            named_directly[id] = true;
            named_around[id] |= reaches;
        }
    }
    for rule in &model.rules {
        for id in [rule.from, rule.to] {
            named_directly[id] = true;
            named_around[id] = true;
        }
    }
    let named = |id: ThingId| {
        let mut at = model.things[id].parent;
        while let Some(thing) = at {
            if named_around[thing] {
                return true;
            }
            at = model.things[thing].parent;
        }
        named_directly[id]
    };
    // A seams picture counts such a thing in the box of its value, so there
    // the thing is not alone: it is one more thing with no seam.
    let seams = model.shows.iter().any(|show| {
        let arg = show.arg.as_ref().map(|(_, name)| name.as_str());
        crate::lens::find(&show.lens).is_some_and(|lens| lens.grouped_by(arg).is_some())
    });
    let alone = if seams {
        "it stands alone in every picture, and a seams picture counts it in its box with no seam"
    } else {
        "it stands alone in every picture"
    };
    // A weight picture sizes a thing by its number and draws no link, so a
    // file that draws nothing else has no thing that stands alone.
    let weighed = !model.shows.is_empty() && model.shows.iter().all(|show| show.lens == "weight");
    let holding = model.holding();
    (0..model.things.len())
        .filter(|&id| !weighed && !named(id))
        .filter(|&id| !holding[id])
        .filter(|&id| !typos.iter().any(|(typo, _)| *typo == id))
        .map(|id| {
            let thing = &model.things[id];
            Diagnostic {
                code: "W0107",
                span: thing.mentions[0].clone(),
                message: format!(
                    "`{}` has no link, so {alone}. Link it to a thing with `->`, or remove it.",
                    thing.name
                ),
                fix: None,
            }
        })
        .collect()
}

/// E0420: a name in braces that the model does not place in their group: a
/// thing in a second group, a group inside itself, or a part in the braces
/// after several names. The fix removes the name where the line only names
/// things. It is suggested and never safe: the error is the only sign that
/// the writer meant two things or one, and removing a name can leave another
/// name written once, which E0412 then reads as a typo. Two such names next
/// to each other on one line would remove the same comma, so the second keeps
/// no fix.
fn misplaced(model: &Model) -> Vec<Diagnostic> {
    let name = |id: ThingId| &model.things[id].name;
    let mut removed_to = 0;
    let mut found = Vec::new();
    for misplaced in &model.misplaced {
        let thing = name(misplaced.thing);
        let group = name(misplaced.group);
        let message = match &misplaced.why {
            Why::Held(holder) => format!(
                "`{thing}` is in the group `{}` already, and a thing is in one group, so the braces of `{group}` do not place it. Remove `{thing}` from one of the two groups. To link `{thing}` from inside `{group}`, write the link outside the braces.",
                name(*holder)
            ),
            Why::Loop if misplaced.thing == misplaced.group => format!(
                "`{thing}` is in its own braces, and a group would hold itself. Remove `{thing}` from these braces."
            ),
            Why::Loop => format!(
                "`{group}` is inside `{thing}`, so placing `{thing}` in `{group}` would make the group `{thing}` hold itself. Remove `{thing}` from the braces of `{group}`."
            ),
            Why::Shared(groups) => {
                let groups: Vec<String> =
                    groups.iter().map(|&g| format!("`{}`", name(g))).collect();
                // The parent at the end of lowering, so that the message
                // states where the thing is and not where these braces aimed.
                let placed = match model.things[misplaced.thing].parent {
                    Some(parent) if parent == misplaced.group => {
                        format!("`{thing}` is in `{group}` only")
                    }
                    Some(parent) => format!("`{thing}` is in `{}`", name(parent)),
                    None => format!("`{thing}` is in no group"),
                };
                format!(
                    "`{thing}` is in the braces after {}, and a part belongs to one group, so {placed}. Write the part in the braces after one name. Braces after several names hold facts only.",
                    groups.join(" and ")
                )
            }
        };
        let fix = misplaced
            .removable
            .clone()
            .filter(|span| span.start >= removed_to)
            .map(|span| {
                removed_to = span.end;
                Fix {
                    confidence: Confidence::Suggested,
                    description: format!("Remove `{thing}` from the braces of `{group}`."),
                    edits: vec![Edit {
                        span,
                        text: String::new(),
                    }],
                }
            });
        found.push(Diagnostic {
            code: "E0420",
            span: misplaced.span.clone(),
            message,
            fix,
        });
    }
    found
}

/// E0500: a link that a `-x` rule forbids, in the same direction.
fn broken_rules(source: &str, model: &Model) -> Vec<Diagnostic> {
    let lines = LineIndex::new(source);
    let mut found = Vec::new();
    for link in &model.links {
        for rule in &model.rules {
            if (rule.from, rule.to) != (link.from, link.to) {
                continue;
            }
            let from = &model.things[link.from].name;
            let to = &model.things[link.to].name;
            let reason = rule
                .reason
                .as_ref()
                .map_or_else(String::new, |reason| format!(": {reason}"));
            found.push(Diagnostic {
                code: "E0500",
                span: link.span.clone(),
                message: format!(
                    "`{from} -> {to}` breaks the rule `{from} -x {to}{reason}` on line {}. Remove the link, or remove the rule if it no longer holds.",
                    lines.position(rule.span.start).line
                ),
                fix: None,
            });
        }
    }
    found
}

/// The names of the things that the picture of a rings `show` line around
/// `focus` draws: each thing of its `where` selection that a path of links
/// reaches from the focus. Empty when the selection has no such thing.
fn reached<'a>(model: &'a Model, show: &Show, focus: &str) -> Vec<&'a str> {
    let shown = crate::lens::shown(model, Some(show));
    let Some(start) = shown.things.iter().position(|t| t.name == focus) else {
        return Vec::new();
    };
    let hops = crate::lens::hops(&shown, start);
    let names = shown.things.iter().zip(&hops);
    let reached: Vec<&str> = names
        .filter(|(_, hops)| hops.is_some())
        .map(|(thing, _)| thing.name.as_str())
        .collect();
    // The selection is a copy, so its names point into the model instead.
    model
        .things
        .iter()
        .map(|t| t.name.as_str())
        .filter(|name| reached.contains(name))
        .collect()
}

/// Whether the picture of a seams `show` line that groups by `key` draws
/// each link of `model`: both ends are in its `where` selection, and the
/// values of `key` that they state themselves differ, so the link joins two
/// boxes.
fn seamed(model: &Model, show: &Show, key: &str) -> Vec<bool> {
    let shown = crate::lens::shown(model, Some(show));
    let owner = crate::lens::own_values(&shown, key);
    let at = |id: ThingId| {
        let name = &model.things[id].name;
        shown.things.iter().position(|t| &t.name == name)
    };
    model
        .links
        .iter()
        .map(|link| match (at(link.from), at(link.to)) {
            (Some(from), Some(to)) => owner[from] != owner[to],
            _ => false,
        })
        .collect()
}

/// The group and the part of a link that W0110 reports, if the link is one.
fn inward_ends(model: &Model, from: ThingId, to: ThingId) -> Option<(ThingId, ThingId)> {
    let holds = |group: ThingId, thing: ThingId| {
        // `parts` reads every thing, and a link to another thing inside the
        // group proves that the group has one.
        model.within(thing, group) && (thing != group || !model.parts(group).is_empty())
    };
    if holds(to, from) {
        Some((to, from))
    } else if holds(from, to) {
        Some((from, to))
    } else {
        None
    }
}

/// W0110: a link between a group and itself or a thing inside it. A picture
/// draws a group as a box around its parts, so such a link would start and
/// end in one box, and the flow lens leaves it out. The sequence, the lanes
/// and the storyline lens draw a group as any other thing, so a step of the
/// story that such a line names is drawn there. The rings lens draws a group
/// as a box too, and draws such a link when a path from its focus reaches
/// it. A file whose `show` lines all pick such a lens gets no warning for a
/// link that a picture draws, and still gets one for a link that no picture
/// draws.
fn inward(model: &Model) -> Vec<Diagnostic> {
    let boxes_groups = model.shows.is_empty()
        || model.shows.iter().any(|show| {
            crate::lens::find(&show.lens)
                .is_some_and(|lens| lens.field(Channel::Inside) == Some(Field::Group))
        });
    // The links that a named story draws as steps. Empty when a line boxes
    // groups, because then the picture leaves such a link out.
    let mut drawn = vec![false; model.links.len()];
    if !boxes_groups {
        for show in &model.shows {
            // A seams picture draws a group as a box of its owner, and each
            // link between the boxes of two owners.
            let arg = show.arg.as_ref().map(|(_, name)| name.as_str());
            let lens = crate::lens::find(&show.lens);
            if lens.is_some_and(|lens| lens.solver == crate::lens::Solver::Grid) {
                // A matrix draws a group as a row and a column like any other
                // thing, and marks every link whose ends are in its selection.
                let shown = crate::lens::shown(model, Some(show));
                let kept = |id: ThingId| {
                    let name = &model.things[id].name;
                    shown.things.iter().any(|t| &t.name == name)
                };
                for (index, link) in model.links.iter().enumerate() {
                    if kept(link.from) && kept(link.to) {
                        drawn[index] = true;
                    }
                }
                continue;
            }
            if let Some(key) = lens.and_then(|lens| lens.grouped_by(arg)) {
                for (index, crosses) in seamed(model, show, key).into_iter().enumerate() {
                    drawn[index] |= crosses;
                }
                continue;
            }
            let Some((_, name)) = &show.arg else {
                continue;
            };
            // A rings picture draws a group as a box, and each link between
            // two things that a path from its focus reaches.
            if crate::lens::find(&show.lens).is_some_and(|lens| lens.needs.contains(&Need::Focus)) {
                let reached = reached(model, show, name);
                for (index, link) in model.links.iter().enumerate() {
                    let name = |id: ThingId| model.things[id].name.as_str();
                    if reached.contains(&name(link.from)) && reached.contains(&name(link.to)) {
                        drawn[index] = true;
                    }
                }
                continue;
            }
            if !crate::suggest::draws_story(&show.lens) {
                continue;
            }
            for story in model.stories.iter().filter(|story| &story.name == name) {
                for step in &story.steps {
                    drawn[step.link] = true;
                }
            }
        }
    }
    model
        .links
        .iter()
        .enumerate()
        .filter_map(|(index, link)| {
            if drawn[index] {
                return None;
            }
            let (group, part) = inward_ends(model, link.from, link.to)?;
            let name = |id: ThingId| &model.things[id].name;
            let joins = if group == part {
                format!("`{}` to itself", name(group))
            } else {
                format!("`{}` to `{}`, which it holds", name(group), name(part))
            };
            Some(Diagnostic {
                code: "W0110",
                span: link.span.clone(),
                message: format!(
                    "`{} -> {}` links the group {joins}, so the picture leaves the link out. Link a thing outside `{}` to `{}`, or link two things inside it.",
                    name(link.from),
                    name(link.to),
                    name(group),
                    name(group),
                ),
                fix: None,
            })
        })
        .collect()
}

/// W0108: a name that ends in `/` followed by braces that hold one bare name,
/// as in `GET /users/{id}`. The parser reads a group `GET /users/` with the
/// part `id`, and cannot tell it from a path. The fix writes the whole text in
/// double quotes. It is only suggested, because the writer may mean a group.
/// This reads the tree, because the model keeps no span for the braces.
fn paths(tree: &Node<'_>) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    path_lines(tree, &mut found);
    found
}

fn path_lines(node: &Node<'_>, found: &mut Vec<Diagnostic>) {
    for inner in node.children.iter().filter_map(|element| match element {
        Element::Node(inner) => Some(inner),
        Element::Token(_) => None,
    }) {
        if inner.kind == NodeKind::Things
            && let Some(diagnostic) = path(inner)
        {
            found.push(diagnostic);
        }
        path_lines(inner, found);
    }
}

fn path(things: &Node<'_>) -> Option<Diagnostic> {
    let names = child_of(things, NodeKind::Names)?;
    let block = child_of(things, NodeKind::Block)?;
    let [Element::Node(name)] = names.children.as_slice() else {
        return None;
    };
    let name_text = name.to_string();
    if !name_text.ends_with('/') || name_text.starts_with('"') {
        return None;
    }
    // The braces hold one line, and that line is one bare name: no link, no
    // fact, no block and no second name.
    let lines: Vec<&Node<'_>> = block
        .children
        .iter()
        .filter_map(|element| match element {
            Element::Node(node) => Some(node),
            Element::Token(_) => None,
        })
        .collect();
    let [line] = lines.as_slice() else {
        return None;
    };
    let part = match (line.kind, child_of(line, NodeKind::Names)) {
        (NodeKind::Things, Some(names)) if child_of(line, NodeKind::Block).is_none() => {
            match names.children.as_slice() {
                [Element::Node(part)] if part.kind == NodeKind::Name => part,
                _ => return None,
            }
        }
        _ => return None,
    };
    if part.to_string().starts_with('"') {
        return None;
    }
    let part = part.to_string();
    let text = things.to_string();
    if text.contains('\n') || text.contains('"') {
        return None;
    }
    let start = first_start(things)?;
    let span = start..start + text.len();
    Some(Diagnostic {
        code: "W0108",
        span: span.clone(),
        message: format!(
            "`{text}` reads as the group `{name_text}` with the part `{part}`, and not as one name. If you mean one name, write it in double quotes: `\"{text}\"`. If you mean a group, write a name that does not end in `/`."
        ),
        fix: Some(Fix {
            confidence: Confidence::Suggested,
            description: format!("Write `{text}` in double quotes."),
            edits: vec![Edit {
                span,
                text: format!("\"{text}\""),
            }],
        }),
    })
}

/// W0109: a label that holds an arrow, a name and a colon, as in
/// `A -> B: pay -> C: ship`. The parser keeps the whole text as one label, so
/// the file passes and draws one link where the writer meant two. A label
/// with an arrow and no colon after it, as in `calls -> returns`, is common
/// and stays as it is. The fix is only suggested: it cannot know that the
/// writer meant a chain. This reads the tree, because the label is one node.
fn label_links(source: &str, tree: &Node<'_>) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    label_link_lines(source, tree, &mut found);
    found
}

fn label_link_lines(source: &str, node: &Node<'_>, found: &mut Vec<Diagnostic>) {
    if node.kind == NodeKind::Link
        && let Some(diagnostic) = label_link(source, node)
    {
        found.push(diagnostic);
    }
    for inner in node.children.iter().filter_map(|element| match element {
        Element::Node(inner) => Some(inner),
        Element::Token(_) => None,
    }) {
        label_link_lines(source, inner, found);
    }
}

fn label_link(source: &str, link: &Node<'_>) -> Option<Diagnostic> {
    let label = child_of(link, NodeKind::Label)?;
    let tokens: Vec<_> = label
        .children
        .iter()
        .filter_map(|element| match element {
            Element::Token(token) => Some(token),
            Element::Node(_) => None,
        })
        .collect();
    // An arrow, then names, then a colon. A quoted label is one token, so a
    // quoted `-> C: x` never matches.
    let is_name = |kind: TokenKind| {
        matches!(
            kind,
            TokenKind::Word | TokenKind::Quoted | TokenKind::Comma | TokenKind::Space
        )
    };
    let arrow = (0..tokens.len()).find(|&index| {
        if tokens[index].kind != TokenKind::Arrow {
            return false;
        }
        let after = &tokens[index + 1..];
        let names = after.iter().take_while(|t| is_name(t.kind)).count();
        after[..names]
            .iter()
            .any(|t| matches!(t.kind, TokenKind::Word | TokenKind::Quoted))
            && after.get(names).map(|t| t.kind) == Some(TokenKind::Colon)
    })?;
    let arrow_start = tokens[arrow].start;
    let end = tokens.last().map(|t| t.span().end)?;
    let span = arrow_start..end;
    let tail = &source[span.clone()];
    let first = tokens.first()?.start;
    let before = source[first..arrow_start].trim_end();
    let first_label = first..first + before.len();
    let target = link
        .children
        .iter()
        .filter_map(|element| match element {
            Element::Node(names) if names.kind == NodeKind::Names => Some(names),
            _ => None,
        })
        .nth(1)?;
    let target = target.to_string();
    let target = target.trim();
    let line_start = source[..first_start(link)?]
        .rfind('\n')
        .map_or(0, |n| n + 1);
    let indent = &source[line_start..first_start(link)?];
    // A final `?` or a citation stays after the label. The edit would hand it
    // to the second link, so a link that carries one gets no fix.
    let marked = link.children.iter().any(|element| match element {
        Element::Token(token) => token.kind == TokenKind::Guess,
        Element::Node(inner) => inner.kind == NodeKind::Cite,
    });
    let fix = (!marked && indent.chars().all(|c| c == ' ' || c == '\t')).then(|| Fix {
        confidence: Confidence::Suggested,
        description: format!("Write the second link on its own line, as `{target} {tail}`."),
        edits: vec![Edit {
            span: first_label.end..end,
            text: format!("\n{indent}{target} {tail}"),
        }],
    });
    Some(Diagnostic {
        code: "W0109",
        span,
        message: format!(
            "The label holds `{tail}`, which reads as a second link. A label keeps arrows and colons as text, so this is one link with a long label. If you mean two links, write each on its own line, the second as `{target} {tail}`. If you mean one label, write it in double quotes."
        ),
        fix,
    })
}

/// What holds a line: nothing at the top level, a story, or the braces of a
/// group.
#[derive(Clone, Copy)]
enum Holder<'a> {
    Top,
    Story(&'a Node<'a>),
    Group(&'a Node<'a>),
}

/// E0012 and W0012: a story that is not at the top level, and a line in a
/// story that is not a link. A story is a flat list of links in order, so
/// the checker says at once when a file treats it as anything else. This
/// reads the tree, because the model keeps no story inside braces and no
/// line of a story that is not a step.
fn story_lines(tree: &Node<'_>) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    story_lines_in(tree, Holder::Top, &mut found);
    found
}

fn story_lines_in<'a>(node: &'a Node<'a>, holder: Holder<'a>, found: &mut Vec<Diagnostic>) {
    for line in node.children.iter().filter_map(|element| match element {
        Element::Node(inner) => Some(inner),
        Element::Token(_) => None,
    }) {
        let inner = match line.kind {
            NodeKind::Story => match nested_story(line, holder) {
                // A story that is not at the top level is no story, so its
                // lines belong to what holds it.
                Some(diagnostic) => {
                    found.push(diagnostic);
                    holder
                }
                None => Holder::Story(line),
            },
            NodeKind::Things | NodeKind::Facts | NodeKind::Rule | NodeKind::Show => {
                if let Holder::Story(story) = holder
                    && let Some(diagnostic) = not_a_step(line, story)
                {
                    found.push(diagnostic);
                }
                match child_of(line, NodeKind::Names) {
                    Some(names) if line.kind == NodeKind::Things => Holder::Group(names),
                    _ => continue,
                }
            }
            _ => continue,
        };
        if let Some(block) = child_of(line, NodeKind::Block) {
            story_lines_in(block, inner, found);
        }
    }
}

fn nested_story(story: &Node<'_>, holder: Holder<'_>) -> Option<Diagnostic> {
    let name = story_name(story);
    let place = match holder {
        Holder::Top => return None,
        Holder::Story(outer) => format!("inside the story `{}`", story_name(outer)),
        Holder::Group(names) => format!("inside the braces of `{}`", names.to_string().trim()),
    };
    let start = first_start(story)?;
    let end = child_of(story, NodeKind::Name).and_then(|name| node_end(name))?;
    Some(Diagnostic {
        code: "E0012",
        span: start..end,
        message: format!(
            "The story `{name}` is {place}. A story holds links only, at the top level, so `{name}` is no story and its links are plain links. Move the story out of the braces to the top level of the file, or write its links without the `story` line."
        ),
        fix: None,
    })
}

fn not_a_step(line: &Node<'_>, story: &Node<'_>) -> Option<Diagnostic> {
    let start = first_start(line)?;
    let end = node_end(line)?;
    let text = line.to_string();
    let text = text.trim_end();
    let what = if text.contains('\n') || text.chars().count() > 60 {
        "This line".to_owned()
    } else {
        format!("`{text}`")
    };
    let name = story_name(story);
    let message = match line.kind {
        NodeKind::Facts => format!(
            "{what} is a fact in the story `{name}`. A story holds links only, so it is no step, and a fact here belongs to no thing and states nothing. Write the fact in the braces of a thing outside the story, as in `Orders {{ owner: Commerce }}`, or write a link with `->`."
        ),
        NodeKind::Rule => format!(
            "{what} is a rule in the story `{name}`. A story holds links only, so it is no step. The rule still holds, as if it were written outside the story. Move the line outside the story."
        ),
        _ => format!(
            "{what} is no link, and the story `{name}` holds links only, so it is no step. The line still states what it states outside the story. Move the line outside the story, or write a link with `->`."
        ),
    };
    Some(Diagnostic {
        code: "W0012",
        span: start..end,
        message,
        fix: None,
    })
}

/// The name of a story as the file writes it.
fn story_name(story: &Node<'_>) -> String {
    child_of(story, NodeKind::Name).map_or_else(String::new, ToString::to_string)
}

/// E0013: a story with the name of an earlier story. The message names both
/// lines. There is no fix, because only the writer knows whether the two are
/// one story or two.
fn story_names(source: &str, model: &Model) -> Vec<Diagnostic> {
    let lines = LineIndex::new(source);
    let line = |span: &std::ops::Range<usize>| lines.position(span.start).line;
    let mut found = Vec::new();
    for (index, story) in model.stories.iter().enumerate() {
        let Some(first) = model.stories[..index]
            .iter()
            .find(|earlier| earlier.name == story.name)
        else {
            continue;
        };
        found.push(Diagnostic {
            code: "E0013",
            span: story.span.clone(),
            message: format!(
                "Two stories are named `{}`, on line {} and line {}. A name names one story. Rename one of them, or write the links of both in one story.",
                story.name,
                line(&first.span),
                line(&story.span)
            ),
            fix: None,
        });
    }
    found
}

fn child_of<'a, 's>(node: &'a Node<'s>, kind: NodeKind) -> Option<&'a Node<'s>> {
    node.children.iter().find_map(|element| match element {
        Element::Node(inner) if inner.kind == kind => Some(inner),
        _ => None,
    })
}

/// The byte offset where the last token under a node ends.
fn node_end(node: &Node<'_>) -> Option<usize> {
    node.children
        .iter()
        .rev()
        .find_map(|element| match element {
            Element::Token(token) => Some(token.span().end),
            Element::Node(inner) => node_end(inner),
        })
}

/// The byte offset of the first token under a node.
fn first_start(node: &Node<'_>) -> Option<usize> {
    node.children.iter().find_map(|element| match element {
        Element::Token(token) => Some(token.start),
        Element::Node(inner) => first_start(inner),
    })
}

/// N0200: a link or a rule that every statement marks with a final `?`.
fn guesses(model: &Model) -> Vec<Diagnostic> {
    let name = |id: ThingId| &model.things[id].name;
    let links = model.links.iter().filter(|link| link.guess).map(|link| {
        (
            format!("{} -> {}", name(link.from), name(link.to)),
            link.span.clone(),
        )
    });
    let rules = model.rules.iter().filter(|rule| rule.guess).map(|rule| {
        (
            format!("{} -x {}", name(rule.from), name(rule.to)),
            rule.span.clone(),
        )
    });
    links
        .chain(rules)
        .map(|(statement, span)| Diagnostic {
            code: "N0200",
            span,
            message: format!(
                "`{statement}` is a guess. Confirm it against the code or the system, then remove the final `?`."
            ),
            fix: None,
        })
        .collect()
}

/// The lens that is one edit from `word`. No two lenses are within two edits
/// of each other, so there is at most one.
pub(crate) fn near_lens(word: &str) -> Option<&'static str> {
    LENSES
        .iter()
        .copied()
        .find(|lens| distance(word, lens) == 1)
}

/// E0300: a `show` line that names no lens. A lens one edit from a known lens
/// gets a safe fix, because no two lenses are within two edits of each other.
fn lenses(model: &Model) -> Vec<Diagnostic> {
    model
        .shows
        .iter()
        .filter(|show| !LENSES.contains(&show.lens.as_str()))
        .map(|show| {
            let near = near_lens(&show.lens);
            Diagnostic {
                code: "E0300",
                span: show.span.clone(),
                message: format!(
                    "`{}` is not a lens. Write one of: {}.",
                    show.lens,
                    LENSES.join(", ")
                ),
                fix: near.map(|lens| Fix {
                    confidence: Confidence::Safe,
                    description: format!("Replace `{}` with `{lens}`.", show.lens),
                    edits: vec![Edit {
                        span: show.span.clone(),
                        text: lens.to_owned(),
                    }],
                }),
            }
        })
        .collect()
}

/// The one channel that the braces of a `show` line bind in this version.
pub const THICKNESS: &str = "thickness";

/// W0802: a bare name that starts with `load` and a path, as `load a.csv, b.csv`,
/// `load x.csv extra`, `load x.csv { ... }` and `G { load x.csv }` write it.
/// A `load` line is `load` and one path alone on a top-level line, so each of
/// these names a thing, and no table is read. A name in double quotes is a
/// thing on purpose.
fn load_names(source: &str, model: &Model) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for thing in &model.things {
        let mut words = thing.name.split(' ');
        let starts =
            words.next() == Some("load") && words.next().is_some_and(crate::format::holds_a_path);
        let Some(first) = thing.mentions.first() else {
            continue;
        };
        if !starts || source[first.clone()].starts_with('"') {
            continue;
        }
        found.push(Diagnostic {
            code: "W0802",
            span: first.clone(),
            message: format!(
                "`{}` is a thing, not a `load` line, and no table is read. A `load` line is `load` and one path, alone on a line outside any braces, as in `load data/calls.csv`. Write one `load` line for each table, with nothing after the path. If you mean a thing, write its name in double quotes.",
                thing.name
            ),
            fix: None,
        });
    }
    found
}

/// The channel that the braces of a `show weight` line bind.
pub const AREA: &str = "area";

/// The key that `{ area: ... }` names on a `show` line.
pub(crate) fn area(show: &Show) -> Option<&str> {
    let dial = show.dials.iter().find(|dial| dial.channel == AREA);
    dial.map(|dial| dial.field.as_str())
}

/// E0308: a binding in the braces of a `show` line that this version cannot
/// draw: a channel other than `thickness` and `area`, `thickness` on a lens
/// other than `flow`, `area` on a lens other than `weight`, or a channel bound
/// twice. A line with an unknown lens has E0300,
/// and its braces are not judged.
fn dials(model: &Model) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for show in &model.shows {
        if !LENSES.contains(&show.lens.as_str()) {
            continue;
        }
        for (index, dial) in show.dials.iter().enumerate() {
            let earlier = show.dials[..index]
                .iter()
                .find(|other| other.channel == dial.channel);
            let message = if let Some(earlier) = earlier {
                format!(
                    "This `show` line binds `{}` twice, to `{}` and to `{}`. Keep one of them.",
                    dial.channel, earlier.field, dial.field
                )
            } else if dial.channel == AREA && show.lens == "weight" {
                continue;
            } else if dial.channel == AREA {
                format!(
                    "`show {}` cannot bind `{AREA}`: only `show weight` sizes each box by a number. Remove the braces, or bind `{AREA}` on a `show weight` line.",
                    show.lens
                )
            } else if dial.channel != THICKNESS {
                format!(
                    "`{}` is no channel that a `show` line binds. This version binds `{THICKNESS}` on `show flow` and `{AREA}` on `show weight`, as in `show weight {{ {AREA}: lines }}`. Remove `{}: {}`.",
                    dial.channel, dial.channel, dial.field
                )
            } else if show.lens != "flow" {
                format!(
                    "`show {}` cannot bind `{THICKNESS}`: only `show flow` draws each link as wide as a number. Remove the braces, or bind `{THICKNESS}` on a `show flow` line.",
                    show.lens
                )
            } else {
                continue;
            };
            found.push(Diagnostic {
                code: "E0308",
                span: dial.channel_span.clone(),
                message,
                fix: None,
            });
        }
    }
    found
}

/// The things, or the names, that one weight diagnostic lists.
const UNSIZED_NAMED: usize = 10;

fn listed(items: &[String]) -> String {
    let mut named = items[..items.len().min(UNSIZED_NAMED)].join(", ");
    if items.len() > UNSIZED_NAMED {
        let _ = write!(named, " and {} more", items.len() - UNSIZED_NAMED);
    }
    named
}

/// What a `show weight` line cannot draw as the file means it. E0301: no
/// thing states a number for the area. W0310: some things state none, so the
/// picture leaves them out. N0302: a box is too small for its name. W0311:
/// the numbers lie too far apart for areas in proportion.
fn weights(model: &Model) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for show in &model.shows {
        if show.lens != "weight" {
            continue;
        }
        let shown = crate::lens::shown(model, Some(show));
        // A clause that selects no thing gets E0304 from `selects`, and a
        // file with no thing has nothing to name.
        if shown.things.is_empty() {
            let selected = show.select.as_ref();
            if selected.is_some_and(|s| !crate::lens::select(model, &s.fact).things.is_empty()) {
                found.push(on_show(
                    show,
                    "E0301",
                    "The `where` clause of this `show weight` line selects groups and none of their parts, and a group states no number of its own. Select the things inside them.".to_owned(),
                ));
            }
            continue;
        }
        let key = area(show).unwrap_or(weight::SIZE);
        let mut lacking = Vec::new();
        let mut sized = false;
        let holding = shown.holding();
        for (id, thing) in shown.things.iter().enumerate() {
            if holding[id] {
                continue;
            }
            let name = &thing.name;
            match weight::stated(&shown, id, key) {
                None => lacking.push(format!("`{name}`")),
                Some(value) => match weight::amount(value) {
                    None if weight::digits(value).is_some() => lacking.push(format!(
                        "`{name}` (more than {})",
                        weight::written(weight::LARGEST)
                    )),
                    None => lacking.push(format!("`{name}` (`{value}` is no number)")),
                    Some(number) if number > 0.0 => sized = true,
                    Some(_) => lacking.push(format!("`{name}` (0 has no area)")),
                },
            }
        }
        if !sized {
            found.push(unsized_weight(&shown, show, key, &lacking));
            continue;
        }
        if !lacking.is_empty() {
            found.push(on_show(
                show,
                "W0310",
                format!(
                    "The weight picture leaves out each thing with no number above 0 for `{key}`: {}. State a number in braces for a thing with none, as in `{{ {}: 10 }}`. {CHANGE_VALUE}",
                    listed(&lacking),
                    crate::describe::written(key)
                ),
            ));
        }
        found.extend(drawn_weight(&shown, show, key));
    }
    found
}

fn on_show(show: &Show, code: &'static str, message: String) -> Diagnostic {
    Diagnostic {
        code,
        span: show.span.clone(),
        message,
        fix: None,
    }
}

/// What to do with a value that sizes no box.
const CHANGE_VALUE: &str = "Where a thing states 0, a text or a number that is too large, change that value: a second fact does not replace it.";

/// The key as `{ area: ... }` takes it: the braces of a `show` line read one
/// word, so a key with a space needs quotes there too.
fn dial_field(key: &str) -> String {
    if key.contains(' ') {
        format!("\"{key}\"")
    } else {
        crate::describe::written(key)
    }
}

/// E0301: a `show weight` line with no number for any area. It names the keys
/// of the file that do hold numbers.
fn unsized_weight(shown: &Model, show: &Show, key: &str, lacking: &[String]) -> Diagnostic {
    let holding = shown.holding();
    let leaves = || (0..shown.things.len()).filter(|&id| !holding[id]);
    // Only a key that sizes a box is worth writing.
    let sizes = |other: &str| {
        leaves().any(|id| {
            let number = weight::stated(shown, id, other).and_then(weight::amount);
            number.is_some_and(|number| number > 0.0)
        })
    };
    let numbers: Vec<String> = shown
        .keys()
        .into_iter()
        .filter(|&other| other != key && sizes(other))
        .map(|other| {
            let other = dial_field(other);
            format!("`show weight {{ {AREA}: {other} }}`")
        })
        .collect();
    let instead = if numbers.is_empty() {
        let mut advice = Vec::new();
        // Only a thing with no value takes a new fact.
        if let Some(id) = leaves().find(|&id| weight::stated(shown, id, key).is_none()) {
            advice.push(format!(
                "State it in braces, as in `{} {{ {}: 10 }}`.",
                crate::describe::written(&shown.things[id].name),
                crate::describe::written(key)
            ));
        }
        if leaves().any(|id| weight::stated(shown, id, key).is_some()) {
            advice.push(CHANGE_VALUE.to_owned());
        }
        advice.join(" ")
    } else {
        format!(
            "The file states other numbers: write {}.",
            numbers.join(" or ")
        )
    };
    on_show(
        show,
        "E0301",
        format!(
            "`show weight` sizes each box by the number `{key}`, and nothing states one above 0: {}. {instead}",
            listed(lacking)
        ),
    )
}

/// What only the drawn picture tells: the boxes with no room for a name
/// (N0302), and areas out of proportion (W0311).
fn drawn_weight(shown: &Model, show: &Show, key: &str) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    // `where` selects by the value of a fact and never by size, so the advice
    // says which fact to state.
    let line = area(show).map_or_else(
        || "show weight".to_owned(),
        |key| format!("show weight {{ {AREA}: {} }}", dial_field(key)),
    );
    let line = match show.depth {
        Some(depth) => format!("{line} at depth {depth}"),
        None => line,
    };
    let folded = crate::lens::folds(shown, &crate::lens::WEIGHT, show.depth).all();
    let (scene, error) = weight::picture(shown, key, &folded, crate::picture::STYLE);
    let named = |of: &[String]| {
        let mut labels = scene.shapes.iter().filter(|s| s.role == Role::Label);
        labels.any(|label| label.of == of)
    };
    let unnamed: Vec<String> = scene
        .shapes
        .iter()
        .filter(|s| matches!(s.role, Role::Thing | Role::Group) && !named(&s.of))
        .map(|s| format!("`{}`", s.of.join(", ")))
        .collect();
    if !unnamed.is_empty() {
        found.push(on_show(
            show,
            "N0302",
            format!(
                "The weight picture keeps each area in proportion, so these boxes are too small to hold their names: {}. `horsegirl describe` lists each with its number. To draw them larger, state a fact on each of them and on each thing inside them that this line draws, as in `{{ scale: small }}`, and add the line `{line} where scale is small`.",
                listed(&unnamed)
            ),
        ));
    }
    if error > ERROR_BOUND {
        found.push(on_show(
            show,
            "W0311",
            format!(
                "The numbers for `{key}` lie too far apart to draw in proportion: an area of this picture is wrong by more than 2 percent. State a fact on each thing that this line draws and on each group that holds it, `scale: large` or `scale: small`, and write two lines in place of this one: `{line} where scale is large` and `{line} where scale is small`."
            ),
        ));
    }
    found
}

/// The worst relative error of an area that the weight picture draws with no
/// warning.
const ERROR_BOUND: f64 = 0.02;

/// E0301: a `show` line whose lens needs facts that the file does not state.
/// The message names each missing fact, so the picture is never drawn empty
/// without a reason.
fn needs(model: &Model) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for show in &model.shows {
        let Some(lens) = crate::lens::find(&show.lens) else {
            continue;
        };
        let arg = show.arg.as_ref().map(|(_, name)| name.as_str());
        for need in lens.missing(model, arg) {
            // A line that names a story gets E0303 from `stories`, which
            // says how to add one, so the line gets one error and not two.
            if need == Need::Story && show.arg.is_some() {
                continue;
            }
            // `focuses` reads the name after `from`, and `owned` the key
            // after `by`, and each says what to write.
            // `weights` reads the key after `area`.
            if matches!(need, Need::Focus | Need::Owner | Need::Size) {
                continue;
            }
            let message = match need {
                Need::Links => match lens.solver {
                    crate::lens::Solver::Grid => format!(
                        "`show {}` marks each link in the cell of its pair, and this file has no link, so there is nothing to mark. Add a link with `->`, as in `Web app -> API gateway`.",
                        lens.name
                    ),
                    _ => format!(
                        "`show {}` orders things by their links, and this file has no link, so there is nothing to order. Add a link with `->`, as in `Web app -> API gateway`.",
                        lens.name
                    ),
                },
                Need::Story => format!(
                    "`show {}` draws a story, and this file has none. Add one with `story <name> {{ ... }}`.",
                    lens.name
                ),
                Need::Focus | Need::Owner | Need::Size => {
                    unreachable!("`focuses`, `owned` and `weights` report these")
                }
            };
            found.push(Diagnostic {
                code: "E0301",
                span: show.span.clone(),
                message,
                fix: None,
            });
        }
    }
    found
}

/// E0303: a `show` line of a lens that draws a story, whose name after `of`
/// is no story of the file. A file with no story gets the same code, with a
/// message that says how to add one. `needs` cannot say it, because it skips a
/// lens that the crate does not know yet. A line with no `of` in a file with a
/// story gets the code too, with a fix that names the first story: a picture
/// draws one story, and the line must say which.
fn stories(model: &Model) -> Vec<Diagnostic> {
    let names: Vec<String> = model
        .stories
        .iter()
        .map(|story| format!("`{}`", after_of(&story.name)))
        .collect();
    let mut found = Vec::new();
    for show in &model.shows {
        let draws_story = crate::suggest::draws_story(&show.lens);
        if draws_story && show.arg.is_none() {
            found.extend(unnamed_story(model, show));
            continue;
        }
        let (Some((_, name)), Some(span)) = (&show.arg, &show.arg_span) else {
            continue;
        };
        if !draws_story || model.stories.iter().any(|story| &story.name == name) {
            continue;
        }
        found.push(Diagnostic {
            code: "E0303",
            span: span.clone(),
            message: if names.is_empty() {
                format!(
                    "`{name}` is no story of this file, because this file has no story, so `show {}` has nothing to draw. Add a story with `story <name> {{ ... }}`, and write its name after `of`.",
                    show.lens
                )
            } else {
                format!(
                    "`{name}` is no story of this file, so `show {}` has nothing to draw. The stories of this file are: {}. Write one of them after `of`.",
                    show.lens,
                    names.join(", ")
                )
            },
            fix: None,
        });
    }
    found
}

/// The most edits between a name and a known name that a message calls the
/// closest. A name further from every known name is no typo.
pub(crate) const NEAR: usize = 2;

/// The most names that a message lists when no known name is near.
pub(crate) const LISTED: usize = 8;

/// E0307: a `show` line of a lens that draws around a focus, such as
/// `rings`, whose focus is no thing of the picture: the line names none, the
/// name after `from` is no thing of the file, or the `where` clause leaves it
/// out. The message names the closest thing within [`NEAR`] edits, and the
/// fix writes it, or else lists the things. The fix
/// is suggested, because only the writer knows which thing is the centre. A
/// line with no name gets a fix that adds the thing with the most links.
fn focuses(model: &Model) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for show in &model.shows {
        let Some(lens) = crate::lens::find(&show.lens) else {
            continue;
        };
        if !lens.needs.contains(&Need::Focus) {
            continue;
        }
        let shown = crate::lens::shown(model, Some(show));
        // A clause that selects no thing gets E0304 from `selects`.
        if show.select.is_some() && shown.things.is_empty() {
            continue;
        }
        let names: Vec<&str> = shown.things.iter().map(|t| t.name.as_str()).collect();
        let Some((name, span)) = show
            .arg
            .as_ref()
            .map(|(_, name)| name)
            .zip(show.arg_span.clone())
        else {
            found.push(no_focus(&shown, show));
            continue;
        };
        if names.contains(&name.as_str()) {
            continue;
        }
        let written = crate::describe::written(name);
        let closest = names
            .iter()
            .enumerate()
            .min_by_key(|&(at, other)| (distance(name, other), at))
            .map(|(_, other)| *other)
            .filter(|other| distance(name, other) <= NEAR);
        let dropped = model.things.iter().any(|t| &t.name == name);
        let cause = match (&show.select, dropped) {
            (Some(select), true) => format!(
                "`{written}` does not state `{}: {}`, and `where` leaves it out of the picture",
                select.fact.key,
                crate::describe::written(&select.fact.value)
            ),
            _ => format!("`{written}` is no thing of this file"),
        };
        if names.is_empty() {
            found.push(Diagnostic {
                code: "E0307",
                span,
                message: format!(
                    "`{written}` is no thing of this file, because this file has no thing. `show {}` draws around one thing. Add a link, as in `Web app -> Payments`, and write a thing after `from`.",
                    lens.name
                ),
                fix: None,
            });
            continue;
        }
        // A name far from every thing is no typo, so the message lists the
        // things and the writer chooses.
        let Some(closest) = closest else {
            let listed: Vec<String> = names
                .iter()
                .take(LISTED)
                .map(|name| format!("`{}`", after_of(name)))
                .collect();
            let more = if names.len() > LISTED { ", ..." } else { "" };
            found.push(Diagnostic {
                code: "E0307",
                span,
                message: format!(
                    "{cause}, so `show {}` has no centre. The things of the picture are: {}{more}. Write one of them after `from`.",
                    lens.name,
                    listed.join(", ")
                ),
                fix: None,
            });
            continue;
        };
        let instead = after_of(closest);
        found.push(Diagnostic {
            code: "E0307",
            span: span.clone(),
            message: format!(
                "{cause}, so `show {}` has no centre. The closest thing is `{instead}`. Write a thing of the picture after `from`.",
                lens.name
            ),
            fix: Some(Fix {
                confidence: Confidence::Suggested,
                description: format!("Replace `{written}` with `{instead}`."),
                edits: vec![Edit {
                    span,
                    text: instead,
                }],
            }),
        });
    }
    found
}

/// E0307 for a `show` line of a lens that draws around a focus, with no
/// `from`. The fix adds `from` and the thing of `shown` with the most links,
/// the first in the file of equal things.
fn no_focus(shown: &Model, show: &Show) -> Diagnostic {
    let mut links = vec![0_usize; shown.things.len()];
    for link in &shown.links {
        links[link.from] += 1;
        if link.to != link.from {
            links[link.to] += 1;
        }
    }
    let busiest = (0..shown.things.len()).min_by_key(|&t| (std::cmp::Reverse(links[t]), t));
    let Some(busiest) = busiest else {
        return Diagnostic {
            code: "E0307",
            span: show.span.clone(),
            message: format!(
                "`show {}` draws around one thing, and this file has no thing. Add a link, as in `Web app -> Payments`, and write `show {} from Payments`.",
                show.lens, show.lens
            ),
            fix: None,
        };
    };
    let written = after_of(&shown.things[busiest].name);
    Diagnostic {
        code: "E0307",
        span: show.span.clone(),
        message: format!(
            "`show {}` draws around one thing, and this line names none. Write the thing at the centre after `from`, as in `show {} from {written}`.",
            show.lens, show.lens
        ),
        fix: Some(Fix {
            confidence: Confidence::Suggested,
            description: format!("Add `from {written}` after `{}`.", show.lens),
            edits: vec![Edit {
                span: show.span.end..show.span.end,
                text: format!(" from {written}"),
            }],
        }),
    }
}

/// A name after `of` ends before a word that starts a clause, such as
/// `where`, so a name that holds one is written in quotes there.
fn after_of(name: &str) -> String {
    if crate::format::starts_clause(name) && crate::format::bare(name) {
        format!("\"{name}\"")
    } else {
        crate::describe::written(name)
    }
}

/// E0309: a `show` line of a lens that draws a box for each value of a key,
/// such as `seams`, whose drawn things state fewer than two values of the
/// key: the key after `by`, or `owner`. The box of no value does not count,
/// and a group with no link of its own is not drawn, so its value does not
/// count either (ADR-279). With one value there is nothing to compare.
///
/// The message says what to write:
///
/// - A word after `of`, `from` or `by` that is no key of the file but a
///   value of one gets `by` and that key. A word that is a thing gets
///   `rings from` that thing. Each fix replaces the clause, keyword and all.
/// - A key within [`NEAR`] edits of a key of the file gets that key. A key
///   further from every key gets the list of keys.
/// - A line with no `by` in a file with no `owner` and one key gets `by`
///   and that key.
/// - A `where` clause that leaves fewer than two values, where the file
///   has two, points at the clause.
/// - Otherwise the message names the drawn things that state no value and
///   shows a fact to add. No fix is safe there, because only the writer
///   knows who owns what.
///
/// Every fix is suggested, because the writer may have meant another key.
fn owned(source: &str, model: &Model) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for show in &model.shows {
        let Some(lens) = crate::lens::find(&show.lens) else {
            continue;
        };
        let arg = show.arg.as_ref().map(|(_, name)| name.as_str());
        let Some(key) = lens.grouped_by(arg) else {
            continue;
        };
        let shown = crate::lens::shown(model, Some(show));
        // A clause that selects no thing gets E0304 from `selects`.
        if show.select.is_some() && shown.things.is_empty() {
            continue;
        }
        if crate::lens::seams_values(&shown, key).len() >= 2 {
            continue;
        }
        found.push(
            no_key(source, model, show, key)
                .or_else(|| no_by(model, show, key))
                .or_else(|| selected_out(source, model, show, key))
                .unwrap_or_else(|| too_few_values(model, &shown, show, key)),
        );
    }
    found
}

/// E0309 for a word after `of`, `from` or `by` that no thing of the file
/// states as a key, and that is a value, a thing or a typo of a key.
fn no_key(source: &str, model: &Model, show: &Show, key: &str) -> Option<Diagnostic> {
    let ((word, _), span) = show.arg.as_ref().zip(show.arg_span.clone())?;
    let keys = model.keys();
    if keys.contains(&key) {
        return None;
    }
    let lens = &show.lens;
    // The keyword before the name, so a fix replaces the whole clause. A
    // name that the source does not hold right after its keyword gets no
    // fix rather than a wrong one.
    let before = source.get(..span.start).map(str::trim_end);
    let clause = before
        .filter(|before| before.ends_with(word.as_str()))
        .map(|before| before.len() - word.len()..span.end);
    let suggested = |description: String, span: Range<usize>, text: String| Fix {
        confidence: Confidence::Suggested,
        description,
        edits: vec![Edit { span, text }],
    };
    let written = crate::describe::written(key);
    let owning = keys.iter().find(|other| model.values(other).contains(&key));
    if let Some(owning) = owning {
        let by = format!("by {}", after_of(owning));
        return Some(Diagnostic {
            code: "E0309",
            span: span.clone(),
            message: format!(
                "`{written}` is a value of the key `{owning}`, and `show {lens}` takes a key: it draws a box for each value of that key. Write `{by}`."
            ),
            fix: clause.map(|clause| {
                suggested(
                    format!("Replace `{word} {written}` with `{by}`."),
                    clause,
                    by.clone(),
                )
            }),
        });
    }
    if model.find(key).is_some() {
        let from = format!("from {}", after_of(key));
        return Some(Diagnostic {
            code: "E0309",
            span: span.clone(),
            message: format!(
                "`{written}` is a thing, and `show {lens}` takes a key after `by`, such as `owner`. To draw the things around `{written}`, write `show rings {from}`."
            ),
            // Two edits, so a clause between the lens and the name stays. A
            // clause that already reads `from <thing>` keeps its text.
            fix: clause.map(|clause| {
                let lens_word = Edit {
                    span: show.span.clone(),
                    text: "rings".to_owned(),
                };
                if source.get(clause.clone()) == Some(from.as_str()) {
                    return Fix {
                        confidence: Confidence::Suggested,
                        description: format!("Replace `{lens}` with `rings`."),
                        edits: vec![lens_word],
                    };
                }
                Fix {
                    confidence: Confidence::Suggested,
                    description: format!(
                        "Replace `{lens}` with `rings`, and `{word} {written}` with `{from}`."
                    ),
                    edits: vec![
                        lens_word,
                        Edit {
                            span: clause,
                            text: from.clone(),
                        },
                    ],
                }
            }),
        });
    }
    let closest = keys
        .iter()
        .enumerate()
        .min_by_key(|&(at, other)| (distance(key, other), at))
        .map(|(_, other)| *other)
        .filter(|other| distance(key, other) <= NEAR);
    if let Some(closest) = closest {
        let instead = after_of(closest);
        return Some(Diagnostic {
            code: "E0309",
            span: span.clone(),
            message: format!(
                "No thing states a fact with the key `{written}`, so `show {lens}` has no value to draw a box for. The closest key of this file is `{closest}`. Write it after `{word}`."
            ),
            fix: Some(suggested(
                format!("Replace `{written}` with `{instead}`."),
                span,
                instead,
            )),
        });
    }
    None
}

/// E0309 for a line with no `by`, in a file that states no `key` and has
/// one key: the fix writes `by` and that key.
fn no_by(model: &Model, show: &Show, key: &str) -> Option<Diagnostic> {
    let keys = model.keys();
    if show.arg.is_some() || keys.contains(&key) {
        return None;
    }
    let [only] = keys.as_slice() else {
        return None;
    };
    let lens = &show.lens;
    let by = format!("by {}", after_of(only));
    Some(Diagnostic {
        code: "E0309",
        span: show.span.clone(),
        message: format!(
            "`show {lens}` alone draws a box for each value of `{key}`, and no thing states `{key}`. The one key of this file is `{only}`: write `show {lens} {by}`."
        ),
        fix: Some(Fix {
            confidence: Confidence::Suggested,
            description: format!("Add `{by}` after `{lens}`."),
            edits: vec![Edit {
                span: show.span.end..show.span.end,
                text: format!(" {by}"),
            }],
        }),
    })
}

/// E0309 for a `where` clause that leaves fewer than two values of `key`,
/// when the picture without it has two. The message points at the clause.
fn selected_out(source: &str, model: &Model, show: &Show, key: &str) -> Option<Diagnostic> {
    let select = show.select.as_ref()?;
    let all = crate::lens::seams_values(model, key);
    if all.len() < 2 {
        return None;
    }
    let shown = crate::lens::shown(model, Some(show));
    let left = crate::lens::seams_values(&shown, key);
    let before = source.get(..select.key.start).map(str::trim_end);
    let start = before
        .filter(|before| before.ends_with("where"))
        .map_or(select.key.start, |before| before.len() - "where".len());
    let fact = format!(
        "{}: {}",
        select.fact.key,
        crate::describe::written(&select.fact.value)
    );
    let values: Vec<String> = all
        .iter()
        .map(|v| format!("`{}`", crate::describe::written(v)))
        .collect();
    let kept = match left.as_slice() {
        [] => format!("no value of `{key}`"),
        [one] => format!(
            "only the value `{}` of `{key}`",
            crate::describe::written(one)
        ),
        _ => unreachable!("`owned` reports fewer than two values"),
    };
    Some(Diagnostic {
        code: "E0309",
        span: start..select.value.end,
        message: format!(
            "The `where` clause keeps the things that state `{fact}`, and they state {kept}, so `show {}` has nothing to compare. Without the clause the picture has {}. Remove the clause, or select by a fact that two values of `{key}` share.",
            show.lens,
            values.join(", ")
        ),
        fix: None,
    })
}

/// E0309 that names the drawn things with no value of `key`, and shows a
/// fact to add. The example copies a value that the file states and the
/// picture lacks, such as the value of a group, so an agent does not invent
/// an owner when the file names one.
fn too_few_values(model: &Model, shown: &Model, show: &Show, key: &str) -> Diagnostic {
    let drawn = crate::lens::seams_drawn(shown);
    let own = crate::lens::own_values(shown, key);
    let values = crate::lens::seams_values(shown, key);
    let things = || (0..shown.things.len()).filter(|&t| drawn[t]);
    let without: Vec<&str> = things()
        .filter(|&t| own[t].is_none())
        .map(|t| shown.things[t].name.as_str())
        .collect();
    let mut listed: Vec<String> = without
        .iter()
        .take(LISTED)
        .map(|name| format!("`{}`", crate::describe::written(name)))
        .collect();
    if without.len() > LISTED {
        listed.push("...".to_owned());
    }
    let written = crate::describe::written(key);
    let states = match values.as_slice() {
        [] => format!("state no value of `{written}`"),
        [one] => format!(
            "state only one value of `{written}`, `{}`",
            crate::describe::written(one)
        ),
        _ => unreachable!("`owned` reports fewer than two values"),
    };
    let none = if listed.is_empty() {
        String::new()
    } else {
        format!(" These things state none: {}.", listed.join(", "))
    };
    let keys = model.keys();
    let keys = if keys.is_empty() || keys.contains(&key) {
        String::new()
    } else {
        let quoted: Vec<String> = keys.iter().map(|k| format!("`{k}`")).collect();
        format!(" The keys of this file are: {}.", quoted.join(", "))
    };
    // A group that states the key and has no link is not drawn, and only
    // `owner` passes to its parts. Saying so spares an agent a puzzle.
    let groups: Vec<String> = (0..shown.things.len())
        .filter(|&t| key != "owner" && !drawn[t] && own[t].is_some())
        .take(LISTED)
        .map(|t| format!("`{}`", crate::describe::written(&shown.things[t].name)))
        .collect();
    let groups = match groups.as_slice() {
        [] => String::new(),
        [one] => format!(
            " The group {one} states `{written}` and has no link of its own, so the picture does not draw it, and of the facts of a group only `owner` passes to its parts."
        ),
        _ => format!(
            " The groups {} state `{written}` and have no link of their own, so the picture does not draw them, and of the facts of a group only `owner` passes to its parts.",
            groups.join(", ")
        ),
    };
    let example_value = model
        .values(key)
        .into_iter()
        .find(|value| !values.contains(value))
        .map_or_else(|| "Team".to_owned(), crate::describe::written);
    let example_thing = without
        .first()
        .copied()
        .or_else(|| things().next().map(|t| shown.things[t].name.as_str()))
        .map_or_else(|| "Payments".to_owned(), crate::describe::written);
    let span = show.arg_span.clone().unwrap_or_else(|| show.span.clone());
    Diagnostic {
        code: "E0309",
        span,
        message: format!(
            "`show {}` draws a box for each value of `{written}` and the links between them, and the things of the picture {states}, so the picture has nothing to compare. It needs two values; a thing with none goes in the box `{}`, which does not count.{none}{groups}{keys} Add the fact in braces, as in `{example_thing} {{ {written}: {example_value} }}`.",
            show.lens,
            crate::lens::no_value_lane(key, values.iter().copied()),
        ),
        fix: None,
    }
}

/// E0303 for a `show` line of a story lens with no `of`, when the file has
/// a story. A file with no story gets E0301 from `needs` instead. The fix adds
/// `of` and the first story that has a step after the lens name, because a
/// story with no step gives E0301. It is safe when the file has one story, and
/// an agent decides when it has more.
fn unnamed_story(model: &Model, show: &Show) -> Option<Diagnostic> {
    let first = model
        .stories
        .iter()
        .find(|story| !story.steps.is_empty())
        .or_else(|| model.stories.first())?;
    let written = after_of(&first.name);
    let names: Vec<String> = model
        .stories
        .iter()
        .map(|story| format!("`{}`", after_of(&story.name)))
        .collect();
    let confidence = if names.len() == 1 {
        Confidence::Safe
    } else {
        Confidence::Suggested
    };
    Some(Diagnostic {
        code: "E0303",
        span: show.span.clone(),
        message: format!(
            "`show {}` draws one story, and this line names none. The stories of this file are: {}. Write `show {} of {written}`.",
            show.lens,
            names.join(", "),
            show.lens
        ),
        fix: Some(Fix {
            confidence,
            description: format!("Add `of {written}` after `{}`.", show.lens),
            edits: vec![Edit {
                span: show.span.end..show.span.end,
                text: format!(" of {written}"),
            }],
        }),
    })
}

/// E0304: a `where` clause whose field no thing states, or whose value no
/// thing states for that field. The picture would be empty, so the message
/// lists the fields, or the values of the field, that the file has.
fn selects(model: &Model) -> Vec<Diagnostic> {
    // Each text is written as the language reads it, so a listed value that
    // needs quotes keeps them and can be pasted after `where`.
    let list = |texts: &[&str]| {
        let quoted: Vec<String> = texts
            .iter()
            .map(|text| format!("`{}`", crate::describe::written(text)))
            .collect();
        quoted.join(", ")
    };
    let keys = model.keys();
    let mut found = Vec::new();
    for show in &model.shows {
        let Some(select) = &show.select else {
            continue;
        };
        let (key, value) = (&select.fact.key, &select.fact.value);
        let values = model.values(key);
        let written = crate::describe::written(value);
        let (span, message) = if keys.is_empty() {
            (
                select.key.clone(),
                format!(
                    "`where {key} is {written}` selects the things that state the fact `{key}: {written}`, and this file states no fact. Add one in braces, as in `Payments {{ owner: Commerce }}`, or remove the clause."
                ),
            )
        } else if values.is_empty() {
            (
                select.key.clone(),
                format!(
                    "No thing states a fact with the key `{key}`, so `where` selects nothing. The fields of this file are: {}. Write one of them.",
                    list(&keys)
                ),
            )
        } else if !values.contains(&value.as_str()) {
            (
                select.value.clone(),
                format!(
                    "No thing states `{key}: {written}`, so `where` selects nothing. The values of `{key}` in this file are: {}. Write one of them.",
                    list(&values)
                ),
            )
        } else {
            continue;
        };
        found.push(Diagnostic {
            code: "E0304",
            span,
            message,
            fix: None,
        });
    }
    found
}

/// A `show` line of a drawn lens that draws a story, whose story has no step
/// to draw. A story with no step gets E0301, because the file states no fact
/// for the picture. A `where` clause that keeps no step gets E0304 at the
/// clause, because a step is drawn only when the clause keeps both of its
/// things. A clause that selects no thing at all gets
/// E0304 from `selects` already, so it gets no second error here.
fn empty_stories(model: &Model) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for show in &model.shows {
        let Some(lens) = crate::lens::find(&show.lens) else {
            continue;
        };
        let Some((_, name)) = &show.arg else {
            continue;
        };
        if !lens.needs.contains(&Need::Story) {
            continue;
        }
        let Some(story) = model.stories.iter().find(|story| &story.name == name) else {
            continue;
        };
        let written = crate::describe::written(name);
        if story.steps.is_empty() {
            found.push(Diagnostic {
                code: "E0301",
                span: show.arg_span.clone().unwrap_or_else(|| show.span.clone()),
                message: format!(
                    "`show {}` draws the steps of the story `{written}`, and that story has no step, so the picture would be empty. Add a step inside its braces, as in `Web app -> API gateway: sign in`.",
                    lens.name
                ),
                fix: None,
            });
            continue;
        }
        let Some(select) = &show.select else {
            continue;
        };
        let (key, value) = (&select.fact.key, &select.fact.value);
        if !model.values(key).contains(&value.as_str()) {
            continue;
        }
        let shown = crate::lens::shown(model, Some(show));
        let clause = crate::describe::written(value);
        if shown.stories.iter().any(|story| !story.steps.is_empty()) {
            continue;
        }
        found.push(Diagnostic {
            code: "E0304",
            span: select.key.start..select.value.end,
            message: format!(
                "`where {key} is {clause}` keeps no step of the story `{written}`, so the picture would be empty. A step is drawn when both of its things state `{key}: {clause}`. Remove the clause, or write a value that both ends of a step state."
            ),
            fix: None,
        });
    }
    found
}

/// W0221: a thing in the story of a lanes picture that states no value of
/// the fact on y, such as `owner`. The picture puts it in the lane
/// `no owner`, so the handoffs to it are not the handoffs of an owner. The
/// warning lists every such thing of the picture once, at its `show` line.
fn no_lane(model: &Model) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for show in &model.shows {
        let Some(lens) = crate::lens::find(&show.lens).filter(|lens| lens.pins_steps()) else {
            continue;
        };
        let Some(Field::Fact(key)) = lens.field(Channel::Y) else {
            continue;
        };
        let shown = crate::lens::shown(model, Some(show));
        let Some(story) = shown.stories.first() else {
            continue;
        };
        let mut missing: Vec<ThingId> = Vec::new();
        for step in &story.steps {
            let link = &shown.links[step.link];
            for thing in [link.from, link.to] {
                let states = shown.things[thing].facts.iter().any(|f| f.key == key);
                if !states && !missing.contains(&thing) {
                    missing.push(thing);
                }
            }
        }
        let Some(&first) = missing.first() else {
            continue;
        };
        let names: Vec<String> = missing
            .iter()
            .map(|&thing| format!("`{}`", crate::describe::written(&shown.things[thing].name)))
            .collect();
        let stated: Vec<&str> = shown
            .things
            .iter()
            .flat_map(|thing| &thing.facts)
            .filter(|fact| fact.key == key)
            .map(|fact| fact.value.as_str())
            .collect();
        // The picture draws only the things of the story steps, so only they
        // can make the lane take a longer name.
        let drawn = story.steps.iter().flat_map(|step| {
            let link = &shown.links[step.link];
            [link.from, link.to]
        });
        let drawn_values = drawn
            .flat_map(|thing| &shown.things[thing].facts)
            .filter(|fact| fact.key == key)
            .map(|fact| fact.value.as_str());
        let lane = crate::lens::no_value_lane(key, drawn_values);
        // The example copies a value that the file states, so an agent does
        // not invent an owner.
        // It is written as a file writes it, so a value such as `Sales, EU`
        // stays one value when an agent pastes the line.
        let example = stated.first().map_or_else(
            || "Name".to_owned(),
            |value| crate::describe::written(value),
        );
        let who = if missing.len() == 1 {
            "this thing of the story states no"
        } else {
            "these things of the story state no"
        };
        let goes = if missing.len() == 1 {
            "It goes"
        } else {
            "They go"
        };
        found.push(Diagnostic {
            code: "W0221",
            span: show.span.clone(),
            message: format!(
                "`show {}` draws a lane for each `{key}`, and {who} `{key}`: {}. {goes} in the lane `{lane}`. Add the fact in braces, as in `{} {{ {key}: {example} }}`.",
                lens.name,
                names.join(", "),
                crate::describe::written(&shown.things[first].name),
            ),
            fix: None,
        });
    }
    found
}

/// N0301: a lanes picture wider than [`crate::lens::LANES_WIDTH`]. Each step
/// adds a box to the right, so the cure is a shorter story. The note names
/// the last step of the longest start of the story that fits, so the writer
/// knows where to split.
fn wide_lanes(model: &Model) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for show in &model.shows {
        let Some(lens) = crate::lens::find(&show.lens).filter(|lens| lens.pins_steps()) else {
            continue;
        };
        let mut shown = crate::lens::shown(model, Some(show));
        let width =
            |shown: &Model| crate::lens::draw(shown, lens, show.depth, crate::picture::STYLE).width;
        let wide = width(&shown);
        if wide <= crate::lens::LANES_WIDTH {
            continue;
        }
        let story = shown.stories[0].clone();
        let fits = split_point(story.steps.len(), |kept| {
            shown.stories[0].steps = story.steps[..kept].to_vec();
            width(&shown) <= crate::lens::LANES_WIDTH
        });
        let cure = match fits {
            Some(kept) => {
                let first = story.steps[0].number;
                let last = story.steps[kept - 1].number;
                format!(
                    "Split the story: steps {first} to {last} fit in one picture. Move the steps after step {last} into a new story, and give it a `show lanes of` line of its own."
                )
            }
            None => "Even its first step is too wide. Shorten the names of its things and the labels of its steps.".to_owned(),
        };
        found.push(Diagnostic {
            code: "N0301",
            span: show.span.clone(),
            message: format!(
                "The `lanes` picture of the story `{}` is {wide:.0} px wide, and a lanes picture stays within {:.0} px, because each step adds a box to the right. {cure}",
                crate::describe::written(&story.name),
                crate::lens::LANES_WIDTH,
            ),
            fix: None,
        });
    }
    found
}

/// The number of steps that N0301 keeps in one picture, for a story of
/// `steps` steps that is too wide. The search runs from one step forward and
/// stops at the first start whose next step is too wide. A layout costs more
/// than linear time in the steps, so a search from the long end made check
/// slow on the long stories that give the note. The start it names fits and
/// the next step does not, with no need for the widths to grow with each
/// step. A start of one step can be too wide when its names or its label are
/// long, and then no split helps and the result is `None`.
fn split_point(steps: usize, mut fits: impl FnMut(usize) -> bool) -> Option<usize> {
    match (1..steps).find(|&kept| !fits(kept)) {
        Some(1) => None,
        Some(wide) => Some(wide - 1),
        None => steps.checked_sub(1).filter(|&kept| kept > 0),
    }
}

/// The most groups that N0300 names as open. A file with more lists the rest
/// as a count, so the note stays short.
const OPEN_NAMED: usize = 10;

/// N0300: a picture with more boxes than the budget of its lens, so it folds
/// groups. A file with no `show` line draws as flow, and its note points at
/// the start of the file.
fn budgets(model: &Model) -> Vec<Diagnostic> {
    let pictures: Vec<Option<&Show>> = if model.shows.is_empty() {
        vec![None]
    } else {
        model.shows.iter().map(Some).collect()
    };
    let mut found = Vec::new();
    for show in pictures {
        let Some(lens) = crate::lens::find(show.map_or("flow", |show| show.lens.as_str())) else {
            continue;
        };
        let span = show.map_or(0..0, |show| show.span.clone());
        let model = &crate::lens::shown(model, show);
        let name = |&(group, inside): &(ThingId, usize)| {
            format!("`{}` ({inside} things)", model.things[group].name)
        };
        let folds = crate::lens::folds(model, lens, show.and_then(|show| show.depth));
        if folds.budget.is_empty() {
            continue;
        }
        let folded: Vec<String> = folds.budget.iter().map(name).collect();
        let mut open: Vec<String> = folds.open.iter().take(OPEN_NAMED).map(name).collect();
        if folds.open.len() > OPEN_NAMED {
            open.push(format!("{} more", folds.open.len() - OPEN_NAMED));
        }
        let open = if open.is_empty() {
            String::new()
        } else {
            format!(" It keeps open: {}.", open.join(", "))
        };
        // With one top-level thing, `at depth 1` draws one box, so the note
        // does not offer it.
        let top = model.things.iter().filter(|t| t.parent.is_none()).count();
        let depth_hint = if top > 1 {
            format!(
                " `show {} at depth 1` folds every top-level group.",
                lens.name
            )
        } else {
            String::new()
        };
        found.push(Diagnostic {
            code: "N0300",
            span,
            message: format!(
                "The `{}` picture would draw {} boxes, and it draws at most {}. It folds the largest groups, inner groups first, into one box each: {}.{open} To see inside a folded group, draw it from a file that holds that group and its links.{depth_hint}",
                lens.name,
                folds.boxes,
                lens.budget,
                folded.join(", "),
            ),
            fix: None,
        });
    }
    found
}

/// The number of edits between two names: a character added, removed or
/// changed, or two neighbours swapped. A swap is one edit because it is the
/// most common slip of the fingers.
pub(crate) fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    // Three rows of the optimal string alignment table.
    let mut before: Vec<usize> = Vec::new();
    let mut last: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut row = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            row[j] = (last[j] + 1).min(row[j - 1] + 1).min(last[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                row[j] = row[j].min(before[j - 2] + 1);
            }
        }
        before = std::mem::replace(&mut last, row);
    }
    last[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every pair of words of up to four letters, one of them two bytes long.
    #[test]
    fn one_edit_holds_exactly_when_the_distance_is_one() {
        let mut words = vec![String::new()];
        for from in 0..121 {
            for letter in ['a', 'b', 'é'] {
                words.push(format!("{}{letter}", words[from]));
            }
        }
        for a in &words {
            for b in &words {
                assert_eq!(one_edit(a, b), distance(a, b) == 1, "{a} {b}");
            }
        }
    }

    #[test]
    fn distance_counts_one_edit_of_each_kind() {
        assert_eq!(distance("Payments", "Payments"), 0);
        assert_eq!(distance("Paymnts", "Payments"), 1);
        assert_eq!(distance("Paymentss", "Payments"), 1);
        assert_eq!(distance("Paymants", "Payments"), 1);
        assert_eq!(distance("Paymetns", "Payments"), 1);
        assert_eq!(distance("Paymts", "Payments"), 2);
        assert_eq!(distance("Café", "Cafe"), 1);
    }

    /// Runs [`split_point`] on a story of `steps` steps whose starts fit up to
    /// `last` steps, and gives the result with the number of layouts it made.
    fn split_with_layouts(steps: usize, last: usize) -> (Option<usize>, usize) {
        let mut layouts = 0;
        let kept = split_point(steps, |kept| {
            layouts += 1;
            kept <= last
        });
        (kept, layouts)
    }

    #[test]
    fn the_split_point_lays_out_only_the_starts_up_to_the_first_that_is_too_wide() {
        // A search from the long end made 545 layouts here.
        assert_eq!(split_with_layouts(550, 5), (Some(5), 6));
        assert_eq!(split_with_layouts(22, 11), (Some(11), 12));
        assert_eq!(split_with_layouts(22, 0), (None, 1));
        // Every proper start fits, and only the whole story is too wide.
        assert_eq!(split_with_layouts(22, 21), (Some(21), 21));
        assert_eq!(split_with_layouts(1, 0), (None, 0));
    }

    #[test]
    fn no_two_lenses_are_within_two_edits() {
        // The safe fix for a lens rests on this.
        for a in LENSES {
            for b in LENSES.iter().filter(|b| *b != a) {
                assert!(distance(a, b) > 2, "{a} and {b}");
            }
        }
    }
}
