//! Writes a horsegirl file as Mermaid, for a host that renders Mermaid and
//! not horsegirl, such as a README on GitHub.
//!
//! The flow lens becomes a `flowchart` and the sequence lens a
//! `sequenceDiagram`. Every thing gets the id `n1` to `nN` in the order of the
//! model, and its name is the label. A rule, a fact, a citation and a `show`
//! clause have no Mermaid form: each gives a warning that names its line, and
//! the block leaves it out.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::ops::Range;

use crate::diagnostic::Diagnostic;
use crate::model::{Model, Show, ThingId, lower, text};
use crate::syntax::{Element, Node, NodeKind, parse};

/// One Mermaid block: the text of one `show` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The lens name, and `-2`, `-3` after it when an earlier `show` line has
    /// the same lens, as a picture is labelled.
    pub label: String,
    /// The Mermaid text, which ends in a line feed.
    pub text: String,
}

/// The Mermaid blocks of a file, and what they leave out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blocks {
    pub blocks: Vec<Block>,
    /// The warnings, with spans into the horsegirl source.
    pub diagnostics: Vec<Diagnostic>,
}

/// The Mermaid blocks of `source`, a file with no error: one for each `show`
/// line, or one flow block when it has none.
///
/// # Errors
///
/// `E0601` when a `show` line names a lens with no Mermaid form, or a
/// `sequence` with no story to draw.
pub fn blocks(source: &str) -> Result<Blocks, Diagnostic> {
    let parsed = parse(source);
    let model = lower(&parsed.tree);
    let mut found = Found::default();
    found.walk(&parsed.tree);
    let mut diagnostics = Vec::new();
    for span in found.rules {
        let text = source[span.clone()].trim();
        diagnostics.push(warning(
            span,
            format!(
                "`{text}` is a `-x` rule, and Mermaid has no form for a link that must not exist, so the Mermaid block leaves it out. Keep the rule in the horsegirl file, and state it in words beside the picture when its reader needs it."
            ),
        ));
    }
    // Only the flowchart writer puts a `note` into a label.
    let flow_drawn = model.shows.is_empty() || model.shows.iter().any(|show| show.lens == "flow");
    for span in found.facts {
        let text = source[span.clone()].trim();
        let is_note = text
            .split(':')
            .next()
            .is_some_and(|key| key.trim() == "note");
        if is_note && flow_drawn {
            continue;
        }
        diagnostics.push(warning(
            span,
            format!(
                "`{text}` is a fact, and Mermaid has no form for one, so the Mermaid block leaves it out. Keep the fact in the horsegirl file; `draw --to svg` shows an `owner` as a colour."
            ),
        ));
    }
    for span in found.cites {
        let text = source[span.clone()].trim();
        diagnostics.push(warning(
            span,
            format!(
                "`{text}` is a citation, and Mermaid has no form for one, so the Mermaid block leaves it out. Keep the citation in the horsegirl file, and state the evidence beside the picture when its reader needs it."
            ),
        ));
    }
    let edges = edges(&model, &found.links);
    let flow = Show {
        lens: "flow".to_owned(),
        arg: None,
        arg_span: None,
        depth: None,
        select: None,
        span: 0..0,
    };
    let shows = if model.shows.is_empty() {
        std::slice::from_ref(&flow)
    } else {
        model.shows.as_slice()
    };
    let mut blocks: Vec<Block> = Vec::new();
    for show in shows {
        let text = match show.lens.as_str() {
            "flow" => flowchart(&model, &edges, &found.heads),
            "sequence" => sequence(&model, show)?,
            lens => {
                return Err(error(
                    show.span.clone(),
                    format!(
                        "`show {lens}` has no Mermaid form. `draw --to mermaid` writes the flow and sequence lenses. Change the `show` line to `show flow`, or to `show sequence of` and a story."
                    ),
                ));
            }
        };
        if show.depth.is_some() {
            diagnostics.push(clause(source, show, "at depth"));
        }
        if show.select.is_some() {
            diagnostics.push(clause(source, show, "where"));
        }
        let same = blocks
            .iter()
            .filter(|block| block.label.split('-').next() == Some(show.lens.as_str()))
            .count();
        let label = if same == 0 {
            show.lens.clone()
        } else {
            format!("{}-{}", show.lens, same + 1)
        };
        blocks.push(Block { label, text });
    }
    diagnostics.sort_by_key(|d| d.span.start);
    Ok(Blocks {
        blocks,
        diagnostics,
    })
}

fn warning(span: Range<usize>, message: String) -> Diagnostic {
    Diagnostic {
        code: "W0602",
        span,
        message,
        fix: None,
    }
}

fn error(span: Range<usize>, message: String) -> Diagnostic {
    Diagnostic {
        code: "E0601",
        span,
        message,
        fix: None,
    }
}

/// The warning for a clause of a `show` line that a Mermaid block cannot
/// follow, because Mermaid draws every thing it is given.
fn clause(source: &str, show: &Show, words: &str) -> Diagnostic {
    let line_start = source[..show.span.start].rfind('\n').map_or(0, |at| at + 1);
    let line_end = source[show.span.end..]
        .find('\n')
        .map_or(source.len(), |at| show.span.end + at);
    let span = line_start..line_end;
    let text = source[span.clone()].trim().to_owned();
    warning(
        span,
        format!(
            "`{text}` has a `{words}` clause, and a Mermaid block draws every thing of the lens, so the block does not follow it. Remove the clause, or draw the picture with `--to svg`."
        ),
    )
}

/// The statements of the tree that a Mermaid block writes or leaves out, in
/// source order.
#[derive(Default)]
struct Found<'a, 's> {
    /// Each link statement, outside a story or in one.
    links: Vec<&'a Node<'s>>,
    /// The bytes of each `-x` rule.
    rules: Vec<Range<usize>>,
    /// The bytes of each `key: value`.
    facts: Vec<Range<usize>>,
    /// The bytes of each `@ path:line` on a link or a names line. A rule or a
    /// fact is left out whole, so its citation gets no warning of its own.
    cites: Vec<Range<usize>>,
    /// The first byte of each name that braces follow.
    heads: Vec<usize>,
}

impl<'a, 's> Found<'a, 's> {
    /// Visits the lines that the model lowers: an `Error` node states nothing,
    /// and a `show` line holds a `where` fact that is no fact of a thing.
    fn walk(&mut self, node: &'a Node<'s>) {
        for element in &node.children {
            let Element::Node(inner) = element else {
                continue;
            };
            match inner.kind {
                NodeKind::Link => {
                    self.links.push(inner);
                    self.cite(inner);
                }
                NodeKind::Rule => self.rules.extend(span(inner)),
                NodeKind::Fact => self.facts.extend(span(inner)),
                NodeKind::Error | NodeKind::Show => {}
                NodeKind::Things => {
                    if inner
                        .children
                        .iter()
                        .any(|e| matches!(e, Element::Node(block) if block.kind == NodeKind::Block))
                    {
                        self.heads.extend(names(inner).map(|span| span.start));
                    }
                    self.cite(inner);
                    self.walk(inner);
                }
                _ => self.walk(inner),
            }
        }
    }

    fn cite(&mut self, line: &Node<'s>) {
        for element in &line.children {
            if let Element::Node(cite) = element
                && cite.kind == NodeKind::Cite
            {
                self.cites.extend(span(cite));
            }
        }
    }
}

/// One edge of a flowchart: one link of one statement.
struct Edge {
    from: ThingId,
    to: ThingId,
    label: Option<String>,
    guess: bool,
}

/// One edge for each label of each link, and one with no label for a link
/// that has none, in the order of the statements that first state them.
///
/// The model keeps a link once, with its labels, so it loses the order of the
/// statements. The order of the file is the order in which Mermaid meets the
/// edges, and `convert` then gives back the same lines. A statement that
/// states a link and a label again, as a story step does, gives no second
/// edge, and a statement with no label gives none for a link that has one.
fn edges(model: &Model, links: &[&Node<'_>]) -> Vec<Edge> {
    // Each name in the source belongs to the thing that it mentions.
    let mut owner = BTreeMap::new();
    for (thing, found) in model.things.iter().enumerate() {
        for mention in &found.mentions {
            owner.insert(mention.start, thing);
        }
    }
    let things = |list: &Node<'_>| -> Vec<ThingId> {
        let found = names(list).filter_map(|span| owner.get(&span.start).copied());
        found.collect()
    };
    let mut edges = Vec::new();
    for link in links {
        let mut ends = link.children.iter().filter_map(|element| match element {
            Element::Node(names) if names.kind == NodeKind::Names => Some(things(names)),
            _ => None,
        });
        let (Some(from), Some(to)) = (ends.next(), ends.next()) else {
            continue;
        };
        let label = link.children.iter().find_map(|element| match element {
            Element::Node(label) if label.kind == NodeKind::Label => Some(text(label)),
            _ => None,
        });
        for &a in &from {
            for &b in &to {
                let Some(known) = model.links.iter().find(|l| l.from == a && l.to == b) else {
                    continue;
                };
                // An edge with a label draws the link already.
                if label.is_none() && !known.labels.is_empty() {
                    continue;
                }
                let same = |edge: &Edge| edge.from == a && edge.to == b && edge.label == label;
                if edges.iter().any(same) {
                    continue;
                }
                edges.push(Edge {
                    from: a,
                    to: b,
                    label: label.clone(),
                    guess: known.guess,
                });
            }
        }
    }
    edges
}

/// The bytes of each name of a line, or of a `Names` node.
fn names<'a>(node: &'a Node<'_>) -> impl Iterator<Item = Range<usize>> + 'a {
    let list = node.children.iter().find_map(|element| match element {
        Element::Node(list) if list.kind == NodeKind::Names => Some(list),
        _ => None,
    });
    let list = if node.kind == NodeKind::Names {
        Some(node)
    } else {
        list
    };
    list.into_iter()
        .flat_map(|list| &list.children)
        .filter_map(|element| match element {
            Element::Node(name) if name.kind == NodeKind::Name => span(name),
            _ => None,
        })
}

fn span(node: &Node<'_>) -> Option<Range<usize>> {
    let mut first = None;
    let mut last = None;
    let mut stack = vec![node];
    while let Some(node) = stack.pop() {
        for element in &node.children {
            match element {
                Element::Node(inner) => stack.push(inner),
                Element::Token(token) => {
                    let span = token.span();
                    first = Some(first.map_or(span.start, |at: usize| at.min(span.start)));
                    last = Some(last.map_or(span.end, |at: usize| at.max(span.end)));
                }
            }
        }
    }
    Some(first?..last?)
}

fn id(thing: ThingId) -> String {
    format!("n{}", thing + 1)
}

/// The label of a thing: its name, then each `note` fact on a line of its
/// own, which `convert` reads back as a `note` (item 121).
fn label(model: &Model, thing: ThingId) -> String {
    let found = &model.things[thing];
    let mut out = escape(&found.name);
    for fact in found.facts.iter().filter(|fact| fact.key == "note") {
        out.push_str("<br/>");
        out.push_str(&escape(&fact.value));
    }
    format!("\"{out}\"")
}

/// `text` in Mermaid double quotes. Mermaid reads `#name;` as a character,
/// and its labels are HTML, so each character that Mermaid or `convert`
/// would read as markup is written as an entity.
fn quote(text: &str) -> String {
    format!("\"{}\"", escape(text))
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '"' => out.push_str("#quot;"),
            '#' => out.push_str("#35;"),
            '&' => out.push_str("#amp;"),
            '<' => out.push_str("#lt;"),
            '>' => out.push_str("#gt;"),
            '|' => out.push_str("#124;"),
            ';' => out.push_str("#59;"),
            '`' => out.push_str("#96;"),
            c => out.push(c),
        }
    }
    out
}

/// The flow lens as a Mermaid `flowchart`.
///
/// The groups come first, as subgraphs in the order of their braces in the
/// file, then the things in no group, then the links. `convert` keeps the
/// order of the first mention and of the subgraphs, so this order gives back
/// the order of the file. A group whose braces come after those of its parent
/// is a subgraph inside the subgraph of its parent. One whose braces come
/// first is a subgraph of its own, and the parent names its id, which Mermaid
/// reads as the same nesting.
fn flowchart(model: &Model, edges: &[Edge], heads: &[usize]) -> String {
    let groups = model.groups();
    // The first braces after the name of each group, or its last mention.
    let head = |group: ThingId| {
        let mentions = &model.things[group].mentions;
        let braces = mentions.iter().find(|span| heads.contains(&span.start));
        braces.or(mentions.last()).map(|span| span.start)
    };
    let mut order = groups.clone();
    order.sort_by_key(|&group| head(group));
    let flow = Flow {
        model,
        groups: &groups,
        order: &order,
        nested: |group: ThingId| {
            model.things[group]
                .parent
                .is_some_and(|parent| head(parent) < head(group))
        },
    };
    let mut out = String::from("flowchart LR\n");
    for &group in &order {
        if !(flow.nested)(group) {
            flow.subgraph(group, 1, &mut out);
        }
    }
    for (thing, found) in model.things.iter().enumerate() {
        if found.parent.is_none() && !groups.contains(&thing) {
            let _ = writeln!(out, "  {}[{}]", id(thing), label(model, thing));
        }
    }
    for edge in edges {
        let arrow = if edge.guess { "-.->" } else { "-->" };
        let (from, to) = (id(edge.from), id(edge.to));
        match &edge.label {
            Some(label) => {
                let _ = writeln!(out, "  {from} {arrow}|{}| {to}", quote(label));
            }
            None => {
                let _ = writeln!(out, "  {from} {arrow} {to}");
            }
        }
    }
    out
}

struct Flow<'m, F> {
    model: &'m Model,
    groups: &'m [ThingId],
    /// The groups in the order of their braces.
    order: &'m [ThingId],
    /// Whether a group is written inside the subgraph of its parent.
    nested: F,
}

impl<F: Fn(ThingId) -> bool> Flow<'_, F> {
    fn subgraph(&self, group: ThingId, depth: usize, out: &mut String) {
        let indent = "  ".repeat(depth);
        let name = label(self.model, group);
        let _ = writeln!(out, "{indent}subgraph {} [{name}]", id(group));
        for &inner in self.order {
            if self.model.things[inner].parent != Some(group) {
                continue;
            }
            if (self.nested)(inner) {
                self.subgraph(inner, depth + 1, out);
            } else {
                let _ = writeln!(out, "{indent}  {}", id(inner));
            }
        }
        let things = self.model.parts(group);
        let things = things
            .into_iter()
            .filter(|part| !self.groups.contains(part));
        for thing in in_place(self.model, things.collect()) {
            let name = label(self.model, thing);
            let _ = writeln!(out, "{indent}  {}[{name}]", id(thing));
        }
        let _ = writeln!(out, "{indent}end");
    }
}

/// `things` in the order of their last mention. A part is named last in the
/// braces of its group, so this is the order of the braces in the file.
fn in_place(model: &Model, mut things: Vec<ThingId>) -> Vec<ThingId> {
    things.sort_by_key(|&thing| model.things[thing].mentions.last().map(|span| span.start));
    things
}

/// The story of a `show sequence` line as a Mermaid `sequenceDiagram`: each
/// thing of the story is a participant, in the order of the columns of the picture,
/// and each step is a message.
fn sequence(model: &Model, show: &Show) -> Result<String, Diagnostic> {
    let name = show
        .arg
        .as_ref()
        .filter(|(keyword, _)| keyword == "of")
        .map(|(_, name)| name.as_str());
    let story = name.and_then(|name| model.stories.iter().find(|story| story.name == name));
    let Some(story) = story else {
        let names: Vec<&str> = model.stories.iter().map(|s| s.name.as_str()).collect();
        let message = match (name, names.first()) {
            (Some(name), Some(first)) => format!(
                "`show sequence of {name}` names no story of this file. Its stories are: {}. Write `show sequence of {first}`.",
                names.join(", ")
            ),
            (None, Some(first)) => format!(
                "`show sequence` draws one story, and this line names none. Write `show sequence of {first}`."
            ),
            (_, None) => "`show sequence` draws a story, and this file has none. Add one with `story <name> { ... }`.".to_owned(),
        };
        return Err(error(show.span.clone(), message));
    };
    let mut out = String::from("sequenceDiagram\n");
    let mut things: Vec<ThingId> = story
        .steps
        .iter()
        .flat_map(|step| {
            let link = &model.links[step.link];
            [link.from, link.to]
        })
        .collect();
    // The sequence solver puts the columns in the order of the things of the
    // model, so the participants stand in that order too.
    things.sort_unstable();
    things.dedup();
    for thing in things {
        let _ = writeln!(
            out,
            "  participant {} as {}",
            id(thing),
            escape(&model.things[thing].name)
        );
    }
    for step in &story.steps {
        let link = &model.links[step.link];
        let arrow = if link.guess { "-->>" } else { "->>" };
        let label = step.label.as_deref().unwrap_or("");
        let _ = writeln!(
            out,
            "  {}{arrow}{}: {}",
            id(link.from),
            id(link.to),
            escape(label)
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::LineIndex;
    use crate::mermaid::convert;

    fn flow(source: &str) -> String {
        let written = blocks(source).unwrap();
        assert_eq!(written.blocks.len(), 1);
        written.blocks[0].text.clone()
    }

    /// The code and the line of each warning.
    fn warnings(source: &str) -> Vec<(&'static str, usize)> {
        let lines = LineIndex::new(source);
        let written = blocks(source).unwrap();
        let found = written.diagnostics.iter();
        found
            .map(|d| (d.code, lines.position(d.span.start).line))
            .collect()
    }

    #[test]
    fn a_name_is_the_label_of_an_id() {
        assert_eq!(
            flow("Web app -> API: call\n"),
            "flowchart LR\n  n1[\"Web app\"]\n  n2[\"API\"]\n  n1 -->|\"call\"| n2\n"
        );
    }

    #[test]
    fn a_group_is_a_subgraph_and_a_guess_is_dotted() {
        assert_eq!(
            flow("A -> B ?\nOuter {\n  Inner { A }\n  C\n}\n"),
            "flowchart LR\n  subgraph n3 [\"Outer\"]\n    subgraph n4 [\"Inner\"]\n      n1[\"A\"]\n    end\n    n5[\"C\"]\n  end\n  n2[\"B\"]\n  n1 -.-> n2\n"
        );
    }

    #[test]
    fn markup_is_written_as_entities() {
        assert_eq!(
            escape("\"#1 <i>&|;`"),
            "#quot;#35;1 #lt;i#gt;#amp;#124;#59;#96;"
        );
    }

    #[test]
    fn a_name_comes_back_through_convert() {
        for name in [
            "a < b > c",
            "x & y",
            "a &amp; b",
            "#35;",
            "#1",
            "a|b",
            "a;b",
            "it's",
            "`x`",
            "a: b",
        ] {
            let source = format!("{} -> B\n", crate::mermaid::quoted(name));
            let back = convert(&flow(&source), "S").unwrap();
            assert_eq!(back.text, source, "{name:?}");
            assert!(back.diagnostics.is_empty(), "{name:?}");
        }
    }

    #[test]
    fn a_rule_and_a_fact_each_warn_on_their_line() {
        let source = "A -> B\nA -x C: never\nB { owner: Web }\nshow flow at depth 1\nA -> B @ src/a.rs:3\nD @ src/d.rs:1\nE -x F @ src/e.rs:2\n";
        assert_eq!(
            warnings(source),
            [
                ("W0602", 2),
                ("W0602", 3),
                ("W0602", 4),
                ("W0602", 5),
                ("W0602", 6),
                ("W0602", 7)
            ]
        );
        let text = flow(source);
        assert!(!text.contains("n3 -") && !text.contains("> n3"), "{text}");
    }

    #[test]
    fn a_note_is_a_second_line_of_the_label_and_comes_back() {
        let source = "api -> db\napi { note: \"django :8000\" }\n";
        assert_eq!(warnings(source), []);
        let text = flow(source);
        assert!(text.contains("n1[\"api<br/>django :8000\"]"), "{text}");
        assert_eq!(convert(&text, "S").unwrap().text, source);
    }

    #[test]
    fn a_note_in_a_sequence_block_warns() {
        let source = "story S { Web -> API: POST /x }\nWeb { note: \"front end: react\" }\nshow sequence of S\n";
        assert_eq!(warnings(source), [("W0602", 2)]);
    }

    #[test]
    fn a_story_is_a_sequence_diagram() {
        let source = "story S {\n  Web -> API: POST /x\n  API -> DB ?\n}\nshow sequence of S\n";
        assert_eq!(
            flow(source),
            "sequenceDiagram\n  participant n1 as Web\n  participant n2 as API\n  participant n3 as DB\n  n1->>n2: POST /x\n  n2-->>n3: \n"
        );
    }

    #[test]
    fn a_lens_with_no_mermaid_form_is_refused() {
        let error = blocks("A -> B\nshow matrix\n").unwrap_err();
        assert_eq!(error.code, "E0601");
        let error = blocks("A -> B\nshow sequence\n").unwrap_err();
        assert_eq!(error.code, "E0601");
    }

    #[test]
    fn two_show_lines_give_two_blocks() {
        let written = blocks("story S { A -> B }\nshow flow\nshow sequence of S\nshow flow\n");
        let labels: Vec<_> = written
            .unwrap()
            .blocks
            .into_iter()
            .map(|b| b.label)
            .collect();
        assert_eq!(labels, ["flow", "sequence", "flow-2"]);
    }
}
