//! Reads a Mermaid flowchart or sequence diagram and writes the same facts in
//! horsegirl, and writes a horsegirl file as Mermaid ([`blocks`]).
//!
//! The reader is the line parser of `corpus/measure.py`, which reads all 239
//! flowcharts of the corpus with no line it does not understand. It keeps the
//! things, the links, their labels and the subgraphs. It drops styles, shapes
//! and the look of an arrow, because horsegirl has no syntax to paint a box.
//! An arrow whose meaning horsegirl cannot state, and a line the reader does
//! not understand, each give a warning that names the line.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use crate::diagnostic::Diagnostic;
use crate::format::bare;

mod block;
mod sequence;
pub use block::{Block, Blocks, blocks};

/// A Mermaid diagram in horsegirl, and what was lost on the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converted {
    /// The horsegirl file.
    pub text: String,
    /// The warnings, with spans into the Mermaid source.
    pub diagnostics: Vec<Diagnostic>,
}

/// `source`, a Mermaid flowchart or sequence diagram, written in horsegirl.
/// A sequence diagram becomes one story, named by its `title` or else by
/// `name`, which is the name of the file.
///
/// # Errors
///
/// `E0600` when the first line of `source` is not `flowchart`,
/// `flowchart-elk`, `graph` or `sequenceDiagram`.
pub fn convert(source: &str, name: &str) -> Result<Converted, Diagnostic> {
    // A `\r` before a line end is space to Mermaid. A space of the same
    // length keeps each span on the bytes of `source`. A `\r` that is left,
    // as at the end of a file with no final line feed, is space to the reader.
    // A byte order mark before the header is space too, for the same reason.
    let mut source = source.replace("\r\n", " \n");
    if source.starts_with('\u{feff}') {
        source.replace_range(..'\u{feff}'.len_utf8(), "   ");
    }
    let source = &source;
    let header = header(source)?;
    if header.sequence {
        return Ok(sequence::convert(&blank(source, &header), name));
    }
    let mut chart = Chart::new(blank(source, &header));
    chart.parse();
    let levels = distinct(|levels| (write(&chart, levels), names(chart.items(), levels)));
    let text = write(&chart, &levels);
    Ok(Converted {
        text,
        diagnostics: chart.diagnostics,
    })
}

/// The first line that states something, after front matter and comments.
struct Header {
    /// The bytes of the line.
    line: Range<usize>,
    /// The bytes of `flowchart` or `graph` and the direction after it, or of
    /// `sequenceDiagram`, which the reader skips.
    words: Range<usize>,
    /// Whether the diagram is a `sequenceDiagram`.
    sequence: bool,
}

/// Finds the header line, and refuses a file that is no flowchart and no
/// sequence diagram.
fn header(source: &str) -> Result<Header, Diagnostic> {
    let mut front = false;
    let mut at = 0;
    for (index, line) in source.split('\n').enumerate() {
        let start = at;
        at += line.len() + 1;
        let trimmed = line.trim();
        if index == 0 && trimmed == "---" {
            front = true;
            continue;
        }
        if front {
            front = trimmed != "---";
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            continue;
        }
        let lead = line.len() - line.trim_start().len();
        let word_len = line[lead..]
            .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-'))
            .unwrap_or(line.len() - lead);
        let word = &line[lead..lead + word_len];
        let span = start + lead..start + lead + word_len;
        if word == "sequenceDiagram" {
            return Ok(Header {
                line: start..start + line.len(),
                words: span,
                sequence: true,
            });
        }
        // `flowchart-elk` is a flowchart that Mermaid lays out with ELK.
        if ["flowchart", "graph", "flowchart-elk"]
            .iter()
            .any(|kind| kind.eq_ignore_ascii_case(word))
        {
            return Ok(Header {
                line: start..start + line.len(),
                words: start + lead..start + lead + header_len(&line[lead..], word_len),
                sequence: false,
            });
        }
        return Err(not_a_flowchart(word, span));
    }
    Err(not_a_flowchart("", 0..0))
}

/// The length of `flowchart` or `graph`, which is `word` bytes long, the
/// optional direction and the optional `;` at the start of `line`, as
/// `measure.py` strips them.
fn header_len(line: &str, word: usize) -> usize {
    let bytes = line.as_bytes();
    let mut at = word;
    let spaces = skip_while(line, at, char::is_whitespace);
    let after = skip_while(line, spaces, is_word);
    if spaces > at && after > spaces {
        at = after;
    }
    at = skip_while(line, at, char::is_whitespace);
    if bytes.get(at) == Some(&b';') {
        at += 1;
    }
    at
}

fn not_a_flowchart(word: &str, span: Range<usize>) -> Diagnostic {
    let message = if word.is_empty() {
        "The file has no Mermaid header. convert reads a Mermaid `flowchart`, `graph` or `sequenceDiagram`. Start the file with a line such as `flowchart TD`.".to_owned()
    } else {
        format!(
            "`{word}` is a Mermaid diagram that convert cannot read. convert reads a Mermaid `flowchart`, `graph` or `sequenceDiagram`. Write the facts of this diagram in horsegirl by hand."
        )
    };
    Diagnostic {
        code: "E0600",
        span,
        message,
        fix: None,
    }
}

/// `source` with front matter, comments and the header words written as
/// spaces, so that every byte keeps its offset for the warnings.
fn blank(source: &str, header: &Header) -> String {
    let mut out = String::with_capacity(source.len());
    let mut front = false;
    let mut at = 0;
    for (index, line) in source.split_inclusive('\n').enumerate() {
        let start = at;
        at += line.len();
        let body = line.strip_suffix('\n').unwrap_or(line);
        let trimmed = body.trim();
        let gone = if index == 0 && trimmed == "---" {
            front = true;
            true
        } else if front {
            front = trimmed != "---";
            true
        } else {
            trimmed.starts_with("%%")
        };
        if gone {
            out.extend(std::iter::repeat_n(' ', body.len()));
        } else if start == header.line.start {
            out.push_str(&source[start..header.words.start]);
            out.extend(std::iter::repeat_n(' ', header.words.len()));
            out.push_str(&source[header.words.end..start + body.len()]);
        } else {
            out.push_str(body);
        }
        out.push_str(&line[body.len()..]);
    }
    out
}

/// Shape openers and their closers, longest first so that `((` wins over `(`.
const SHAPES: [(&str, &[&str]); 12] = [
    ("(((", &[")))"]),
    ("([", &["])"]),
    ("[[", &["]]"]),
    ("[(", &[")]"]),
    ("((", &["))"]),
    ("{{", &["}}"]),
    ("[/", &["/]", "\\]"]),
    ("[\\", &["\\]", "/]"]),
    ("(", &[")"]),
    ("[", &["]"]),
    ("{", &["}"]),
    (">", &["]"]),
];

/// The words that start a line the reader skips: styles, clicks and the
/// header words.
const SKIP_WORDS: [&str; 11] = [
    "classDef",
    "class",
    "style",
    "linkStyle",
    "click",
    "direction",
    "end",
    "accTitle",
    "accDescr",
    "flowchart",
    "graph",
];

/// The characters that end a node id.
const ID_STOP: &[u8] = b" \t\r\n;[](){}<>|&:\"'@";

/// What an arrow states, in horsegirl terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arrow {
    /// `-->`, and the dotted and thick arrows, which draw as a plain link.
    Plain,
    /// `<-->`: a link in each direction.
    TwoWay,
    /// `---`: no arrowhead, so the direction is a guess.
    Open,
    /// `--x`: a line that ends in a cross.
    Cross,
    /// `--o`: a line that ends in a circle.
    Circle,
    /// `~~~`: a line the picture does not draw.
    Invisible,
}

/// One link of the chart, between two node or subgraph ids.
struct Edge {
    from: String,
    to: String,
    label: Option<String>,
}

/// The arrow that the reader has read and whose target it waits for.
struct Pending {
    label: Option<String>,
    arrow: Arrow,
    /// The warning for an arrow that loses its meaning. It is given only
    /// when the arrow has a target, so a line that fails to read says only
    /// that.
    warning: Option<Diagnostic>,
}

struct Chart {
    text: String,
    pos: usize,
    /// Each node id, in the order of its first mention, with its raw label.
    order: Vec<(String, Option<String>)>,
    seen: BTreeMap<String, usize>,
    edges: Vec<Edge>,
    /// The subgraph that holds each node or subgraph, as [`Chart::settle`]
    /// finds it.
    parent: BTreeMap<String, String>,
    /// Each id that a subgraph names in its own lines, not in a subgraph
    /// inside it, with that subgraph and the bytes of the line, in source
    /// order.
    listed: Vec<(String, String, Range<usize>)>,
    /// Each subgraph id, in the order of its first `end`.
    closed: Vec<String>,
    /// Each subgraph id, in the order of opening, with its raw title.
    subgraphs: Vec<(String, String)>,
    stack: Vec<String>,
    /// The ids before the arrow that is being read.
    previous: Vec<String>,
    /// The ids of the current group of nodes, joined by `&`.
    found: Vec<String>,
    pending: Option<Pending>,
    diagnostics: Vec<Diagnostic>,
    /// The nodes of `order` whose label the current line set.
    labelled: Vec<usize>,
    /// See [`text_link_at`].
    no_closer: Range<usize>,
}

impl Chart {
    fn new(text: String) -> Self {
        Chart {
            text,
            pos: 0,
            order: Vec::new(),
            seen: BTreeMap::new(),
            edges: Vec::new(),
            parent: BTreeMap::new(),
            listed: Vec::new(),
            closed: Vec::new(),
            subgraphs: Vec::new(),
            stack: Vec::new(),
            previous: Vec::new(),
            found: Vec::new(),
            pending: None,
            diagnostics: Vec::new(),
            labelled: Vec::new(),
            no_closer: 0..0,
        }
    }

    fn rest(&self) -> &str {
        &self.text[self.pos..]
    }

    /// Whether `s` starts at the current byte. The node id reader looks for
    /// an arrow at every byte, so the byte may be inside a character.
    fn peek(&self, s: &str) -> bool {
        self.text.as_bytes()[self.pos..].starts_with(s.as_bytes())
    }

    fn byte(&self, at: usize) -> Option<u8> {
        self.text.as_bytes().get(at).copied()
    }

    fn skip_space(&mut self, newlines: bool) {
        while let Some(b) = self.byte(self.pos) {
            if b == b' ' || b == b'\t' || b == b'\r' || (newlines && b == b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn rest_of_line(&mut self) -> Range<usize> {
        let start = self.pos;
        let end = self
            .rest()
            .find('\n')
            .map_or(self.text.len(), |at| start + at);
        self.pos = end;
        start..end
    }

    fn node_id(&mut self) -> Range<usize> {
        let start = self.pos;
        while let Some(b) = self.byte(self.pos) {
            if ID_STOP.contains(&b) {
                break;
            }
            if self.pos > start && (link_at(&self.text, self.pos).is_some() || self.peek("-.")) {
                break;
            }
            self.pos += 1;
        }
        start..self.pos
    }

    fn shape(&mut self) -> Option<String> {
        let (opener, closers) = SHAPES.iter().find(|(opener, _)| self.peek(opener))?;
        self.pos += opener.len();
        let body = self.pos;
        self.skip_space(false);
        if self.peek("\"") {
            let end = self.text[self.pos + 1..].find('"')? + self.pos + 1;
            self.pos = end + 1;
            self.skip_space(false);
        }
        let (at, closer) = closers
            .iter()
            .filter_map(|closer| Some((self.rest().find(closer)? + self.pos, *closer)))
            .min()?;
        let label = self.text[body..at].to_owned();
        self.pos = at + closer.len();
        Some(label)
    }

    fn node(&mut self) -> Option<String> {
        let span = self.node_id();
        if span.is_empty() {
            return None;
        }
        let id = self.text[span.clone()].to_owned();
        let mut label = self.shape();
        if self.peek("@{") {
            // A `}` on a later line may close something else, so the lines
            // between would be lost. With none on this line, the line fails.
            let line = self.rest().split('\n').next().unwrap_or("");
            let end = line.find('}')? + self.pos;
            label = metadata_label(&self.text[self.pos + 2..end])
                .map(str::to_owned)
                .or(label);
            self.pos = end + 1;
        }
        if self.peek(":::") {
            self.pos += 3;
            self.node_id();
        }
        if let Some(&index) = self.seen.get(&id) {
            if self.order[index].1.is_none() && label.is_some() {
                self.order[index].1 = label;
                self.labelled.push(index);
            }
        } else {
            self.seen.insert(id.clone(), self.order.len());
            self.order.push((id.clone(), label));
        }
        self.found.push(id.clone());
        // A link from a subgraph inside its own lines is common, and states
        // no place.
        if let Some(group) = self.stack.last().cloned()
            && id != group
        {
            self.place(&id, &group, span);
        }
        Some(id)
    }

    fn nodes(&mut self) -> bool {
        self.found.clear();
        if !self.read_nodes() {
            return false;
        }
        let found = std::mem::take(&mut self.found);
        if let Some(pending) = self.pending.take() {
            self.diagnostics.extend(pending.warning.clone());
            let label = pending.label.as_ref();
            for from in &self.previous {
                for to in &found {
                    // horsegirl states a link once, so an edge that Mermaid
                    // draws twice is one line.
                    let mut push = |from: &String, to: &String| {
                        let same = |edge: &Edge| {
                            edge.from == *from && edge.to == *to && edge.label.as_ref() == label
                        };
                        if !self.edges.iter().any(same) {
                            self.edges.push(Edge {
                                from: from.clone(),
                                to: to.clone(),
                                label: label.cloned(),
                            });
                        }
                    };
                    match pending.arrow {
                        Arrow::Invisible => {}
                        Arrow::TwoWay => {
                            push(from, to);
                            push(to, from);
                        }
                        _ => push(from, to),
                    }
                }
            }
        }
        self.previous = found;
        true
    }

    fn read_nodes(&mut self) -> bool {
        if self.node().is_none() {
            return false;
        }
        loop {
            self.skip_space(false);
            if !self.peek("&") {
                return true;
            }
            self.pos += 1;
            self.skip_space(false);
            if self.node().is_none() {
                return false;
            }
        }
    }

    fn link(&mut self) -> bool {
        let start = self.pos;
        if let Some((label, end, arrow)) = text_link_at(&self.text, self.pos, &mut self.no_closer) {
            self.pos = end;
            self.arrow(arrow, Some(label), start..end);
            return true;
        }
        let Some((end, arrow)) = link_at(&self.text, self.pos) else {
            return false;
        };
        self.pos = end;
        self.skip_space(false);
        let mut label = None;
        if self.peek("|") {
            let Some(close) = self.text[self.pos + 1..].find('|') else {
                return false;
            };
            let close = close + self.pos + 1;
            label = Some(self.text[self.pos + 1..close].to_owned());
            self.pos = close + 1;
        }
        self.arrow(arrow, label, start..end);
        true
    }

    /// Records the arrow, and the warning when horsegirl cannot state what it
    /// means.
    fn arrow(&mut self, arrow: Arrow, label: Option<String>, span: Range<usize>) {
        let text = self.text[span.clone()].trim().to_owned();
        let message = match arrow {
            Arrow::Plain | Arrow::TwoWay => None,
            Arrow::Open => Some(format!(
                "`{text}` is a Mermaid line with no arrowhead, and every horsegirl link has a direction. convert wrote a link from the names before it to the names after it, and that direction is a guess. Turn the link around when it is wrong."
            )),
            Arrow::Cross => Some(format!(
                "`{text}` is a Mermaid line that ends in a cross. convert wrote a link with `->`, not a `-x` rule, which would forbid the link. Turn the link around when its direction is wrong."
            )),
            Arrow::Circle => Some(format!(
                "`{text}` is a Mermaid line that ends in a circle, which horsegirl has no form for. convert wrote a link from the names before it to the names after it. Turn the link around when its direction is wrong."
            )),
            Arrow::Invisible => Some(format!(
                "`{text}` is a Mermaid line that the picture does not draw, so convert wrote no link. Write `->` between the two names when they are linked."
            )),
        };
        let warning = message.map(|message| Diagnostic {
            code: "W0601",
            span,
            message,
            fix: None,
        });
        self.pending = Some(Pending {
            label,
            arrow,
            warning,
        });
    }

    fn statement(&mut self) {
        self.previous.clear();
        self.pending = None;
        let word = word_at(self.rest()).to_owned();
        let after = self.text[self.pos + word.len()..].chars().next();
        let skips_line = !after.is_some_and(|c| "[({>-".contains(c));
        if word == "subgraph" {
            let start = self.pos;
            self.pos += word.len();
            let span = self.rest_of_line();
            let line = self.text[span.clone()].trim().to_owned();
            let (id, title) = subgraph(&line);
            if let Some(group) = self.stack.last().cloned() {
                self.place(&id, &group, start..span.end);
            }
            if !self.subgraphs.iter().any(|(known, _)| *known == id) {
                self.subgraphs.push((id.clone(), title));
            }
            self.stack.push(id);
            return;
        }
        if word == "end" && skips_line {
            self.close();
        }
        if word == "accDescr" && self.rest()[word.len()..].trim_start().starts_with('{') {
            let end = self.rest().find('}').map(|at| at + self.pos);
            self.pos = end.map_or(self.text.len(), |end| end + 1);
            return;
        }
        if SKIP_WORDS.contains(&word.as_str()) && skips_line {
            self.rest_of_line();
            return;
        }
        let start = self.pos;
        self.labelled.clear();
        // A line that fails takes back what it added since `mark`, and its
        // warning starts at `from`.
        let mut mark = self.mark();
        let mut from = start;
        if self.nodes() {
            loop {
                // A link may start on the next line, so look past one newline.
                let before = self.pos;
                let held = self.mark();
                self.skip_space(true);
                let wrapped = self.text[before..self.pos].rfind('\n');
                if !self.link() {
                    self.pos = before;
                    break;
                }
                // The lines before a wrapped link state their facts whole, so
                // a failure after it leaves them be.
                if let Some(newline) = wrapped {
                    mark = held;
                    from = before + newline + 1;
                }
                self.skip_space(true);
                if !self.nodes() {
                    break;
                }
            }
        }
        self.skip_space(false);
        match self.rest().chars().next() {
            Some(c) if c != '\n' && c != ';' => {
                let line = self.rest_of_line();
                let span = from.min(line.start)..line.end;
                let text = self.text[span.clone()].trim().to_owned();
                self.forget(mark);
                self.diagnostics.push(Diagnostic {
                    code: "W0600",
                    span,
                    message: format!(
                        "convert does not understand `{text}`, so the facts of this line are left out. Write them in horsegirl by hand."
                    ),
                    fix: None,
                });
            }
            Some(c) if self.pos == start => self.pos += c.len_utf8(),
            _ => {}
        }
    }

    /// Removes the nodes, labels, subgraph places, links and warnings that
    /// the current line added since `mark`. W0600 says that the line states
    /// nothing, so a part of it read before the failure must not stay.
    fn forget(&mut self, mark: Mark) {
        for (id, _) in self.order.drain(mark.nodes..) {
            self.seen.remove(&id);
        }
        for index in self.labelled.drain(mark.labelled..) {
            if let Some(node) = self.order.get_mut(index) {
                node.1 = None;
            }
        }
        self.listed.truncate(mark.listed);
        self.edges.truncate(mark.edges);
        self.diagnostics.truncate(mark.diagnostics);
    }

    /// Lists `id` in `group`, unless `group` is `id`, which would put a
    /// group inside itself and fail `check` with E0420. A longer loop shows
    /// only when each id has its one parent, so [`Chart::settle`] finds it.
    fn place(&mut self, id: &str, group: &str, span: Range<usize>) {
        if id == group {
            let text = self.text[span.clone()].trim();
            self.diagnostics.push(Diagnostic {
                code: "W0600",
                span,
                message: format!(
                    "`{text}` opens `{id}` inside itself, and a group cannot hold itself. convert read the lines of the inner `{id}` as lines of the outer one. Write the groups in horsegirl by hand."
                ),
                fix: None,
            });
            return;
        }
        self.listed.push((id.to_owned(), group.to_owned(), span));
    }

    fn mark(&self) -> Mark {
        Mark {
            nodes: self.order.len(),
            edges: self.edges.len(),
            diagnostics: self.diagnostics.len(),
            listed: self.listed.len(),
            labelled: self.labelled.len(),
        }
    }

    fn close(&mut self) {
        if let Some(group) = self.stack.pop()
            && !self.closed.contains(&group)
        {
            self.closed.push(group);
        }
    }

    /// Puts each id in a subgraph as Mermaid does. Mermaid adds a subgraph
    /// when it reads its `end`, and gives a node to the first subgraph added
    /// that names it. So of the subgraphs that name an id, the one that
    /// closes first holds it, which is the innermost when they nest.
    ///
    /// A group inside itself fails `check` with E0420. So of the places that
    /// decide a parent, in source order, a place that closes a loop is left
    /// out with W0600. A place that decides no parent cannot close a loop.
    fn settle(&mut self) {
        while !self.stack.is_empty() {
            self.close();
        }
        let rank = |group: &String| self.closed.iter().position(|known| known == group);
        let mut winner: BTreeMap<&str, usize> = BTreeMap::new();
        for (index, (id, group, _)) in self.listed.iter().enumerate() {
            let better = winner
                .get(id.as_str())
                .is_none_or(|&held| rank(group) < rank(&self.listed[held].1));
            if better {
                winner.insert(id, index);
            }
        }
        let mut chosen: Vec<usize> = winner.into_values().collect();
        chosen.sort_unstable();
        let mut dropped = Vec::new();
        for index in chosen {
            let (id, group, span) = &self.listed[index];
            if self.holds(id, group) {
                dropped.push(Diagnostic {
                    code: "W0600",
                    span: span.clone(),
                    message: format!(
                        "This line puts `{id}` inside `{group}`, but `{id}` holds `{group}` already, and a group cannot hold itself. convert left `{id}` out of `{group}`. Write the groups in horsegirl by hand."
                    ),
                    fix: None,
                });
            } else {
                self.parent.insert(id.clone(), group.clone());
            }
        }
        if !dropped.is_empty() {
            self.diagnostics.extend(dropped);
            self.diagnostics.sort_by_key(|d| d.span.start);
        }
    }

    /// Whether `parent` puts `group` inside `id`, at any depth.
    fn holds(&self, id: &str, group: &str) -> bool {
        let mut at = group;
        // Each step goes up one level, and `parent` has no loop, so the walk
        // ends within one step for each entry.
        while let Some(up) = self.parent.get(at) {
            if up == id {
                return true;
            }
            at = up;
        }
        false
    }

    fn parse(&mut self) {
        loop {
            self.skip_space(true);
            while self.peek(";") {
                self.pos += 1;
                self.skip_space(true);
            }
            if self.pos >= self.text.len() {
                self.settle();
                return;
            }
            self.statement();
        }
    }
}

/// The lengths of the lists of a chart before a line, so a line that fails to
/// read can be taken back.
#[derive(Clone, Copy)]
struct Mark {
    nodes: usize,
    edges: usize,
    diagnostics: usize,
    listed: usize,
    labelled: usize,
}

/// The id and the title of a `subgraph` line, after the word.
fn subgraph(line: &str) -> (String, String) {
    let id_len = line
        .find(|c: char| c.is_whitespace() || c == '[')
        .unwrap_or(line.len());
    let after = line[id_len..].trim_start();
    if id_len > 0 && after.starts_with('[') && line.ends_with(']') && after.len() >= 2 {
        let title = &after[1..after.len() - 1];
        return (line[..id_len].to_owned(), title.to_owned());
    }
    (unquote(line).to_owned(), line.to_owned())
}

/// The value of `label: "..."` in the metadata of `A@{ ... }`.
fn metadata_label(body: &str) -> Option<&str> {
    body.match_indices("label").find_map(|(at, _)| {
        let rest = body[at + 5..].trim_start().strip_prefix(':')?;
        let rest = rest.trim_start().strip_prefix('"')?;
        let end = rest.find('"')?;
        Some(&rest[..end])
    })
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The first byte at or after `at` where `keep` fails.
fn skip_while(text: &str, at: usize, keep: impl Fn(char) -> bool) -> usize {
    text[at..]
        .char_indices()
        .find(|&(_, c)| !keep(c))
        .map_or(text.len(), |(offset, _)| at + offset)
}

/// The word at the start of `text`: a letter or `_`, then word characters.
fn word_at(text: &str) -> &str {
    if !text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
        return "";
    }
    &text[..skip_while(text, 0, is_word)]
}

fn count(bytes: &[u8], at: usize, b: u8) -> usize {
    bytes
        .get(at..)
        .map_or(0, |rest| rest.iter().take_while(|&&x| x == b).count())
}

/// A Mermaid arrow at `at`, as `<?(-{2,}|={2,}|-\.+-|~{3,})(>|[ox])?`: the
/// end of the arrow and what it states.
fn link_at(text: &str, at: usize) -> Option<(usize, Arrow)> {
    let bytes = text.as_bytes();
    let two_way = bytes.get(at) == Some(&b'<');
    let start = at + usize::from(two_way);
    let dashes = count(bytes, start, b'-');
    let equals = count(bytes, start, b'=');
    let tildes = count(bytes, start, b'~');
    // Mermaid has no `<->`, and `check` reads it as `<-->`, so convert does too.
    if two_way && dashes == 1 && bytes.get(start + 1) == Some(&b'>') {
        return Some((start + 2, Arrow::TwoWay));
    }
    let (body, invisible) = if dashes >= 2 {
        (start + dashes, false)
    } else if equals >= 2 {
        (start + equals, false)
    } else if dashes == 1 && count(bytes, start + 1, b'.') >= 1 {
        let dots = count(bytes, start + 1, b'.');
        if bytes.get(start + 1 + dots) != Some(&b'-') {
            return None;
        }
        (start + dots + 2, false)
    } else if tildes >= 3 {
        (start + tildes, true)
    } else {
        return None;
    };
    let end_mark = |c: Option<char>| c.is_none_or(|c| c.is_whitespace() || is_word(c));
    let arrow = match bytes.get(body) {
        Some(b'>') if two_way => return Some((body + 1, Arrow::TwoWay)),
        Some(b'>') => return Some((body + 1, Arrow::Plain)),
        Some(b'x') if end_mark(text[body + 1..].chars().next()) => {
            return Some((body + 1, Arrow::Cross));
        }
        Some(b'o') if end_mark(text[body + 1..].chars().next()) => {
            return Some((body + 1, Arrow::Circle));
        }
        _ if invisible => Arrow::Invisible,
        _ => Arrow::Open,
    };
    Some((body, arrow))
}

/// A Mermaid arrow with text at `at`: `-- text -->`, `== text ==>` or
/// `-. text .->`. The text may wrap once. Gives the text, the end of the
/// arrow and what it states.
///
/// `no_closer` holds bytes of a line from which an earlier call found no
/// closer. A text that starts there has fewer ends to try, so it finds none
/// either, and a line of many arrows is read once, not once per arrow.
fn text_link_at(
    text: &str,
    at: usize,
    no_closer: &mut Range<usize>,
) -> Option<(String, usize, Arrow)> {
    let bytes = text.as_bytes();
    let two_way = bytes.get(at) == Some(&b'<');
    let pos = at + usize::from(two_way);
    let rest = &text[pos..];
    let next = rest.get(2..).and_then(|tail| tail.chars().next());
    // Mermaid reads `A--text-->B` as a label, but `--x` and `--o` before a
    // name stay a cross and a circle, as `link_at` reads them.
    let bare = |c: char| is_word(c) && link_at(text, pos) == Some((pos + 2, Arrow::Open));
    let solid = (rest.starts_with("--") || rest.starts_with("=="))
        && next.is_some_and(|c| c.is_whitespace() || c == '"' || bare(c));
    let dotted = rest.starts_with("-.") && !matches!(next, Some('-' | '.'));
    if !solid && !dotted {
        return None;
    }
    let start = skip_while(text, pos + 2, char::is_whitespace);
    let closer = |from: usize| {
        let from = skip_while(text, from, char::is_whitespace);
        closer_at(bytes, from)
    };
    // The text is as short as it can be, and the regex of `measure.py` tries
    // a second line before it tries none. An end after a space finds the
    // closer that the end before the space found, so only an end after
    // another character is tried, and each space is skipped once.
    let line_end = text[start..].find('\n').map_or(text.len(), |n| start + n);
    if no_closer.contains(&start) && no_closer.end == line_end {
        return None;
    }
    for (offset, c) in text[start..line_end].char_indices() {
        let end = start + offset + c.len_utf8();
        if end == line_end && bytes.get(end) == Some(&b'\n') {
            let second = end + 1;
            let second_end = text[second..].find('\n').map_or(text.len(), |n| second + n);
            for (offset, c) in text[second..second_end].char_indices() {
                let end2 = second + offset + c.len_utf8();
                if c.is_whitespace() && end2 > second + c.len_utf8() {
                    continue;
                }
                if let Some((stop, arrow)) = closer(end2) {
                    let label = text[start..end2].to_owned();
                    return Some((label, stop, both(arrow, two_way)));
                }
            }
        }
        if c.is_whitespace() {
            continue;
        }
        if let Some((stop, arrow)) = closer(end) {
            return Some((text[start..end].to_owned(), stop, both(arrow, two_way)));
        }
    }
    *no_closer = start..line_end;
    None
}

fn both(arrow: Arrow, two_way: bool) -> Arrow {
    if two_way && arrow == Arrow::Plain {
        Arrow::TwoWay
    } else {
        arrow
    }
}

/// The end of the arrow that closes a text on a link, and what it states:
/// `-{2,}>`, `-{3,}`, `-{2,}[ox]`, `={2,}>`, `={3,}`, `.-+>` or `.-+`.
fn closer_at(bytes: &[u8], at: usize) -> Option<(usize, Arrow)> {
    let dashes = count(bytes, at, b'-');
    let after = bytes.get(at + dashes);
    if dashes >= 2 && after == Some(&b'>') {
        return Some((at + dashes + 1, Arrow::Plain));
    }
    if dashes >= 3 {
        return Some((at + dashes, Arrow::Open));
    }
    if dashes >= 2 && after == Some(&b'x') {
        return Some((at + dashes + 1, Arrow::Cross));
    }
    if dashes >= 2 && after == Some(&b'o') {
        return Some((at + dashes + 1, Arrow::Circle));
    }
    let equals = count(bytes, at, b'=');
    if equals >= 2 && bytes.get(at + equals) == Some(&b'>') {
        return Some((at + equals + 1, Arrow::Plain));
    }
    if equals >= 3 {
        return Some((at + equals, Arrow::Open));
    }
    if bytes.get(at) == Some(&b'.') {
        let dashes = count(bytes, at + 1, b'-');
        if dashes >= 1 {
            let end = at + 1 + dashes;
            return Some(if bytes.get(end) == Some(&b'>') {
                (end + 1, Arrow::Plain)
            } else {
                (end, Arrow::Open)
            });
        }
    }
    None
}

fn unquote(text: &str) -> &str {
    let mut text = text.trim();
    for mark in ['"', '`'] {
        if text.len() >= 2 && text.starts_with(mark) && text.ends_with(mark) {
            text = &text[1..text.len() - 1];
        }
    }
    text
}

/// Mermaid writes an entity as `#name;` or `#35;`. Both become characters,
/// as do the HTML forms `&name;` and `&#35;`.
fn decode(text: &str) -> String {
    let mut html = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('#') {
        html.push_str(&rest[..at]);
        let tail = &rest[at + 1..];
        let len = skip_while(tail, 0, is_word);
        // In `&#35;` the `#` belongs to an HTML reference that unescape reads.
        let html_form = rest[..at].ends_with('&');
        if !html_form && len > 0 && tail[len..].starts_with(';') {
            let name = &tail[..len];
            html.push('&');
            if name.bytes().all(|b| b.is_ascii_digit()) {
                html.push('#');
            }
            html.push_str(name);
            html.push(';');
            rest = &tail[len + 1..];
        } else {
            html.push('#');
            rest = tail;
        }
    }
    html.push_str(rest);
    unescape(&html)
}

/// The HTML character references in `text` as characters. A named
/// reference this table does not hold stays as it is.
fn unescape(text: &str) -> String {
    const NAMES: [(&str, char); 7] = [
        ("amp", '&'),
        ("lt", '<'),
        ("gt", '>'),
        ("quot", '"'),
        ("apos", '\''),
        ("nbsp", '\u{a0}'),
        ("hellip", '…'),
    ];
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at + 1..];
        let found = tail.find(';').and_then(|end| {
            let name = &tail[..end];
            let c = if let Some(number) = name.strip_prefix('#') {
                let value = match number.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                    None if !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) => {
                        number.parse().unwrap_or(u32::MAX)
                    }
                    None => return None,
                };
                if value == 0 {
                    '\u{fffd}'
                } else {
                    char::from_u32(value).unwrap_or('\u{fffd}')
                }
            } else {
                NAMES.iter().find(|(known, _)| *known == name)?.1
            };
            Some((c, end))
        });
        if let Some((c, end)) = found {
            out.push(c);
            rest = &tail[end + 1..];
        } else {
            out.push('&');
            rest = tail;
        }
    }
    out.push_str(rest);
    out
}

/// The next line break of a label at or after `from`: `<br>`, `<br/>`, a
/// written `\n` or a real one.
fn find_break(text: &str, from: usize) -> Option<Range<usize>> {
    let bytes = text.as_bytes();
    (from..bytes.len()).find_map(|at| match bytes[at] {
        b'\n' => Some(at..at + 1),
        b'\\' if bytes.get(at + 1) == Some(&b'n') => Some(at..at + 2),
        b'<' if text
            .get(at + 1..at + 3)
            .is_some_and(|br| br.eq_ignore_ascii_case("br")) =>
        {
            let mut end = skip_while(text, at + 3, char::is_whitespace);
            if bytes.get(end) == Some(&b'/') {
                end += 1;
            }
            (bytes.get(end) == Some(&b'>')).then_some(at..end + 1)
        }
        _ => None,
    })
}

fn split_breaks(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut from = 0;
    let mut at = 0;
    while let Some(found) = find_break(text, at) {
        parts.push(&text[from..found.start]);
        from = found.end;
        at = found.end;
    }
    parts.push(&text[from..]);
    parts
}

/// `text` with each match of `find` replaced by `with`.
fn replace_all(
    text: &str,
    with: &str,
    find: impl Fn(&str, usize) -> Option<Range<usize>>,
) -> String {
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    let mut at = 0;
    while at < text.len() {
        match find(text, at) {
            Some(found) if found.start == at => {
                out.push_str(&text[from..at]);
                out.push_str(with);
                from = found.end;
                at = found.end.max(at + 1);
            }
            _ => at += text[at..].chars().next().map_or(1, char::len_utf8),
        }
    }
    out.push_str(&text[from.min(text.len())..]);
    out
}

/// An HTML tag at `at`: `</?[a-zA-Z][^>]*>`.
fn tag_at(text: &str, at: usize) -> Option<Range<usize>> {
    let bytes = text.as_bytes();
    if bytes.get(at) != Some(&b'<') {
        return None;
    }
    let mut pos = at + 1;
    if bytes.get(pos) == Some(&b'/') {
        pos += 1;
    }
    if !bytes.get(pos)?.is_ascii_alphabetic() {
        return None;
    }
    let end = text[pos + 1..].find('>')? + pos + 1;
    Some(at..end + 1)
}

/// A Font Awesome icon at `at`: `\bfa[bkrs]?:fa-[\w-]+`.
fn icon_at(text: &str, at: usize) -> Option<Range<usize>> {
    if !text[at..].starts_with("fa") || text[..at].chars().next_back().is_some_and(is_word) {
        return None;
    }
    let bytes = text.as_bytes();
    let mut pos = at + 2;
    if matches!(bytes.get(pos), Some(b'b' | b'k' | b'r' | b's'))
        && text[pos + 1..].starts_with(":fa-")
    {
        pos += 1;
    }
    if !text[pos..].starts_with(":fa-") {
        return None;
    }
    pos += 4;
    let end = skip_while(text, pos, |c| is_word(c) || c == '-');
    (end > pos).then_some(at..end)
}

fn break_at(text: &str, at: usize) -> Option<Range<usize>> {
    find_break(text, at).filter(|found| found.start == at)
}

fn without_tags(text: &str) -> String {
    replace_all(text, "", tag_at)
}

/// The name that a raw Mermaid label gives: its first line that holds text,
/// with entities decoded, tags and icons removed and spaces squeezed.
fn plain(raw: &str, first_line: bool) -> String {
    let text = decode(unquote(raw));
    let text = if first_line {
        split_breaks(&text)
            .into_iter()
            .find(|part| !without_tags(part).trim().is_empty())
            .unwrap_or("")
            .to_owned()
    } else {
        text
    };
    clean(&text)
}

/// `text` with its breaks, tags and icons removed and its spaces squeezed.
fn clean(text: &str) -> String {
    let text = replace_all(text, " ", break_at);
    let text = without_tags(&text);
    let text = replace_all(&text, "", icon_at);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The lines of a raw Mermaid label after the one that [`plain`] takes as
/// the name, joined by a space. A label of one line has none.
fn note(raw: &str) -> Option<String> {
    let text = decode(unquote(raw));
    let parts = split_breaks(&text);
    let first = parts
        .iter()
        .position(|part| !without_tags(part).trim().is_empty())?;
    let rest: Vec<_> = parts[first + 1..]
        .iter()
        .map(|part| clean(part))
        .filter(|part| !part.is_empty())
        .collect();
    (!rest.is_empty()).then(|| rest.join(" "))
}

/// A name or a label, in double quotes when a bare one cannot hold it
/// (ADR-119). A double quote cannot stand in quotes, so it becomes `'`.
fn quoted(text: &str) -> String {
    let text = text.replace('"', "'");
    if bare(&text) {
        text
    } else {
        format!("\"{text}\"")
    }
}

/// The horsegirl name of each id, from its raw Mermaid label, in the order
/// that `items` gives them: each as (id, raw label, tag).
///
/// Mermaid keeps two nodes apart by id, and horsegirl by name, so two nodes
/// that share a label get two names: the second has its tag after it, which
/// is its id for a node. A subgraph is named first, so a node that shares
/// the name of its subgraph gets its id too. `levels` holds the ids whose
/// names must differ more, as `distinct` finds them.
fn names<'c>(
    items: impl Iterator<Item = (&'c str, Option<&'c str>, &'c str)>,
    levels: &BTreeMap<&str, usize>,
) -> BTreeMap<&'c str, String> {
    let mut names = BTreeMap::new();
    let mut taken = BTreeSet::new();
    for (id, raw, tag) in items {
        if names.contains_key(id) {
            continue;
        }
        // The file writes a `"` as `'` (ADR-119), so two names are kept
        // apart in that form, or two nodes could be written as one.
        let name = raw.map_or_else(String::new, |raw| plain(raw, true));
        let name = if name.is_empty() {
            tag.to_owned()
        } else {
            name
        };
        let name = name.replace('"', "'");
        let mut level = levels.get(id).copied().unwrap_or(0);
        let mut unique = suffixed(&name, tag, level);
        while taken.contains(&unique) {
            level += 1;
            unique = suffixed(&name, tag, level);
        }
        taken.insert(unique.clone());
        names.insert(id, unique);
    }
    names
}

/// The name of an id at `level`: the name alone, then the name with the tag
/// after it, then with a number after that. A name that is the tag itself
/// also gets the tag, so that the name changes at each level.
fn suffixed(name: &str, tag: &str, level: usize) -> String {
    match level {
        0 => name.to_owned(),
        1 => format!("{name} {tag}"),
        _ => format!("{name} {tag} {level}"),
    }
}

/// How far the name of each id must differ, so that `check` reads no name
/// as a typo of another. `draft` writes the file and the names at the levels
/// it is given.
///
/// E0412 reads a name written once that is one edit from a name written more
/// often as a typo. Mermaid keeps two nodes apart by id, so two such names
/// are two things, and a longer name for the rarer one makes them differ by
/// more. Only a name written once is raised, and each round makes one longer,
/// so it soon differs from every name written more often and the loop ends.
fn distinct<'c>(
    draft: impl Fn(&BTreeMap<&'c str, usize>) -> (String, BTreeMap<&'c str, String>),
) -> BTreeMap<&'c str, usize> {
    let mut levels = BTreeMap::new();
    loop {
        let (text, names) = draft(&levels);
        let mut raised = false;
        for diagnostic in crate::check::check(&text) {
            if diagnostic.code != "E0412" {
                continue;
            }
            let name = unquote(&text[diagnostic.span]);
            if let Some((id, _)) = names.iter().find(|(_, known)| known.as_str() == name) {
                *levels.entry(*id).or_insert(0) += 1;
                raised = true;
            }
        }
        if !raised {
            return levels;
        }
    }
}

impl Chart {
    /// Each subgraph, then each node, as [`names`] reads them.
    fn items(&self) -> impl Iterator<Item = (&str, Option<&str>, &str)> {
        let subgraphs = self
            .subgraphs
            .iter()
            .map(|(id, title)| (id.as_str(), Some(title.as_str()), id.as_str()));
        let nodes = self
            .order
            .iter()
            .map(|(id, label)| (id.as_str(), label.as_deref(), id.as_str()));
        subgraphs.chain(nodes)
    }
}

/// The horsegirl file: the links, then each thing with no link and no group,
/// then the groups.
fn write(chart: &Chart, levels: &BTreeMap<&str, usize>) -> String {
    let names = names(chart.items(), levels);
    let name = |id: &str| quoted(&names[id]);
    let mut lines = Vec::new();
    let mut linked = BTreeSet::new();
    for edge in &chart.edges {
        let label = edge.label.as_deref().map(|raw| plain(raw, false));
        let link = format!("{} -> {}", name(&edge.from), name(&edge.to));
        lines.push(match label {
            Some(label) if !label.is_empty() => format!("{link}: {}", quoted(&label)),
            _ => link,
        });
        linked.insert(edge.from.as_str());
        linked.insert(edge.to.as_str());
    }
    let is_subgraph = |id: &str| chart.subgraphs.iter().any(|(known, _)| known == id);
    // The other lines of a label are a `note` fact on the thing (item 121).
    let notes: BTreeMap<&str, String> = chart
        .subgraphs
        .iter()
        .map(|(id, title)| (id.as_str(), Some(title.as_str())))
        .chain(
            chart
                .order
                .iter()
                .map(|(id, label)| (id.as_str(), label.as_deref())),
        )
        .filter_map(|(id, raw)| Some((id, note(raw?)?)))
        .collect();
    for (id, _) in &chart.order {
        // A thing with a note has a line of its own below.
        if !linked.contains(id.as_str())
            && !chart.parent.contains_key(id)
            && !is_subgraph(id)
            && !notes.contains_key(id.as_str())
        {
            lines.push(name(id));
        }
    }
    // The facts go in the order of the names, not of the nodes: `draw --to
    // mermaid` writes the nodes in another order, and the file must come back
    // as it was.
    let mut facts: Vec<_> = notes
        .iter()
        .map(|(id, note)| {
            (
                &names[*id],
                format!("{} {{ note: {} }}", name(id), quoted(note)),
            )
        })
        .collect();
    facts.sort();
    lines.extend(facts.into_iter().map(|(_, line)| line));
    let mut parts: Vec<(&str, Vec<&str>)> = chart
        .subgraphs
        .iter()
        .map(|(id, _)| (id.as_str(), Vec::new()))
        .collect();
    let members = chart
        .subgraphs
        .iter()
        .map(|(id, _)| id)
        .chain(chart.order.iter().map(|(id, _)| id));
    for member in members {
        if let Some(group) = chart.parent.get(member)
            && let Some((_, inside)) = parts.iter_mut().find(|(id, _)| id == group)
            && !inside.contains(&member.as_str())
        {
            inside.push(member);
        }
    }
    if !parts.is_empty() {
        lines.push(String::new());
    }
    for (group, inside) in parts {
        if inside.is_empty() {
            lines.push(name(group));
        } else {
            let inside: Vec<_> = inside.into_iter().map(name).collect();
            lines.push(format!("{} {{ {} }}", name(group), inside.join(", ")));
        }
    }
    lines.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::check;
    use crate::diagnostic::LineIndex;
    use crate::model::lower;
    use crate::syntax::parse;

    fn text(source: &str) -> String {
        convert(source, "S").unwrap().text
    }

    /// The code and the line of each warning.
    fn warnings(source: &str) -> Vec<(&'static str, usize)> {
        let lines = LineIndex::new(source);
        let converted = convert(source, "S").unwrap();
        let found = converted.diagnostics.iter();
        found
            .map(|d| (d.code, lines.position(d.span.start).line))
            .collect()
    }

    #[test]
    fn a_label_becomes_the_name() {
        assert_eq!(
            text("graph TD\nA[Web app] --> B(Orders)\n"),
            "Web app -> Orders\n"
        );
    }

    /// The facts that the parsed file gives, as (thing, key, value).
    fn facts(text: &str) -> Vec<(String, String, String)> {
        let model = lower(&parse(text).tree);
        model
            .things
            .iter()
            .flat_map(|thing| {
                thing
                    .facts
                    .iter()
                    .map(|f| (thing.name.clone(), f.key.clone(), f.value.clone()))
            })
            .collect()
    }

    #[test]
    fn the_second_line_of_a_label_is_a_note_with_a_colon() {
        let converted = text("graph TD\napi[\"api<br/><sub>django :8000</sub>\"] --> db\n");
        assert_eq!(converted, "api -> db\napi { note: \"django :8000\" }\n");
        assert_eq!(
            facts(&converted),
            [("api".into(), "note".into(), "django :8000".into())]
        );
    }

    #[test]
    fn the_second_line_of_a_label_is_a_note_with_a_comma() {
        let converted = text("graph TD\nwally[\"wally<br/>install, list\"] --> db\n");
        assert_eq!(
            facts(&converted),
            [("wally".into(), "note".into(), "install, list".into())]
        );
    }

    #[test]
    fn a_label_of_one_line_has_no_note() {
        assert_eq!(note("Web app"), None);
        assert_eq!(note("Web<br/>"), None);
        assert_eq!(note("a<br/>b<br/>c"), Some("b c".into()));
    }

    #[test]
    fn two_nodes_labelled_true_are_two_things() {
        let source = "flowchart TD\n  A{x} -->|yes| T1[true]\n  A --> T2[true]\n";
        let converted = text(source);
        assert_eq!(converted, "x -> true: yes\nx -> true T2\n");
        let model = lower(&parse(&converted).tree);
        assert_eq!(model.things.len(), 3);
        assert_eq!(model.links.len(), 2);
    }

    #[test]
    fn a_name_with_a_byte_order_mark_stays_apart_from_one_with_a_space() {
        let converted = text("graph TD\nA[\"a#65279;b\"] --> B[\"a b\"]\n");
        let model = lower(&parse(&converted).tree);
        assert_eq!(model.things.len(), 2, "{converted}");
        assert_eq!(model.links.len(), 1, "{converted}");
    }

    #[test]
    fn a_node_named_as_its_subgraph_is_another_thing() {
        let source = "graph LR\nsubgraph M [Metrics]\n  m[Metrics] --> c[Collector]\nend\n";
        let converted = text(source);
        assert_eq!(
            converted,
            "Metrics m -> Collector\n\nMetrics { Metrics m, Collector }\n"
        );
        assert!(check(&converted).is_empty(), "{:?}", check(&converted));
    }

    #[test]
    fn a_name_one_edit_from_another_carries_its_id() {
        let source = "graph TD\nA[.jspk] --> B[.pjspk]\nA --> C[x]\n";
        let converted = text(source);
        assert_eq!(converted, ".jspk -> .pjspk B\n.jspk -> x\n");
        let errors = check(&converted)
            .into_iter()
            .filter(|d| d.code.starts_with('E'));
        assert_eq!(errors.count(), 0);
    }

    #[test]
    fn a_name_that_is_its_id_and_one_edit_from_another_carries_its_id() {
        let source = "graph TD\nab --> x\nab --> y\nabc --> x\n";
        let converted = text(source);
        assert_eq!(converted, "ab -> x\nab -> y\nabc abc -> x\n");
        assert!(check(&converted).is_empty(), "{:?}", check(&converted));
    }

    #[test]
    fn two_labels_that_differ_only_in_a_double_quote_are_two_things() {
        let converted = text("graph TD\nA[\"a#quot;b\"] --> B[\"a'b\"]\n");
        assert_eq!(converted, "a'b -> a'b B\n");
        assert_eq!(lower(&parse(&converted).tree).things.len(), 2);
    }

    #[test]
    fn a_crlf_file_converts_as_an_lf_file() {
        let lf = "graph TD\nA --> B\nB[Bee] --> C\nsubgraph S [Shop]\nC\nend\n";
        let crlf = lf.replace('\n', "\r\n");
        assert_eq!(text(&crlf), text(lf));
        assert_eq!(text(lf), "A -> Bee\nBee -> C\n\nShop { C }\n");
    }

    #[test]
    fn a_crlf_file_with_no_final_line_feed_converts_as_an_lf_file() {
        let crlf = "graph TD\r\nB[Bee] --> C\r\nA --> B\r";
        let converted = text(crlf);
        assert_eq!(converted, text("graph TD\nB[Bee] --> C\nA --> B"));
        assert_eq!(converted, "Bee -> C\nA -> Bee\n");
        assert_eq!(lower(&parse(&converted).tree).things.len(), 3);
    }

    #[test]
    fn a_lone_carriage_return_is_space() {
        for source in [
            "graph TD\n\rA --> B\n",
            "graph TD\nA --> B\r \n",
            "graph TD\nA\r-->B\n",
            "graph TD\nA \r --> B\n",
        ] {
            assert_eq!(text(source), "A -> B\n", "{source:?}");
            assert!(warnings(source).is_empty(), "{source:?}");
        }
    }

    #[test]
    fn a_label_is_written_as_check_fixes_it() {
        // `fix` writes these two lines as `A -> B: yes` (BUG-193).
        for line in [
            "A -->|yes| B",
            "A -- yes --> B",
            "A -.->|yes| B",
            "A == yes ==> B",
        ] {
            assert_eq!(
                text(&format!("graph TD\n{line}\n")),
                "A -> B: yes\n",
                "{line}"
            );
        }
    }

    #[test]
    fn a_name_or_label_that_needs_quotes_gets_them() {
        assert_eq!(
            text("graph TD\nA[Sensors: wind] -->|a, b| B[\"Done?\"]\n"),
            "\"Sensors: wind\" -> \"Done?\": \"a, b\"\n"
        );
    }

    #[test]
    fn a_name_that_holds_a_mermaid_arrow_keeps_its_quotes() {
        for (source, want) in [
            ("A[\"x ==> y\"] --> B", "\"x ==> y\" -> B\n"),
            ("A[\"a --- b\"] --> B", "\"a --- b\" -> B\n"),
            ("A[\"a ~~~ b\"] --> B", "\"a ~~~ b\" -> B\n"),
            // The reader ends an arrow at a `|` as well as at a space.
            ("A[\"p ---|q\"] --> B", "\"p ---|q\" -> B\n"),
            ("A[\"p --x|q\"] --> B", "\"p --x|q\" -> B\n"),
            ("A[\"p --o|q\"] --> B", "\"p --o|q\" -> B\n"),
            ("A[\"p ~~~|q\"] --> B", "\"p ~~~|q\" -> B\n"),
            ("A[\"p ==>|q\"] --> B", "\"p ==>|q\" -> B\n"),
            (
                "subgraph s1 [x ~~~ y]\nC --> D\nend",
                "C -> D\n\n\"x ~~~ y\" { C, D }\n",
            ),
            (
                "subgraph s1 [x ---|y]\nC --> D\nend",
                "C -> D\n\n\"x ---|y\" { C, D }\n",
            ),
        ] {
            let converted = text(&format!("graph TD\n{source}\n"));
            assert_eq!(converted, want, "{source:?}");
            let found = check(&converted);
            assert!(found.is_empty(), "{source:?}: {found:?}");
        }
    }

    #[test]
    fn a_name_that_ends_in_a_semicolon_keeps_its_quotes() {
        for (source, want) in [
            ("A --> B[\";\"]", "A -> \";\"\n"),
            ("A --> B[\"b;\"]", "A -> \"b;\"\n"),
            ("A -->|x ;| B", "A -> B: \"x ;\"\n"),
        ] {
            let converted = text(&format!("graph TD\n{source}\n"));
            assert_eq!(converted, want, "{source:?}");
            let found = check(&converted);
            assert!(found.is_empty(), "{source:?}: {found:?}");
        }
    }

    /// The reader gives back each name that `quoted` writes, bare or quoted.
    #[test]
    fn the_reader_gives_back_each_quoted_name() {
        let names = [
            "a", "a b", ";", "b;", "a ;", "a;b", "?", "a ?", "a?b", "-x", "a -x", "#a", "a #b",
            "show", "show x", "story", "a -> b", "a->b", "a, b", "a: b", "a{b}", "a@b", "a ---|b",
            "a --x|b", "a --o|b", "a ~~~|b", "a ==>|b", "a --- b", "a ~~~ b", "a ==> b", "a <-> b",
            "a -.-> b", "a | b", "a|b", "|", "---", "a -- b", "a - b", "a 'b'", "x y z",
        ];
        for name in names {
            let source = format!("{} -> {}: {}\n", quoted(name), quoted("end"), quoted(name));
            let parsed = parse(&source);
            assert!(
                parsed.diagnostics.is_empty(),
                "{name:?}: {:?}",
                parsed.diagnostics
            );
            let model = lower(&parsed.tree);
            let found: Vec<_> = model.things.iter().map(|t| t.name.as_str()).collect();
            assert_eq!(found, [name, "end"], "{source:?}");
            assert_eq!(model.links[0].labels, [name], "{source:?}");
            let found = check(&source);
            assert!(found.is_empty(), "{source:?}: {found:?}");
        }
    }

    #[test]
    fn arrows_convert_as_w0112_says() {
        let plain = "A -> B\n";
        let cases = [
            ("A <--> B", "A -> B\nB -> A\n", vec![]),
            ("A <-> B", "A -> B\nB -> A\n", vec![]),
            ("A -.-> B", plain, vec![]),
            ("A ==> B", plain, vec![]),
            ("A --- B", plain, vec![("W0601", 2)]),
            ("A --x B", plain, vec![("W0601", 2)]),
            ("A --o B", plain, vec![("W0601", 2)]),
            ("A ~~~ B", "A\nB\n", vec![("W0601", 2)]),
        ];
        for (line, want, warned) in cases {
            let source = format!("graph TD\n{line}\n");
            assert_eq!(text(&source), want, "{line}");
            assert_eq!(warnings(&source), warned, "{line}");
        }
    }

    #[test]
    fn a_cross_is_never_a_rule() {
        let converted = text("graph TD\nA --x B\n");
        let model = lower(&parse(&converted).tree);
        assert_eq!(model.rules.len(), 0);
        assert_eq!(model.links.len(), 1);
    }

    #[test]
    fn a_line_convert_does_not_understand_is_named() {
        let source = "graph TD\nA --> B\nA --> |open\nC --> D\n";
        assert_eq!(warnings(source), [("W0600", 3)]);
        assert_eq!(text(source), "A -> B\nC -> D\n");
        // An arrow with no target states no link, so it gets no W0601.
        assert_eq!(warnings("graph TD\nA --x |open\n"), [("W0600", 2)]);
    }

    #[test]
    fn a_line_convert_does_not_understand_states_nothing() {
        for (source, want) in [
            ("A --> B junk junk [", "P -> Q\n"),
            ("A -->|\"x ---|y\"| B", "P -> Q\n"),
            ("A --- B junk [", "P -> Q\n"),
            // A node that a line before names keeps its place and its label.
            ("P[Web] --> C junk [", "P -> Q\n"),
            // The subgraph line is understood, and the failed line puts no
            // node in it.
            ("subgraph S\nP[Web] junk [\nend", "P -> Q\n\nS\n"),
        ] {
            let source = format!("graph TD\nP --> Q\n{source}\n");
            assert_eq!(text(&source), want, "{source:?}");
            let codes: Vec<_> = warnings(&source).into_iter().map(|w| w.0).collect();
            assert_eq!(codes, ["W0600"], "{source:?}");
        }
    }

    #[test]
    fn a_line_that_fails_after_a_wrapped_link_keeps_the_lines_before_it() {
        let source = "graph TD\nA --> B\n--> C junk [\n";
        assert_eq!(text(source), "A -> B\n");
        assert_eq!(warnings(source), [("W0600", 3)]);
        let converted = convert(source, "S").unwrap();
        let span = converted.diagnostics[0].span.clone();
        assert_eq!(&source[span], "--> C junk [");
        // A label that the line before sets stays.
        let source = "graph TD\nA[Web] --> B\n--> C junk [\n";
        assert_eq!(text(source), "Web -> B\n");
    }

    #[test]
    fn metadata_with_no_close_on_its_line_is_named() {
        let source = "graph TD\nA@{ shape: rect\nB --> C\nD{decision}\n";
        assert_eq!(warnings(source), [("W0600", 2)]);
        let converted = text(source);
        assert_eq!(converted, "B -> C\ndecision\n");
        let errors: Vec<_> = check(&converted)
            .into_iter()
            .filter(|d| d.code.starts_with('E'))
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(text("graph TD\nA@{ label: \"Web\" } --> B\n"), "Web -> B\n");
    }

    #[test]
    fn a_subgraph_inside_itself_or_its_own_part_converts_to_a_file_that_checks() {
        for (source, warned) in [
            (
                "subgraph S\nsubgraph S\nA --> B\nend\nend",
                vec![("W0600", 3)],
            ),
            (
                "subgraph X\nsubgraph Y\nA\nend\nend\nsubgraph Y\nsubgraph X\nB\nend\nend",
                vec![("W0600", 8)],
            ),
            ("subgraph X\nsubgraph Y\nX\nend\nend", vec![("W0600", 4)]),
            (
                "subgraph X\nsubgraph Y\nsubgraph X\nA\nend\nend\nend",
                vec![("W0600", 4)],
            ),
            // Two subgraphs name `Y`, and `P` closes first, so `Y` is in `P`
            // and not in `X`. Then `X` inside `Y` closes no loop.
            (
                "subgraph P\nY\nend\nsubgraph X\nY\nend\nsubgraph Y\nX\nend",
                vec![],
            ),
        ] {
            let source = format!("graph TD\n{source}\n");
            assert_eq!(warnings(&source), warned, "{source:?}");
            let converted = text(&source);
            let errors: Vec<_> = check(&converted)
                .into_iter()
                .filter(|d| d.code.starts_with('E'))
                .collect();
            assert!(errors.is_empty(), "{source:?}\n{converted}\n{errors:?}");
        }
        let source = "graph TD\nsubgraph P\nY\nend\nsubgraph X\nY\nend\nsubgraph Y\nX\nend\n";
        assert_eq!(text(source), "\nP { Y }\nX\nY { X }\n");
    }

    #[test]
    fn a_byte_order_mark_before_the_header_is_skipped() {
        let source = "\u{feff}graph TD\nA --> B\n";
        assert_eq!(text(source), "A -> B\n");
        assert_eq!(warnings(source), []);
        let source = "\u{feff}graph TD\nA --> B junk [\n";
        let converted = convert(source, "S").unwrap();
        assert_eq!(
            &source[converted.diagnostics[0].span.clone()],
            "A --> B junk ["
        );
    }

    #[test]
    fn text_between_two_arrows_with_no_space_is_a_label() {
        for line in ["A--text-->B", "A==text==>B", "A--text---B"] {
            let source = format!("graph TD\n{line}\n");
            assert_eq!(text(&source), "A -> B: text\n", "{line}");
        }
        assert_eq!(warnings("graph TD\nA--text-->B\n"), []);
        // `--x` and `--o` before a name stay a cross and a circle.
        assert_eq!(text("graph TD\nA --x B --> C\n"), "A -> B\nB -> C\n");
        assert_eq!(text("graph TD\nA--oB-->C\n"), "A -> B\nB -> C\n");
    }

    /// Before BUG-220, `check` walked every link at each level of a deep
    /// chart, and this test took minutes.
    #[test]
    fn a_deep_chart_and_a_long_line_convert() {
        let deep: String = (0..200)
            // Each number is in a name twice, so that no two names are one
            // edit apart and `distinct` has nothing to raise.
            .map(|i| format!("subgraph S{i}s{i}\nN{i}n{i} --> M{i}m{i}\n"))
            .chain((0..200).map(|_| "end\n".to_owned()))
            .collect();
        let converted = text(&format!("graph TD\n{deep}"));
        assert_eq!(converted.lines().filter(|l| l.contains('{')).count(), 200);
        let errors = check(&converted)
            .into_iter()
            .filter(|d| d.code.starts_with('E'));
        assert_eq!(errors.count(), 0);
        let long = format!(
            "graph TD\nA -- x{}y\n{}\n",
            " ".repeat(10_000),
            "A--".repeat(3_333)
        );
        assert_eq!(convert(&long, "S").unwrap().diagnostics.len(), 3_333);
    }

    #[test]
    fn flowchart_elk_is_a_flowchart() {
        assert_eq!(text("flowchart-elk TD\nA --> B\n"), "A -> B\n");
        assert_eq!(text("flowchart-elk\nA --> B\n"), "A -> B\n");
        assert!(convert("flowchart-x TD\nA --> B\n", "S").is_err());
    }

    #[test]
    fn a_character_of_several_bytes_is_read_whole() {
        // The id reader looks for an arrow at every byte: 0124.mmd once broke it.
        assert_eq!(text("graph TD\n前端 --> 観[後端]\n"), "前端 -> 後端\n");
        assert_eq!(text("graph 観\nA --> B\n"), "A -> B\n");
    }

    #[test]
    fn front_matter_comments_styles_and_the_header_state_nothing() {
        let source = "---\ntitle: x\n---\n%% a note\nflowchart LR;\n  A --> B\n  style A fill:#f9f\n  classDef c fill:#000\n  click A call\n";
        assert_eq!(text(source), "A -> B\n");
        assert_eq!(warnings(source), []);
    }

    #[test]
    fn a_node_two_subgraphs_name_is_in_the_one_that_closes_first() {
        // Mermaid adds a subgraph at its `end`, and the first one added keeps
        // a node (0106.mmd).
        let source = "graph TD\nsubgraph Outer\n  A --> B\n  subgraph Inner\n    B\n  end\nend\n";
        assert_eq!(text(source), "A -> B\n\nOuter { Inner, A }\nInner { B }\n");
    }

    #[test]
    fn an_edge_drawn_twice_is_one_line() {
        let source = "graph TD\nA --> B\nA --> B\nA -->|x| B\nA -->|x| B\n";
        assert_eq!(text(source), "A -> B\nA -> B: x\n");
    }

    #[test]
    fn subgraphs_become_groups() {
        let source = "graph TD\nsubgraph Outer\n  subgraph inner [Inner part]\n    A\n  end\n  B\nend\nA --> B\n";
        assert_eq!(
            text(source),
            "A -> B\n\nOuter { Inner part, B }\nInner part { A }\n"
        );
    }

    #[test]
    fn a_diagram_that_is_no_flowchart_is_refused() {
        for (source, word) in [
            ("pie title Pets\n\"Dogs\" : 3\n", "`pie`"),
            ("classDiagram\nA <|-- B\n", "`classDiagram`"),
            ("", "no Mermaid header"),
        ] {
            let error = convert(source, "S").unwrap_err();
            assert_eq!(error.code, "E0600");
            for name in [word, "`flowchart`", "`graph`", "`sequenceDiagram`"] {
                assert!(error.message.contains(name), "{name}: {}", error.message);
            }
        }
    }

    #[test]
    fn entities_tags_and_breaks_are_read() {
        assert_eq!(plain("\"a &lt;3 #35;\"", false), "a <3 #");
        assert_eq!(plain("\"x &#38; y\"", false), "x & y");
        assert_eq!(plain("\"x &#x26; y\"", false), "x & y");
        assert_eq!(plain("\"Dataset&#91;Row&#93;\"", false), "Dataset[Row]");
        assert_eq!(plain("Title<br/>more", true), "Title");
        assert_eq!(plain("<b>Bold</b> fa:fa-car x", false), "Bold x");
        assert_eq!(plain("観<br>x", false), "観 x");
    }
}
