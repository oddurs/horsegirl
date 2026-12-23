//! Tokens to the tree.
//!
//! Every function appends what it reads to a list of children before it can
//! fail, so an error never drops a token and the tree stays lossless.

use crate::sort;
use std::ops::Range;

use super::lexer::{Foreign, foreign, lex};
use super::{Confidence, Diagnostic, Edit, Element, Fix, Node, NodeKind, Parse, Token, TokenKind};
use crate::check::{LENSES, near_lens};

/// Braces nest this deep and no deeper. The parser calls itself once for each
/// level, so a file of ten thousand `{` must not reach the end of the stack.
const MAX_DEPTH: usize = 64;

/// A message quotes this many characters of the source and no more. A line of
/// a megabyte with an error in each fact must not give a megabyte for each.
const MAX_QUOTE: usize = 60;

/// A fix quotes a text of this many bytes and no more. A longer text gets the
/// message and no fix, so the cost of one diagnostic does not grow with its
/// line. Braces that do not pair the way the parser reads them can make one
/// text of most of a line, and each fix once held a copy of it.
const MAX_FIX: usize = 200;

type Children<'s> = Vec<Element<'s>>;

pub(super) fn parse(source: &str) -> Parse<'_> {
    let tokens = lex(source);
    let mut parser = Parser {
        source,
        closes: closes(&tokens),
        in_link: in_link(&tokens),
        tokens,
        pos: 0,
        last: None,
        habits: Vec::new(),
        glued: Vec::new(),
        foreign: None,
        diagnostics: Vec::new(),
        show: None,
        in_story: false,
    };
    let mut children = Vec::new();
    loop {
        parser.lines(0, &mut children);
        if parser.kind().is_none() {
            break;
        }
        // `lines` stops at a `}`. Outside every block, that brace closes nothing.
        parser.diagnostics.push(diagnostic(
            "E0003",
            parser.span_at(parser.pos),
            "This `}` closes nothing. Remove it, or add the `{` that it closes.",
        ));
        let from = children.len();
        parser.bump(&mut children);
        wrap(&mut children, from, NodeKind::Error);
    }
    keep_glued_guesses(&children, &mut parser.diagnostics);
    // An unclosed brace is reported at the end of the file. Sorting puts it
    // back where the brace is.
    sort::by_key(&mut parser.diagnostics, |d| (d.span.start, d.code));
    drop_overlapping_fixes(&mut parser.diagnostics);
    Parse {
        tree: Node {
            kind: NodeKind::File,
            children,
        },
        diagnostics: parser.diagnostics,
    }
}

/// Drops each W0111 whose name the file also writes, with its `?`, where the
/// `?` cannot be a guess mark: `Ok? -> Yes`, or `"Ok?"`. That file uses the
/// name with its `?`, and the fix would turn a firm link to the thing into a
/// guess to a new thing. One line cannot see this, so the pass runs on the
/// whole tree.
fn keep_glued_guesses(children: &Children<'_>, diagnostics: &mut Vec<Diagnostic>) {
    let glued: Vec<Range<usize>> = diagnostics
        .iter()
        .filter(|d| d.code == "W0111")
        .map(|d| d.span.clone())
        .collect();
    if glued.is_empty() {
        return;
    }
    let mut names = Vec::new();
    thing_names(children, false, &mut names);
    let firm: Vec<&str> = names
        .iter()
        .filter(|(span, _)| !glued.contains(span))
        .map(|(_, text)| text.as_str())
        .collect();
    diagnostics.retain(|d| {
        d.code != "W0111"
            || !names
                .iter()
                .any(|(span, text)| *span == d.span && firm.contains(&text.as_str()))
    });
}

/// The span and the text of each name of a thing, as the model reads it: the
/// text inside quotes, or the words with one space between them.
fn thing_names(children: &Children<'_>, in_names: bool, into: &mut Vec<(Range<usize>, String)>) {
    for child in children {
        let Element::Node(node) = child else {
            continue;
        };
        if in_names && node.kind == NodeKind::Name {
            let tokens: Vec<&Token<'_>> = node
                .children
                .iter()
                .filter_map(|element| match element {
                    Element::Token(token) => Some(token),
                    Element::Node(_) => None,
                })
                .collect();
            let (Some(first), Some(last)) = (tokens.first(), tokens.last()) else {
                continue;
            };
            let text = match tokens.as_slice() {
                [token] if token.kind == TokenKind::Quoted => {
                    token.text[1..token.text.len() - 1].to_owned()
                }
                _ => tokens
                    .iter()
                    .map(|token| match token.kind {
                        TokenKind::Space => " ",
                        _ => token.text,
                    })
                    .collect(),
            };
            into.push((first.start..last.span().end, text));
        } else {
            thing_names(&node.children, node.kind == NodeKind::Names, into);
        }
    }
}

/// Takes the fix off each diagnostic whose fix overlaps the fix of an earlier
/// one, so that a tool can apply every fix of one parse.
///
/// The earlier fix is the outer one: in `A { note: x {B@y} }` the value and
/// the block inside it each need quotes. Quotes around the whole value repair
/// both, and the inner fix would cut into them.
fn drop_overlapping_fixes(diagnostics: &mut [Diagnostic]) {
    let mut end = 0;
    for diagnostic in diagnostics {
        let Some(fix) = &diagnostic.fix else {
            continue;
        };
        let span = fix.span();
        if span.start < end {
            diagnostic.fix = None;
        } else {
            end = span.end;
        }
    }
}

/// For each `{`, the index of the `}` that closes it on the same line. The
/// braces of a line are matched once here, so no later question about a brace
/// reads the rest of its line.
fn closes(tokens: &[Token<'_>]) -> Vec<Option<usize>> {
    let mut closes = vec![None; tokens.len()];
    let mut open = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        match token.kind {
            TokenKind::Newline => open.clear(),
            TokenKind::Open => open.push(index),
            TokenKind::Close => {
                if let Some(start) = open.pop() {
                    closes[start] = Some(index);
                }
            }
            _ => {}
        }
    }
    closes
}

/// For each `{`, whether an arrow or `-x` is on its line in the same block.
/// In `A -> B {x}` one is, and in `X { A -> B } Team {x}` and
/// `A -> X { Team {x} }` the arrow is in another block than `{x}`. The lines
/// are read once here, as for `closes`: a scan of the line for each `{` made
/// a long line quadratic.
fn in_link(tokens: &[Token<'_>]) -> Vec<bool> {
    let mut in_link = vec![false; tokens.len()];
    // One entry for each block that is open at the current token, the line
    // itself first: whether the block has an arrow at its own depth so far,
    // and the `{` tokens at that depth that wait for the answer.
    let mut blocks: Vec<(bool, Vec<usize>)> = vec![(false, Vec::new())];
    let mut settle = |(arrow, opens): (bool, Vec<usize>)| {
        for open in opens {
            in_link[open] = arrow;
        }
    };
    for (index, token) in tokens.iter().enumerate() {
        match token.kind {
            TokenKind::Newline => {
                blocks.drain(..).for_each(&mut settle);
                blocks.push((false, Vec::new()));
            }
            TokenKind::Open => {
                if let Some((_, opens)) = blocks.last_mut() {
                    opens.push(index);
                }
                blocks.push((false, Vec::new()));
            }
            // A `}` that closes nothing on its line leaves the line open.
            TokenKind::Close if blocks.len() > 1 => {
                if let Some(block) = blocks.pop() {
                    settle(block);
                }
            }
            TokenKind::Arrow | TokenKind::Cross => {
                if let Some((arrow, _)) = blocks.last_mut() {
                    *arrow = true;
                }
            }
            _ => {}
        }
    }
    blocks.drain(..).for_each(settle);
    in_link
}

/// The start of `text` for a message, with `...` in place of the rest when
/// the text is long.
fn quote(text: &str) -> String {
    match text.char_indices().nth(MAX_QUOTE) {
        Some((cut, _)) => format!("{}...", &text[..cut]),
        None => text.to_owned(),
    }
}

fn diagnostic(code: &'static str, span: Range<usize>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        code,
        span,
        message: message.into(),
        fix: None,
    }
}

/// Moves the children from `from` to the end into one new node.
fn wrap(children: &mut Children<'_>, from: usize, kind: NodeKind) {
    let inside = children.split_off(from);
    children.push(Element::Node(Node {
        kind,
        children: inside,
    }));
}

/// Takes the half-built nodes of a bad line apart. Blocks stay whole, because
/// the lines inside them were read on their own.
fn flatten<'s>(children: Children<'s>, flat: &mut Children<'s>) {
    for child in children {
        match child {
            Element::Node(node) if node.kind != NodeKind::Block => flatten(node.children, flat),
            other => flat.push(other),
        }
    }
}

/// One name or one fact in a list.
struct Entry {
    /// The index of the first token.
    start: usize,
    /// The index of the first token of the value, when the entry is a fact.
    value: Option<usize>,
}

/// A text that double quotes can hold.
#[derive(Clone, Copy, PartialEq)]
enum Text {
    Name,
    Value,
    Label,
}

impl Text {
    fn word(self) -> &'static str {
        match self {
            Text::Name => "name",
            Text::Value => "value",
            Text::Label => "label",
        }
    }
}

/// A Mermaid arrow that horsegirl has no form for, and what W0112 needs to
/// say what to write instead.
struct ForeignArrow {
    kind: Foreign,
    /// The arrow token.
    arrow: Range<usize>,
    /// The change from `-.->` or `==>` to `->`.
    edit: Option<Edit>,
    /// For `<->`: the names before the arrow, the names after it, and the end
    /// of the line's text. None when the line cannot be split in two safely.
    two_way: Option<(Range<usize>, Range<usize>, usize)>,
    /// For the dotted label `A -. yes .-> B`: the name that the line states,
    /// `A -. yes .`. The arrow then runs from `-.` to the end of `->`.
    named: Option<Range<usize>>,
}

struct Parser<'s> {
    source: &'s str,
    tokens: Vec<Token<'s>>,
    /// The `}` that closes each `{` on its line. See `closes`.
    closes: Vec<Option<usize>>,
    /// Whether each `{` is in a link. See `in_link`.
    in_link: Vec<bool>,
    pos: usize,
    /// The first token of the last text that the current fact read, and what
    /// the text is. A `@` or an arrow that cannot be read is a part of it.
    last: Option<(usize, Text)>,
    /// The edits that turn the Mermaid habits of the current fact into the
    /// canonical form. See `note_habits`.
    habits: Vec<Edit>,
    /// The W0111 warnings of the current fact. A line that fails to read
    /// states nothing, so they are kept only when it reads.
    glued: Vec<Diagnostic>,
    /// The Mermaid arrow with no horsegirl form in the current fact.
    foreign: Option<ForeignArrow>,
    diagnostics: Vec<Diagnostic>,
    /// The state of the `show` line that is being read. See `ends_show_text`.
    show: Option<ShowText>,
    /// The lines that are being read are inside a story, where a line is a
    /// link and never a fact.
    in_story: bool,
}

/// Whether the tokens of a bad line, from its first token up to a token, hold
/// an arrow and then a colon outside their blocks. The parser asks at each `{`
/// of the line, so the scan goes on from where the last question stopped. A
/// scan from the start for each `{` makes a long line quadratic.
struct LinkColon {
    next: usize,
    depth: usize,
    arrow: bool,
    found: bool,
}

impl LinkColon {
    fn new(start: usize) -> Self {
        LinkColon {
            next: start,
            depth: 0,
            arrow: false,
            found: false,
        }
    }

    /// The answer for the tokens before `pos`.
    fn before(&mut self, tokens: &[Token<'_>], pos: usize) -> bool {
        for token in tokens.get(self.next..pos).unwrap_or_default() {
            match token.kind {
                TokenKind::Open => self.depth += 1,
                TokenKind::Close => self.depth = self.depth.saturating_sub(1),
                TokenKind::Arrow | TokenKind::Cross if self.depth == 0 => self.arrow = true,
                TokenKind::Colon if self.depth == 0 && self.arrow => self.found = true,
                _ => {}
            }
        }
        self.next = self.next.max(pos);
        self.found
    }
}

/// A clause of a `show` line.
#[derive(Clone, Copy, PartialEq)]
enum Clause {
    /// `of`, `from` or `by` and a name.
    Arg,
    /// `at depth` and a number.
    Depth,
    /// `where`, a field, `is` and a value.
    Where,
    /// Braces that bind channels to fields.
    Dials,
}

/// What ends a bare text on a `show` line.
struct ShowText {
    /// The clauses of the line so far, and the clause that is being read.
    seen: Vec<Clause>,
    /// The text is the field of a `where` clause, so `is` ends it.
    field: bool,
}

impl<'s> Parser<'s> {
    fn kind_at(&self, index: usize) -> Option<TokenKind> {
        self.tokens.get(index).map(|token| token.kind)
    }

    fn kind(&self) -> Option<TokenKind> {
        self.kind_at(self.pos)
    }

    /// The index of the first token at or after `index` that is not a space.
    fn skip(&self, mut index: usize) -> usize {
        while self.kind_at(index) == Some(TokenKind::Space) {
            index += 1;
        }
        index
    }

    /// The kind of the next token that is not a space.
    fn next(&self) -> Option<TokenKind> {
        self.kind_at(self.skip(self.pos))
    }

    /// The bytes of the token at `index`, or the end of the source.
    fn span_at(&self, index: usize) -> Range<usize> {
        self.tokens
            .get(index)
            .map_or(self.source.len()..self.source.len(), Token::span)
    }

    /// The byte offset where the token before the current one ends.
    fn here(&self) -> usize {
        self.span_at(self.pos).start
    }

    fn is_word(&self, index: usize, text: &str) -> bool {
        self.tokens
            .get(index)
            .is_some_and(|token| token.kind == TokenKind::Word && token.text == text)
    }

    /// A `?` is a guess mark only when it ends the fact. Anywhere else it is a
    /// word of a name or of a label.
    fn is_guess(&self, index: usize) -> bool {
        self.is_word(index, "?")
            && matches!(
                self.kind_at(self.skip(index + 1)),
                None | Some(
                    TokenKind::Newline | TokenKind::At | TokenKind::Close | TokenKind::Semi
                )
            )
    }

    fn at_line_end(&self) -> bool {
        matches!(
            self.next(),
            None | Some(TokenKind::Newline | TokenKind::Close | TokenKind::Semi)
        )
    }

    fn bump(&mut self, into: &mut Children<'s>) {
        self.bump_as(None, into);
    }

    fn bump_as(&mut self, kind: Option<TokenKind>, into: &mut Children<'s>) {
        if let Some(&token) = self.tokens.get(self.pos) {
            into.push(Element::Token(Token {
                kind: kind.unwrap_or(token.kind),
                ..token
            }));
            self.pos += 1;
        }
    }

    fn spaces(&mut self, into: &mut Children<'s>) {
        while self.kind() == Some(TokenKind::Space) {
            self.bump(into);
        }
    }

    /// Reads lines until the end of the file or a `}`.
    fn lines(&mut self, depth: usize, into: &mut Children<'s>) {
        loop {
            match self.kind() {
                None | Some(TokenKind::Close) => return,
                Some(TokenKind::Space | TokenKind::Newline | TokenKind::Comment) => self.bump(into),
                Some(_) if depth == 0 && self.is_header(into) => self.header(into),
                Some(_) => self.statement(depth, into),
            }
        }
    }

    /// Whether the current line is a Mermaid header, `graph TD` or
    /// `flowchart LR`, and no fact comes before it. The same words on a later
    /// line, or in quotes, name a thing.
    fn is_header(&self, before: &Children<'s>) -> bool {
        let first = before.iter().all(|element| {
            matches!(
                element,
                Element::Token(token)
                    if matches!(token.kind, TokenKind::Space | TokenKind::Newline | TokenKind::Comment)
            )
        });
        if !first || !(self.is_word(self.pos, "graph") || self.is_word(self.pos, "flowchart")) {
            return false;
        }
        let mut index = self.skip(self.pos + 1);
        if ["TD", "TB", "BT", "LR", "RL"]
            .iter()
            .any(|direction| self.is_word(index, direction))
        {
            index = self.skip(index + 1);
        }
        if self.kind_at(index) == Some(TokenKind::Semi) {
            index = self.skip(index + 1);
        }
        matches!(self.kind_at(index), None | Some(TokenKind::Newline))
    }

    /// Reads a Mermaid header line as a comment, so that it states no thing.
    /// The note removes the line with its line feed.
    fn header(&mut self, into: &mut Children<'s>) {
        let start = self.span_at(self.pos).start;
        let mut end = start;
        while !matches!(self.kind(), None | Some(TokenKind::Newline)) {
            end = self.span_at(self.pos).end;
            self.pos += 1;
        }
        // One token, so the formatter keeps the line whole.
        into.push(Element::Token(Token {
            kind: TokenKind::Comment,
            text: &self.source[start..end],
            start,
        }));
        // The line break may be `\r\n`, one token of two bytes.
        let line_end = if self.kind().is_some() {
            self.span_at(self.pos).end
        } else {
            end
        };
        self.diagnostics.push(Diagnostic {
            fix: Some(Fix {
                confidence: Confidence::Safe,
                description: "Remove the header line.".to_owned(),
                edits: vec![Edit {
                    span: start..line_end,
                    text: String::new(),
                }],
            }),
            ..diagnostic(
                "N0101",
                start..end,
                format!(
                    "`{}` is a Mermaid header. horsegirl has no header line and draws the picture with `show`, so the line is ignored. Remove it.",
                    quote(&self.source[start..end])
                ),
            )
        });
    }

    /// Reads one fact. A fact that cannot be read becomes an `Error` node that
    /// runs to the end of its line.
    fn statement(&mut self, depth: usize, into: &mut Children<'s>) {
        let mut children = Vec::new();
        self.last = None;
        let start = self.pos;
        let outer = std::mem::take(&mut self.habits);
        let outer_glued = std::mem::take(&mut self.glued);
        let outer_foreign = self.foreign.take();
        let mut habits = None;
        let fact = self.fact(depth, &mut children);
        let kind = match fact {
            Ok(kind) => {
                habits = Some(kind);
                kind
            }
            Err(error) => {
                // `open` stops at the `{` that nests too deep. The `{` pairs
                // with its `}` whatever follows it on the line, so that the
                // `}` does not close the group around it.
                let too_deep = error.code == "E0007";
                let error_at = self.diagnostics.len();
                self.diagnostics.push(error);
                if too_deep && self.kind() == Some(TokenKind::Open) {
                    self.skip_block(&mut children);
                }
                let mut colon = LinkColon::new(start);
                loop {
                    match self.kind() {
                        None | Some(TokenKind::Newline | TokenKind::Close) => break,
                        // Any other `{` is a stray mark of the bad line, as in
                        // `A -> B: uses {braces`. A block for it would swallow
                        // the good lines after it.
                        Some(TokenKind::Open)
                            if self.opens_block(colon.before(&self.tokens, self.pos)) =>
                        {
                            if depth < MAX_DEPTH {
                                self.block_nested(depth, &mut children);
                            } else {
                                self.skip_block(&mut children);
                            }
                        }
                        Some(_) => self.bump(&mut children),
                    }
                }
                let labelled = self.holds_mermaid_label(start, self.pos);
                let error = &mut self.diagnostics[error_at];
                if labelled
                    && error
                        .fix
                        .as_ref()
                        .is_some_and(|fix| fix.confidence == Confidence::Safe)
                {
                    // The fix of the error keeps the label in a name, as in
                    // `L -- ok --> "C{Classifier}"`, and `fix` applies a safe
                    // fix with no question. See BUG-246.
                    error.fix = None;
                    error.message.push_str(
                        " The line also holds a Mermaid label, and a fix of this error would keep the label in a name, so the error has no fix. horsegirl writes a label after the target, as in `A -> B: label`. Write the line again in that form.",
                    );
                }
                let mut flat = Vec::new();
                flatten(children, &mut flat);
                children = flat;
                NodeKind::Error
            }
        };
        let edits = std::mem::replace(&mut self.habits, outer);
        let glued = std::mem::replace(&mut self.glued, outer_glued);
        let foreign = std::mem::replace(&mut self.foreign, outer_foreign);
        // A line that failed to read states nothing, so it has no canonical form.
        if let Some(kind) = habits {
            // Only a link or a rule can be a guess.
            if matches!(kind, NodeKind::Link | NodeKind::Rule) {
                self.diagnostics.extend(glued);
            }
            if let Some(arrow) = foreign {
                let warning = self.foreign_arrow(arrow, &edits);
                // The fix of the warning holds the other edits too, so a note
                // would offer a safe fix that overlaps it.
                let fixed = warning.fix.is_some();
                self.diagnostics.push(warning);
                if !fixed {
                    self.note_habits(start, kind, edits);
                }
            } else {
                self.note_habits(start, kind, edits);
            }
        }
        into.push(Element::Node(Node { kind, children }));
    }

    fn fact(&mut self, depth: usize, into: &mut Children<'s>) -> Result<NodeKind, Diagnostic> {
        let start = self.pos;
        let kind = if self.is_word(self.pos, "show") && self.is_show_line(depth) {
            self.show(depth, into)?
        } else if self.is_word(self.pos, "story") && self.is_story() {
            self.story(depth, into)?
        } else if depth == 0 && self.is_word(self.pos, "load") && self.is_load() {
            self.load(into)
        } else {
            let kind = self.names_or_link(depth, into)?;
            let mut marked = false;
            if self.is_guess(self.skip(self.pos)) {
                marked = true;
                self.spaces(into);
                self.bump_as(Some(TokenKind::Guess), into);
            }
            if self.next() == Some(TokenKind::At) {
                marked = true;
                self.cite(into)?;
            }
            // A guess or a citation belongs to the line. Two lines from `<->`
            // would need to give it to both, and the split does not.
            if marked && let Some(arrow) = &mut self.foreign {
                arrow.two_way = None;
            }
            kind
        };
        if self.next() == Some(TokenKind::Semi) {
            // Mermaid ends a line with `;`. The mark is no part of a text.
            let mut before = self.pos;
            while before > 0 && self.kind_at(before - 1) == Some(TokenKind::Space) {
                before -= 1;
            }
            let semi = self.span_at(self.skip(self.pos));
            self.habits.push(Edit {
                span: self.span_at(before).start..semi.end,
                text: String::new(),
            });
            self.spaces(into);
            self.bump(into);
        }
        if self.at_line_end() {
            return Ok(kind);
        }
        let index = self.skip(self.pos);
        let arrow = matches!(
            self.kind_at(index),
            Some(TokenKind::Arrow | TokenKind::Cross)
        );
        Err(match kind {
            NodeKind::Link | NodeKind::Rule if arrow => self.chain(start, index),
            // No arrow came before this one, so a `@` or a brace ended the
            // names too early.
            NodeKind::Things if arrow => {
                let error = self.cut_short(index);
                // The reader gives no fix when the braces hold a group, and a
                // group is no name for a link.
                if error.code == "E0001" && error.fix.is_none() && self.closes_group(index) {
                    self.group_in_link(index)
                } else {
                    error
                }
            }
            // A link cannot hold a group, so a `{` after the last name is in
            // that name, as in `A -> GET /users/{id}`.
            NodeKind::Link | NodeKind::Rule if self.kind_at(index) == Some(TokenKind::Open) => {
                self.cut_short(index)
            }
            // A double quote after a bare word, as in `A "b"`, is in the text.
            _ if self.kind_at(index) == Some(TokenKind::Quoted) => self.cut_short(index),
            _ => self.unexpected(index),
        })
    }

    fn names_or_link(
        &mut self,
        depth: usize,
        into: &mut Children<'s>,
    ) -> Result<NodeKind, Diagnostic> {
        // Outside braces a colon can only start a label, so `key: value` is a
        // fact only inside a block.
        let entries = self.list(depth > 0, into)?;
        if entries.iter().any(|entry| entry.value.is_some()) {
            self.facts(&entries)?;
            return Ok(NodeKind::Facts);
        }
        match self.next() {
            Some(arrow @ (TokenKind::Arrow | TokenKind::Cross)) => {
                wrap(into, 0, NodeKind::Names);
                self.spaces(into);
                let at = self.pos;
                let mermaid = arrow == TokenKind::Arrow && self.tokens[at].text != "->";
                let foreign = foreign(self.tokens[at].text);
                // `A -- yes --> B` reads as a link from a thing named
                // `A -- yes`. The fix moves the text to a label.
                // A two-way arrow copies the names as written into two links,
                // so it keeps the old warning with no label moved.
                let movable = mermaid && foreign != Some(Foreign::TwoWay);
                let dashed = if movable {
                    entries
                        .last()
                        .and_then(|entry| self.dashed_label(entry.start, at))
                } else {
                    None
                };
                let dashed_edit = self.habits.len();
                if let Some((remove, _)) = &dashed {
                    self.habits.push(Edit {
                        span: remove.clone(),
                        text: String::new(),
                    });
                }
                if mermaid && foreign.is_none() {
                    self.habits.push(Edit {
                        span: self.tokens[at].span(),
                        text: "->".to_owned(),
                    });
                }
                self.bump(into);
                self.spaces(into);
                let first = self.pos;
                let from = into.len();
                self.list(false, into)?;
                wrap(into, from, NodeKind::Names);
                let names_end = self.span_at(self.last_token(self.pos)).end;
                let colon = self.next() == Some(TokenKind::Colon);
                // A line with a label already has no second one to write.
                // A chain is split later, from the names as written. An edit to
                // the first link would leave the rest naming `|yes| B`.
                let chained = matches!(self.next(), Some(TokenKind::Arrow | TokenKind::Cross));
                let piped = if mermaid && !colon && dashed.is_none() && !chained {
                    self.piped_label(first)
                } else {
                    None
                };
                // Names that start with `|` are a Mermaid label. A line whose
                // label cannot move stays as written: the arrow fix alone
                // would leave a thing named after the label.
                let pipe_names =
                    mermaid && self.source[self.span_at(first).start..].starts_with('|');
                if pipe_names && piped.is_none() {
                    // A brace is reported at the brace, with its own fix.
                    if !chained && self.next() != Some(TokenKind::Open) {
                        return Err(self.refused_pipe(first));
                    }
                    self.habits.truncate(dashed_edit);
                } else if let Some(error) = self.refused_dash(&entries, at, colon, dashed.is_some())
                {
                    return Err(error);
                }
                if let Some((remove, _)) = &piped {
                    // `-->|yes|B` has no space to keep between the arrow and `B`.
                    let spaced = self.kind_at(first - 1) == Some(TokenKind::Space);
                    self.habits.push(Edit {
                        span: remove.clone(),
                        text: if spaced { "" } else { " " }.to_owned(),
                    });
                }
                if !colon && let Some(label) = piped.map(|p| p.1).or(dashed.map(|d| d.1)) {
                    let end = self.span_at(self.last_token(self.pos)).end;
                    self.habits.push(Edit {
                        span: end..end,
                        text: format!(": {label}"),
                    });
                }
                if colon {
                    self.colon_label(into)?;
                }
                if let Some(kind) = foreign {
                    let names = (entries.first().map_or(0, |entry| entry.start), at);
                    self.foreign =
                        Some(self.foreign_at(kind, names, (first, names_end), pipe_names));
                }
                self.dotted_arrow(&entries, at, names_end, colon);
                Ok(if arrow == TokenKind::Arrow {
                    NodeKind::Link
                } else {
                    NodeKind::Rule
                })
            }
            Some(TokenKind::Open) => {
                wrap(into, 0, NodeKind::Names);
                self.spaces(into);
                self.open_nested(depth, into)?;
                Ok(NodeKind::Things)
            }
            Some(TokenKind::Colon) => Err(self.colon_outside_braces(&entries)),
            _ => {
                wrap(into, 0, NodeKind::Names);
                Ok(NodeKind::Things)
            }
        }
    }

    /// Reads the colon and the label of a link. A space before the colon is a
    /// Mermaid habit.
    fn colon_label(&mut self, into: &mut Children<'s>) -> Result<(), Diagnostic> {
        if self.kind() == Some(TokenKind::Space) {
            self.habits.push(Edit {
                span: self.tokens[self.pos].span(),
                text: String::new(),
            });
        }
        self.spaces(into);
        self.bump(into);
        self.label(into)
    }

    /// The Mermaid arrow with no horsegirl form at token `at`. `left` is the
    /// first token of the names before the arrow and the arrow, `right` is the
    /// first token of the names after it and the end of those names.
    fn foreign_at(
        &self,
        kind: Foreign,
        (left, at): (usize, usize),
        (right, names_end): (usize, usize),
        piped: bool,
    ) -> ForeignArrow {
        // Two links would both copy a label in pipes.
        let split = kind == Foreign::TwoWay && !piped;
        let line_end = self.span_at(self.last_token(self.pos)).end;
        let left = self.span_at(left).start..self.span_at(self.last_token(at)).end;
        ForeignArrow {
            kind,
            arrow: self.tokens[at].span(),
            edit: matches!(kind, Foreign::Dotted | Foreign::Thick).then(|| Edit {
                span: self.tokens[at].span(),
                text: "->".to_owned(),
            }),
            two_way: split.then(|| (left, self.span_at(right).start..names_end, line_end)),
            named: None,
        }
    }

    /// The token that opens label text before the Mermaid arrow at `arrow`.
    /// `==` is a mark only before a thick arrow: before any other arrow it
    /// is part of a name, as in `count == 0 --> Reset`.
    fn text_mark(&self, arrow: usize) -> &'static str {
        if foreign(self.tokens[arrow].text) == Some(Foreign::Thick) {
            "=="
        } else {
            "--"
        }
    }

    /// The index of the last token before `end` that is no space.
    fn last_token(&self, end: usize) -> usize {
        (0..end)
            .rev()
            .find(|&index| self.kind_at(index) != Some(TokenKind::Space))
            .unwrap_or(0)
    }

    /// For the names `A -- yes` or `A == yes` before a Mermaid arrow: the span to remove, from
    /// the end of `A` to the end of `yes`, and the label text as the canonical
    /// form writes it. `start` is the first token of the last name and `arrow`
    /// the token of the arrow. A name in quotes gives none.
    fn dashed_label(&self, start: usize, arrow: usize) -> Option<(Range<usize>, String)> {
        let end = self.last_token(arrow);
        let words: Vec<usize> = (start..=end)
            .filter(|&index| self.kind_at(index) != Some(TokenKind::Space))
            .collect();
        if words
            .iter()
            .any(|&index| self.kind_at(index) != Some(TokenKind::Word))
        {
            return None;
        }
        let mark = self.text_mark(arrow);
        let dashes = words
            .iter()
            .position(|&index| self.tokens[index].text == mark)?;
        if dashes == 0 || dashes + 1 == words.len() {
            return None;
        }
        let kept = self.span_at(words[dashes - 1]).end;
        let last = self.span_at(end).end;
        let label = &self.source[self.span_at(words[dashes + 1]).start..last];
        Some((kept..last, canonical_label(label)?))
    }

    /// `A -. yes .-> B` reads as a link from a thing named `A -. yes .`, so the
    /// line gets the warning of `-.->`. See BUG-250. `entries` are the names
    /// before the arrow `at`, and `names_end` is the end of the names after it.
    /// The fix moves the label after the target, unless a colon gives the line
    /// a second label.
    fn dotted_arrow(&mut self, entries: &[Entry], at: usize, names_end: usize, colon: bool) {
        let Some(name) = entries.last().map(|entry| entry.start) else {
            return;
        };
        let Some((remove, label)) = self.dotted_label(name, at) else {
            return;
        };
        if !colon {
            self.habits.push(Edit {
                span: names_end..names_end,
                text: format!(": {label}"),
            });
        }
        self.foreign = Some(ForeignArrow {
            kind: Foreign::Dotted,
            arrow: remove.start..self.tokens[at].span().end,
            named: Some(self.span_at(name).start..self.source[..remove.end].trim_end().len()),
            edit: (!colon).then_some(Edit {
                span: remove,
                text: String::new(),
            }),
            two_way: None,
        });
    }

    /// For the names `A -. yes .` before the arrow `->`: the span to remove,
    /// from `-.` to the arrow, and the label text as the canonical form writes
    /// it. Mermaid writes a dotted link with a label as `A -. yes .-> B`, and
    /// the lexer reads the `.` that touches `->` as the end of a word. The
    /// marks can touch the label, as in `A -.yes.-> B`, and `fmt` writes a
    /// space before the arrow, as in `A -. yes . -> B`: each form states the
    /// same name. `start` is the first token of the last name. A name in
    /// quotes gives none.
    fn dotted_label(&self, start: usize, arrow: usize) -> Option<(Range<usize>, String)> {
        if !self.closes_dotted(start, arrow) {
            return None;
        }
        let words: Vec<usize> = (start..arrow)
            .filter(|&index| self.kind_at(index) != Some(TokenKind::Space))
            .collect();
        if words
            .iter()
            .any(|&index| self.kind_at(index) != Some(TokenKind::Word))
        {
            return None;
        }
        let last = *words.last()?;
        let mark = words
            .iter()
            .position(|&index| self.tokens[index].text.starts_with("-."))?;
        // A mark inside the first word, as in `A-.yes.->B`, has no label to
        // cut out: the line gets the guard of a safe fix, and no warning.
        if mark == 0 {
            return None;
        }
        let open = self.span_at(words[mark]).start;
        let label = self.source[open + "-.".len()..self.span_at(last).end]
            .trim_start_matches(' ')
            .trim_end_matches(['.', ' ']);
        Some((open..self.span_at(arrow).start, canonical_label(label)?))
    }

    /// Whether the native arrow `->` at `arrow` closes a dotted label that
    /// opens after `start`: the word before the arrow ends in `.`, and a word
    /// holds `-.`, as in `A -. yes .-> B`, `A -. yes . -> B` and `A-.yes.->B`.
    /// The warning and the guard of a safe fix both ask it, so they agree on
    /// which lines hold the label. See BUG-250.
    fn closes_dotted(&self, start: usize, arrow: usize) -> bool {
        let last = self.last_token(arrow);
        self.tokens[arrow].text == "->"
            && last >= start
            && self.kind_at(last) == Some(TokenKind::Word)
            && self.tokens[last].text.ends_with('.')
            && (start..=last).any(|index| {
                self.kind_at(index) == Some(TokenKind::Word)
                    && self.tokens[index].text.contains("-.")
            })
    }

    /// Whether the tokens from `start` to `end` hold a Mermaid label: a word in
    /// pipes after a Mermaid arrow, as in `A -->|yes| B`, or a bare `--`
    /// before one, as in `A -- yes --> B`. A block after the line is no part of it.
    fn holds_mermaid_label(&self, start: usize, end: usize) -> bool {
        let end = (start..end)
            .find(|&index| self.kind_at(index) == Some(TokenKind::Newline))
            .unwrap_or(end);
        (start..end).any(|arrow| {
            if self.kind_at(arrow) != Some(TokenKind::Arrow) {
                return false;
            }
            // A native `->` holds no Mermaid label, except at the end of the
            // dotted label `A -. text .-> B`. `-.->`, `-->` and `==>` are
            // arrows of their own.
            if self.tokens[arrow].text == "->" {
                return self.closes_dotted(start, arrow);
            }
            let after = self.skip(arrow + 1);
            let piped = after < end && self.tokens[after].text.starts_with('|');
            let mark = self.text_mark(arrow);
            // The mark can stand alone, as in `A -- ok --> B`, or sit in a
            // word, as in `A-- ok -->B`, `A --ok--> B` and `A--yes-->B`, which
            // the lexer reads as the word `A--yes`. A name that only holds the
            // mark loses its safe fix too, which is the safe side.
            let dashed = (start..arrow).any(|index| {
                self.kind_at(index) == Some(TokenKind::Word)
                    && self.tokens[index].text.contains(mark)
            });
            piped || dashed
        })
    }

    /// The error for `A -->|a| B: no` and its kin: the line cannot move the
    /// label, and an arrow fix alone would leave a thing named after it.
    fn refused_pipe(&self, first: usize) -> Diagnostic {
        let start = self.span_at(first).start;
        let end = self.span_at(self.last_token(self.pos)).end;
        diagnostic(
            "E0011",
            start..end,
            format!(
                "`{}` is a Mermaid label in pipes, and the line cannot move it: it has a second label, a second target, a quote or no target. horsegirl writes a label after the target, as in `A -> B: label`. Write the line again with one target and one label.",
                quote(&self.source[start..end])
            ),
        )
    }

    /// The error for `A -- yes --> B: no` and `A -- yes, no --> B`: a bare
    /// `--` stands in the names before the Mermaid arrow at `arrow`, and the
    /// line cannot move the label, so an arrow fix alone would leave a thing
    /// named after it. `found` is whether `dashed_label` found the label.
    fn refused_dash(
        &self,
        entries: &[Entry],
        arrow: usize,
        colon: bool,
        found: bool,
    ) -> Option<Diagnostic> {
        let name = entries.first()?.start;
        let mark = self.text_mark(arrow);
        let dashes = (name..arrow).any(|index| {
            self.kind_at(index) == Some(TokenKind::Word) && self.tokens[index].text == mark
        });
        if self.tokens[arrow].text == "->"
            || foreign(self.tokens[arrow].text) == Some(Foreign::TwoWay)
            || !dashes
            || (found && !colon)
        {
            return None;
        }
        let start = self.span_at(name).start;
        let end = self.span_at(arrow).end;
        Some(diagnostic(
            "E0011",
            start..end,
            format!(
                "`{}` reads as a thing named after a Mermaid label, and the line cannot move the label: it has a second label or a comma. horsegirl writes a label after the target, as in `A -> B: label`. Write the line again with one label, after the colon of the link.",
                quote(&self.source[start..end])
            ),
        ))
    }

    /// For the names `|yes| B` or `|yes| B, C` that start at token `first` and
    /// end at byte `end`: the span to remove, from the start of the names to
    /// the start of `B`, and the label between the pipes, without the quotes
    /// that wrap it. A name has to stay, and a second `|` would stay in it. A
    /// comma after the target is allowed: the label then goes after the last
    /// name, as it does for `A -- yes --> B, C`.
    fn pipe_label(&self, first: usize, end: usize) -> Option<(Range<usize>, &str)> {
        let start = self.span_at(first).start;
        let inside = self.source[start..end].strip_prefix('|')?;
        let close = inside.find('|')?;
        let rest = inside[close + 1..].trim_start_matches(' ');
        if rest.is_empty() || rest.contains('|') {
            return None;
        }
        let label = inside[..close].trim_matches(' ');
        let label = match label
            .strip_prefix('"')
            .and_then(|quoted| quoted.strip_suffix('"'))
        {
            Some(unquoted) if !unquoted.contains('"') => unquoted,
            _ => label,
        };
        Some((start..end - rest.len(), label))
    }

    /// For the names `|yes| B` after a Mermaid arrow: the span to remove and
    /// the label text as the canonical form writes it. `first` is the first
    /// token of the names.
    fn piped_label(&self, first: usize) -> Option<(Range<usize>, String)> {
        let end = self.span_at(self.last_token(self.pos)).end;
        let (remove, label) = self.pipe_label(first, end)?;
        Some((remove, canonical_label(label)?))
    }

    /// Reads names with commas between them. With `facts`, an entry can be
    /// `key: value` instead.
    fn list(&mut self, facts: bool, into: &mut Children<'s>) -> Result<Vec<Entry>, Diagnostic> {
        let mut entries = Vec::new();
        loop {
            let start = self.pos;
            let from = into.len();
            if !self.name(NodeKind::Name, into) {
                // `note: x, @y` is one value with a comma in it, as `facts`
                // reads `note: x, y`.
                if let Some(value) = entries.last().and_then(|entry: &Entry| entry.value)
                    && self.kind() == Some(TokenKind::At)
                {
                    return Err(self.quotes_or_unexpected(value, Text::Value, self.pos));
                }
                return Err(self.missing_text(Text::Name));
            }
            let mut value = None;
            if facts && self.next() == Some(TokenKind::Colon) {
                if let Some(Element::Node(key)) = into.last_mut() {
                    key.kind = NodeKind::Key;
                }
                self.spaces(into);
                self.bump(into);
                self.spaces(into);
                value = Some(self.pos);
                if !self.name(NodeKind::Value, into) {
                    return Err(self.missing_text(Text::Value));
                }
                wrap(into, from, NodeKind::Fact);
            }
            entries.push(Entry { start, value });
            if self.next() != Some(TokenKind::Comma) {
                return Ok(entries);
            }
            self.spaces(into);
            self.bump(into);
            self.spaces(into);
        }
    }

    /// Reads one quoted name or one bare name, and says whether one was there.
    fn name(&mut self, kind: NodeKind, into: &mut Children<'s>) -> bool {
        let from = into.len();
        let text = if kind == NodeKind::Value {
            Text::Value
        } else {
            Text::Name
        };
        let start = self.pos;
        match self.kind() {
            Some(TokenKind::Quoted) => {
                let token = self.tokens[self.pos];
                let inside = &token.text[1..token.text.len() - 1];
                // A bare name joins what follows it, so the quotes stay unless a
                // space, the line end or a reserved character comes next:
                // `"a-"->B` would become the arrow `-->`.
                let parted = self.source[token.span().end..]
                    .chars()
                    .next()
                    .is_none_or(|c| " \n\r;:,{}".contains(c));
                if kind == NodeKind::Name && parted && bare_is_safe(inside) {
                    self.habits.push(Edit {
                        span: token.span(),
                        text: inside.to_owned(),
                    });
                }
                self.bump(into);
            }
            Some(TokenKind::Word) if !self.is_guess(self.pos) => {
                self.bump(into);
                // A bare name has spaces, so it runs on while words follow.
                loop {
                    let word = self.skip(self.pos);
                    if self.kind_at(word) != Some(TokenKind::Word)
                        || self.is_guess(word)
                        || self.ends_show_text(word)
                    {
                        break;
                    }
                    self.spaces(into);
                    self.bump(into);
                }
                if kind == NodeKind::Name {
                    self.glued_guess(start);
                }
            }
            _ => return false,
        }
        self.last = Some((start, text));
        wrap(into, from, kind);
        true
    }

    /// Whether a bare text of a `show` line ends before the word at `index`:
    /// the word starts a clause that the line has not had, or it is the `is`
    /// after the field of a `where` clause. A clause that the line has had
    /// cannot start again, so its word is a word of the text.
    fn ends_show_text(&self, index: usize) -> bool {
        self.show.as_ref().is_some_and(|show| {
            (show.field && self.is_word(index, "is"))
                || self
                    .clause_at(index)
                    .is_some_and(|clause| !show.seen.contains(&clause))
        })
    }

    /// W0111: a bare name that ends a link or a rule and ends in `?`, as in
    /// `A -> Archive?`. The card says a final `?` marks a guess, but only a `?`
    /// on its own is the mark, so the line states a firm link to `Archive?`.
    /// The writer often means the guess, but the line as written states a
    /// firm link, and a safe fix must never change what a line means. The fix
    /// is only suggested, so an agent chooses the guess or the quoted name.
    fn glued_guess(&mut self, start: usize) {
        let last = self.pos - 1;
        let word = self.tokens[last];
        if word.text.len() < 2
            || !word.text.ends_with('?')
            || !self.ends_fact(self.pos)
            || self.is_guess(self.skip(self.pos))
        {
            return;
        }
        let name = &self.source[self.span_at(start).start..word.span().end];
        let bare = &name[..name.len() - 1];
        let at = word.span().end - 1;
        self.glued.push(Diagnostic {
            fix: Some(Fix {
                confidence: Confidence::Suggested,
                description: format!("Write `{} ?` to mark a guess.", quote(bare)),
                edits: vec![Edit {
                    span: at..at,
                    text: " ".to_owned(),
                }],
            }),
            ..diagnostic(
                "W0111",
                self.span_at(start).start..word.span().end,
                format!(
                    "`{}` ends in `?` with no space before it, so it is a name and not a guess. To mark a guess, write `{} ?`. To keep the `?` in the name, write `\"{}\"`.",
                    quote(name),
                    quote(bare),
                    quote(name)
                ),
            )
        });
    }

    /// Checks a list that holds a fact. The list ends its line, and it holds
    /// facts only.
    fn facts(&self, entries: &[Entry]) -> Result<(), Diagnostic> {
        // A story holds links, so `Sensors: wind -> Hub` is a link from a name
        // that holds a colon. The quotes go round that name, and not round the
        // value, which would make a fact. The first such name gets them, and
        // the list may hold more names after it: `Sensors: wind, B -> Hub`.
        if self.in_story
            && matches!(
                self.kind_at(self.skip(self.pos)),
                Some(TokenKind::Arrow | TokenKind::Cross)
            )
            && let Some(at) = entries.iter().position(|entry| entry.value.is_some())
        {
            let mut end = match entries.get(at + 1) {
                Some(next) => self.last_token(next.start),
                None => self.last_token(self.pos),
            };
            if self.kind_at(end) == Some(TokenKind::Comma) {
                end = self.last_token(end);
            }
            let span = self.span_at(entries[at].start).start..self.span_at(end).end;
            return Err(self.needs_quotes(span, Text::Name));
        }
        let last_value = entries.last().and_then(|entry| entry.value);
        if let Some(value) = last_value
            && !self.at_line_end()
            && self.next() != Some(TokenKind::At)
            && !self.is_guess(self.skip(self.pos))
        {
            return Err(self.quotes_or_unexpected(value, Text::Value, self.skip(self.pos)));
        }
        let Some(name) = entries.iter().position(|entry| entry.value.is_none()) else {
            return Ok(());
        };
        // `note: install, list` reads as a fact and a name. The author meant
        // one value with a comma in it. `extent` runs the value on to the next
        // fact, as in `note: install, list {x}, owner: X`.
        let value = name.checked_sub(1).and_then(|fact| entries[fact].value);
        let Some(value) = value else {
            return Err(diagnostic(
                "E0009",
                self.span_at(entries[name].start).start..self.here(),
                "This line mixes names and facts. Write the names on one line and the facts on another line.",
            ));
        };
        let end = self.extent(value, Text::Value);
        Err(self.needs_quotes(
            self.span_at(value).start..self.span_at(end - 1).end,
            Text::Value,
        ))
    }

    /// Whether a fact starts at the token at `index`: a name and a colon.
    fn starts_fact(&self, index: usize) -> bool {
        let mut index = self.skip(index);
        match self.kind_at(index) {
            Some(TokenKind::Quoted) => index += 1,
            Some(TokenKind::Word) => {
                while self.kind_at(self.skip(index + 1)) == Some(TokenKind::Word) {
                    index = self.skip(index + 1);
                }
                index += 1;
            }
            _ => return false,
        }
        self.kind_at(self.skip(index)) == Some(TokenKind::Colon)
    }

    /// The error for `key: value` outside braces. The colon is in a name when
    /// an arrow or a brace follows it, and the line is a stray fact otherwise.
    /// The name ends at a comma, and the scan for the arrow goes on past it:
    /// `Sensors: wind, B -> Hub` is a link.
    fn colon_outside_braces(&self, entries: &[Entry]) -> Diagnostic {
        let first = entries.last().map_or(self.pos, |entry| entry.start);
        let start = self.span_at(first).start;
        let mut end = self.here();
        let mut named = false;
        let mut index = self.pos;
        loop {
            match self.kind_at(index) {
                Some(TokenKind::Arrow | TokenKind::Cross) => {
                    let error = self.needs_quotes(start..end, Text::Name);
                    return self.dashed_label_error(first, &error).unwrap_or(error);
                }
                // `a: b{c} -> D`: the braces are characters of the name, so
                // the quotes go around them too.
                Some(TokenKind::Open) if let Some(close) = self.name_braces(index) => {
                    if !named {
                        end = self.span_at(close).end;
                    }
                    index = close;
                }
                Some(TokenKind::Open) => {
                    // `story s: x {` is a story whose name needs quotes. The
                    // keyword stays outside them.
                    let name = self.after_story(first).filter(|name| *name < self.pos);
                    let start = name.map_or(start, |name| self.span_at(name).start);
                    return self.needs_quotes(start..end, Text::Name);
                }
                None | Some(TokenKind::Newline | TokenKind::Close | TokenKind::Semi) => break,
                Some(TokenKind::At) if !named => break,
                Some(TokenKind::Comma) => named = true,
                Some(TokenKind::Space) => {}
                Some(_) if !named => end = self.span_at(index).end,
                Some(_) => {}
            }
            index += 1;
        }
        diagnostic(
            "E0009",
            start..end,
            "A fact goes inside braces after a name, as in `Payments { owner: Commerce }`. A name that holds `:` is written in double quotes.",
        )
    }

    /// Reads the words after the colon of a link. A label holds commas, colons
    /// and arrows as they are, because nothing follows a label on its line.
    fn label(&mut self, into: &mut Children<'s>) -> Result<(), Diagnostic> {
        let first = self.skip(self.pos);
        self.last = Some((first, Text::Label));
        let mut end = first;
        let mut index = first;
        loop {
            match self.kind_at(index) {
                None
                | Some(
                    TokenKind::Newline
                    | TokenKind::At
                    | TokenKind::Open
                    | TokenKind::Close
                    | TokenKind::Semi
                    // An unclosed quote is a mistake in a label too.
                    | TokenKind::Unclosed,
                ) => break,
                Some(TokenKind::Space) => {}
                Some(_) if self.is_guess(index) => break,
                Some(_) => end = index + 1,
            }
            index += 1;
        }
        if end > first {
            self.spaces(into);
            let from = into.len();
            while self.pos < end {
                self.bump(into);
            }
            wrap(into, from, NodeKind::Label);
        }
        // A brace would end a one-line block, so a label holds one in quotes only.
        if self.next() == Some(TokenKind::Open) {
            return Err(self.quotes_or_unexpected(first, Text::Label, self.skip(self.pos)));
        }
        if end == first {
            let mut found = self.missing("label");
            // An unclosed quote has its own error, and it has its own advice.
            if found.code == "E0006" {
                found.message.push_str(" Or remove the colon.");
            }
            return Err(found);
        }
        Ok(())
    }

    /// The index after the citation that starts at `index`. A citation is the
    /// form on the card: a space, `@`, and a path that ends in `:` and a line
    /// number. Any other `@` is a character of a name, and needs quotes.
    fn cite_end(&self, index: usize) -> Option<usize> {
        let spaced =
            index.checked_sub(1).and_then(|before| self.kind_at(before)) == Some(TokenKind::Space);
        if self.kind_at(index) != Some(TokenKind::At) || !spaced {
            return None;
        }
        let path = self.skip(index + 1);
        let end = self.path_end(path);
        // A path that meets an unclosed quote is no citation. `cite` says why.
        if self.kind_at(end) == Some(TokenKind::Unclosed) {
            return None;
        }
        let text = &self.source[self.span_at(path).start..self.span_at(end).start];
        // An odd count of quotes means one quote has no partner. Paired quotes
        // stay part of the path. The check reads the path and no more, so it
        // stays linear on a line of many `@`.
        if text.bytes().filter(|&byte| byte == b'"').count() % 2 == 1 {
            return None;
        }
        let (file, line) = text.rsplit_once(':')?;
        let numbered = !line.is_empty() && line.bytes().all(|byte| byte.is_ascii_digit());
        (numbered && !file.is_empty()).then_some(end)
    }

    /// The index where a citation path that starts at `path` stops. The path
    /// stops at a second `@`, so a row of them is read once. It also stops
    /// before an unclosed quote, which holds the rest of the line, so the scan
    /// reads each token once.
    fn path_end(&self, path: usize) -> usize {
        let mut end = path;
        while !matches!(
            self.kind_at(end),
            None | Some(
                TokenKind::Space
                    | TokenKind::Newline
                    | TokenKind::Open
                    | TokenKind::Close
                    | TokenKind::At
                    | TokenKind::Semi
                    | TokenKind::Unclosed
            )
        ) {
            end += 1;
        }
        end
    }

    /// The span from the last double quote inside the path tokens `from..to` to the
    /// end of its line, when the path holds an odd count of double quotes. An even
    /// count means every quote has a partner, so none is unclosed. The lexer reads a quote
    /// inside a word as a character of the word, so no `Unclosed` token marks
    /// it. The scan runs once, on the line that gives the error.
    fn stray_quote(&self, from: usize, to: usize) -> Option<std::ops::Range<usize>> {
        let start = self.span_at(from).start;
        let end = self.span_at(to).start;
        let path = &self.source[start..end];
        if path.matches('"').count().is_multiple_of(2) {
            return None;
        }
        let quote = start + path.rfind('"')?;
        let line = self.source[quote..]
            .find('\n')
            .map_or(self.source.len(), |n| quote + n);
        Some(quote..line)
    }

    /// Whether the fact ends at `index`: only a guess mark and a citation
    /// follow on the line.
    fn ends_fact(&self, index: usize) -> bool {
        let mut index = self.skip(index);
        if self.is_word(index, "?") {
            index = self.skip(index + 1);
        }
        if let Some(end) = self.cite_end(index) {
            index = self.skip(end);
        }
        matches!(
            self.kind_at(index),
            None | Some(TokenKind::Newline | TokenKind::Close | TokenKind::Semi)
        )
    }

    /// Reads the `@` after a fact as a citation, or says what the `@` is.
    fn cite(&mut self, into: &mut Children<'s>) -> Result<(), Diagnostic> {
        let at = self.skip(self.pos);
        let Some(end) = self.cite_end(at) else {
            let stop = self.path_end(self.skip(at + 1));
            if self.kind_at(stop) == Some(TokenKind::Unclosed) {
                return Err(self.unexpected(stop));
            }
            if let Some(span) = self.stray_quote(self.skip(at + 1), stop) {
                return Err(diagnostic("E0005", span, UNCLOSED));
            }
            let alone = matches!(
                self.kind_at(self.skip(at + 1)),
                None | Some(TokenKind::Newline | TokenKind::Close)
            );
            if !alone {
                return Err(self.cut_short(at));
            }
            return Err(diagnostic(
                "E0001",
                self.span_at(at),
                "`@` cites evidence and nothing follows it. Write a path and a line after it, as in `@ src/app.ts:17`. A name that holds `@` is written in double quotes.",
            ));
        };
        self.spaces(into);
        let from = into.len();
        while self.pos < end {
            self.bump(into);
        }
        wrap(into, from, NodeKind::Cite);
        Ok(())
    }

    /// The error for the second arrow of a link, at `second`. The fix writes
    /// each link of the chain from token `start` on its own line.
    fn chain(&self, start: usize, second: usize) -> Diagnostic {
        let span = self.span_at(second);
        let text = quote(&self.source[span.clone()]);
        Diagnostic {
            fix: self.split_chain(start),
            ..diagnostic(
                "E0010",
                span,
                format!(
                    "A line holds one arrow, and this `{text}` is a second one. Write each link on its own line. A name that holds `{text}` is written in double quotes."
                ),
            )
        }
    }

    /// The fix for a chain of links that starts at token `start`, when the
    /// chain is plain enough to split: names, commas and arrows, and at the
    /// end a label, a guess mark or a citation. That end goes on each link.
    /// Each name list must read the same at the start and at the end of a
    /// line.
    fn split_chain(&self, start: usize) -> Option<Fix> {
        let line = self.source[..self.span_at(start).start]
            .rfind('\n')
            .map_or(0, |newline| newline + 1);
        let indent = &self.source[line..self.span_at(start).start];
        // A chain inside a one-line block cannot get a line of its own.
        if !indent.chars().all(|c| c == ' ' || c == '\t') {
            return None;
        }
        // The first token and the bytes of each name list. An arrow starts
        // the next one.
        let mut lists: Vec<Option<(usize, Range<usize>)>> = vec![None];
        let mut index = start;
        loop {
            match self.kind_at(index) {
                Some(TokenKind::Arrow | TokenKind::Cross) => lists.push(None),
                Some(TokenKind::Word) if self.is_guess(index) => break,
                Some(TokenKind::Word | TokenKind::Quoted | TokenKind::Comma) => {
                    let span = self.span_at(index);
                    if let Some(list) = lists.last_mut() {
                        let (first, from) = list
                            .as_ref()
                            .map_or((index, span.start), |(first, list)| (*first, list.start));
                        *list = Some((first, from..span.end));
                    }
                }
                Some(TokenKind::Space) => {}
                _ => break,
            }
            index += 1;
        }
        let lists: Vec<(usize, Range<usize>)> = lists.into_iter().collect::<Option<_>>()?;
        // A name list in the middle ends one link and starts the next. At the
        // start of a line `#` makes a comment, and `show`, a lens and `of`,
        // `from` or `by` make a `show` line. At the end of a line a `?` is a
        // guess mark and a `;` is a mark. The split would change what such a
        // list means.
        let mut middle = lists.iter().skip(1).take(lists.len().saturating_sub(2));
        if middle.any(|(first, list)| {
            let text = &self.source[list.clone()];
            text.starts_with('#')
                || (self.is_word(*first, "show") && self.show_argument(*first, 0).is_some())
                || text.ends_with(';')
                || text.rsplit([' ', '\t', ',']).next() == Some("?")
        }) {
            return None;
        }
        // A Mermaid label `|yes| B` after an arrow is not part of the name.
        // The split would copy it to the next line as a name.
        if lists
            .iter()
            .skip(1)
            .any(|(_, list)| self.source[list.clone()].starts_with('|'))
        {
            return None;
        }
        let names: Vec<Range<usize>> = lists.into_iter().map(|(_, list)| list).collect();
        // What follows the last name: a label, a guess mark and a citation.
        let mut end = index;
        while !matches!(
            self.kind_at(end),
            None | Some(TokenKind::Newline | TokenKind::Semi | TokenKind::Close)
        ) {
            end += 1;
        }
        let rest = &self.tokens[index..end];
        let plain = match self.kind_at(index) {
            Some(TokenKind::Colon) => {
                let label = self.skip(index + 1);
                self.extent(label, Text::Label) > label
                    && !rest
                        .iter()
                        .any(|token| matches!(token.kind, TokenKind::Open | TokenKind::Unclosed))
            }
            _ => self.ends_fact(index),
        };
        if !plain {
            return None;
        }
        let last = names.last()?.end;
        let tail_end = rest
            .iter()
            .rev()
            .find(|token| token.kind != TokenKind::Space)
            .map_or(last, |token| token.span().end);
        let tail = &self.source[last..tail_end];
        let span = self.span_at(start).start..last + tail.len();
        if span.len() > MAX_FIX {
            return None;
        }
        let links: Vec<String> = names
            .windows(2)
            .map(|pair| format!("{}{tail}", &self.source[pair[0].start..pair[1].end]))
            .collect();
        let confidence = if tail.is_empty() {
            Confidence::Safe
        } else {
            Confidence::Suggested
        };
        Some(Fix {
            confidence,
            description: if tail.is_empty() {
                "Write each link on its own line.".to_owned()
            } else {
                "Write each link on its own line, and give each link the end of the chain: its label, guess mark or citation. Remove that end from each link it does not belong to.".to_owned()
            },
            edits: vec![Edit {
                span,
                text: links.join(&format!("\n{indent}")),
            }],
        })
    }

    /// Whether the token before `index` is the `}` that ends a group.
    fn closes_group(&self, index: usize) -> bool {
        let mut before = index;
        while before > 0 && self.kind_at(before - 1) == Some(TokenKind::Space) {
            before -= 1;
        }
        before > 0 && self.kind_at(before - 1) == Some(TokenKind::Close)
    }

    /// The error for an arrow at `index` after a group. It has no fix: quotes
    /// around the group would make one name of it and lose its parts.
    fn group_in_link(&self, index: usize) -> Diagnostic {
        diagnostic(
            "E0001",
            self.span_at(index),
            "A link cannot hold a group, so this `->` cannot follow the braces. Write the group on its own line, as in `Services { Orders }`, and write the link on the next line with the names of the group, as in `Orders -> Postgres`.",
        )
    }

    /// The error for the token at `index`, which ended a bare text too early.
    fn cut_short(&self, index: usize) -> Diagnostic {
        let Some((mut first, text)) = self.last else {
            return self.unexpected(index);
        };
        if self.kind_at(first) == Some(TokenKind::Quoted) {
            // The text has its quotes already, so the token is the mistake.
            if self.kind_at(index) != Some(TokenKind::At) {
                return self.unexpected(index);
            }
            return diagnostic(
                "E0001",
                self.span_at(index),
                "This `@` is not a citation. A citation is a space, `@`, a path and a line number at the end of the line, as in ` @ src/app.ts:17`. A name that holds `@` has the `@` inside its double quotes.",
            );
        }
        // `story s@x {` is a story whose name needs quotes. The keyword stays
        // outside them.
        let end = self.extent(first, text);
        if text == Text::Name
            && let Some(name) = self.after_story(first)
            && name < end
            && self.kind_at(self.skip(end)) == Some(TokenKind::Open)
        {
            first = name;
        }
        let mut diagnostic = self.quotes_or_unexpected(first, text, index);
        if diagnostic.code == "E0004"
            && let Some(label) = self.pipe_label_error(first, &diagnostic)
        {
            return label;
        }
        if diagnostic.code == "E0004"
            && let Some(label) = self.dashed_label_error(first, &diagnostic)
        {
            return label;
        }
        if diagnostic.code == "E0004" && self.source[diagnostic.span.clone()].contains('@') {
            diagnostic.message.push_str(
                " A citation is a space, `@`, a path and a line number at the end of the line, as in ` @ src/app.ts:17`.",
            );
        }
        diagnostic
    }

    /// Quotes would make a thing of `A -- yes: no` before a Mermaid arrow, and
    /// the line states a label. The error says so, with no fix: quotes would
    /// name a thing after the label.
    fn dashed_label_error(&self, first: usize, error: &Diagnostic) -> Option<Diagnostic> {
        let arrow = (first..self.tokens.len()).find(|&index| {
            self.span_at(index).start >= error.span.end
                && self.kind_at(index) != Some(TokenKind::Space)
        })?;
        if self.kind_at(arrow) != Some(TokenKind::Arrow) || self.tokens[arrow].text == "->" {
            return None;
        }
        let mark = self.text_mark(arrow);
        let dashes = (first..arrow).any(|index| {
            self.span_at(index).end <= error.span.end
                && self.kind_at(index) == Some(TokenKind::Word)
                && self.tokens[index].text == mark
        });
        dashes.then(|| {
            diagnostic(
                "E0011",
                error.span.clone(),
                format!(
                    "`{}` reads as a thing named after a Mermaid label, and the line cannot move the label: it holds a character that a bare label cannot hold. horsegirl writes a label after the target, as in `A -> B: \"label\"`. Write the line again with one label, in double quotes, after the colon of the link.",
                    quote(&self.source[error.span.clone()])
                ),
            )
        })
    }

    /// Quotes would make a thing of `|label| B` after a Mermaid arrow, as in
    /// `A -->|uses {x}| B`, and the line states a label. The error says so. Its
    /// fix is a suggestion, because the line has another mistake to read first.
    fn pipe_label_error(&self, first: usize, error: &Diagnostic) -> Option<Diagnostic> {
        let arrow = self.last_token(first);
        // The lexer reads the dotted `-.->` as the word `-.` and the arrow `->`.
        let dotted = self.source[..self.span_at(arrow).start].ends_with("-.");
        if self.kind_at(arrow) != Some(TokenKind::Arrow)
            || (self.tokens[arrow].text == "->" && !dotted)
        {
            return None;
        }
        let start = self.span_at(first).start;
        let names = &self.source[start..error.span.end];
        names.strip_prefix('|')?.find('|')?;
        let message = format!(
            "`{}` is a Mermaid label in pipes, and horsegirl writes a label after the target, as in `A -> B: label`. Write the label after the colon of the link.",
            quote(names)
        );
        // A comma after the target means more targets follow. The label would
        // land after the first one and drop the rest, so the error has no fix.
        let more = self.source[error.span.end..]
            .trim_start_matches(' ')
            .starts_with(',');
        let fix = self
            .pipe_label(first, error.span.end)
            .filter(|_| !more)
            .and_then(|(remove, label)| {
                let label = canonical_label(label)?;
                let end = error.span.end;
                Some(Fix {
                    confidence: Confidence::Suggested,
                    description: "Move the label after the target.".to_owned(),
                    edits: vec![
                        Edit {
                            span: remove,
                            text: String::new(),
                        },
                        Edit {
                            span: end..end,
                            text: format!(": {label}"),
                        },
                    ],
                })
            });
        Some(Diagnostic {
            fix,
            ..diagnostic("E0004", error.span.clone(), message)
        })
    }

    /// The index of the token after the keyword `story` and its space, when
    /// the token at `first` is that keyword at the start of a fact.
    fn after_story(&self, first: usize) -> Option<usize> {
        let name = self.skip(first + 1);
        (self.is_word(first, "story") && self.starts_line(first) && name > first + 1)
            .then_some(name)
    }

    /// Whether the token at `index` is the first of its fact.
    fn starts_line(&self, index: usize) -> bool {
        let before = self.tokens[..index]
            .iter()
            .rev()
            .find(|token| token.kind != TokenKind::Space);
        before.is_none_or(|token| matches!(token.kind, TokenKind::Newline | TokenKind::Open))
    }

    /// The error for the token at `index`, which stopped the text that starts
    /// at token `first`. Quotes repair the line only when the text holds a
    /// character that a bare text cannot hold. Without one, as in a name
    /// before a group, the token is reported as it is.
    fn quotes_or_unexpected(&self, first: usize, text: Text, index: usize) -> Diagnostic {
        let end = self.extent(first, text);
        let reserved = |token: &Token<'_>| match token.kind {
            TokenKind::At | TokenKind::Open | TokenKind::Close => true,
            // A label holds these as they are.
            TokenKind::Comma | TokenKind::Colon | TokenKind::Arrow | TokenKind::Cross => {
                text != Text::Label
            }
            _ => false,
        };
        let tokens = &self.tokens[first..end];
        // A text in quotes with nothing after it is whole, and the token
        // after it is the mistake.
        if let [token] = tokens
            && token.kind == TokenKind::Quoted
        {
            return self.unexpected(index);
        }
        // A double quote in a longer text is a mistake of its own, which
        // `needs_quotes` names.
        let quoted = |token: &Token<'_>| token.kind == TokenKind::Quoted;
        if !tokens.iter().any(reserved) && !tokens.iter().any(quoted) {
            return self.unexpected(index);
        }
        let span = self.span_at(first).start..self.span_at(end - 1).end;
        self.needs_quotes(span, text)
    }

    /// The error for a name or a value that is not there. A `@` with a word
    /// after it is the start of a name that needs quotes.
    fn missing_text(&mut self, text: Text) -> Diagnostic {
        let word = self.kind_at(self.pos + 1) == Some(TokenKind::Word);
        if self.kind() == Some(TokenKind::At) && word && self.cite_end(self.pos).is_none() {
            self.last = Some((self.pos, text));
            return self.cut_short(self.pos);
        }
        self.missing(text.word())
    }

    /// A line that starts with `show` is a `show` line unless it holds an
    /// arrow, a comma, a colon or a brace. Then `show` is a word of a name.
    /// `show`, a lens and `of`, `from` or `by` always start a `show` line, so
    /// a reserved character after them is a mistake in the argument. A lens
    /// one edit from a known lens counts as a lens here, only outside braces and
    /// on a line with no arrow, cross or brace. Any other word does not, or `show room of Mirrors
    /// -> Hall` would stop being a link.
    fn is_show_line(&self, depth: usize) -> bool {
        if self.show_argument(self.pos, depth).is_some() || self.has_dials() {
            return true;
        }
        let mut index = self.pos + 1;
        loop {
            match self.kind_at(index) {
                None | Some(TokenKind::Newline | TokenKind::Close) => return true,
                Some(
                    TokenKind::Arrow
                    | TokenKind::Cross
                    | TokenKind::Comma
                    | TokenKind::Colon
                    | TokenKind::Open,
                ) => return false,
                Some(_) => index += 1,
            }
        }
    }

    /// Whether the line from `show` is `show`, a known lens, and braces that
    /// open with `word:` and close on the line, with no arrow, cross or other
    /// brace on it.
    /// Such braces bind channels, as in `show flow { thickness: calls }`.
    /// Without them the braces hold the facts of a thing named `show flow`.
    fn has_dials(&self) -> bool {
        let lens = self.pos + 2;
        if self.kind_at(self.pos + 1) != Some(TokenKind::Space)
            || self.kind_at(lens) != Some(TokenKind::Word)
            || !LENSES.contains(&self.tokens[lens].text)
        {
            return false;
        }
        let mut index = lens + 1;
        loop {
            match self.kind_at(index) {
                None
                | Some(
                    TokenKind::Newline | TokenKind::Close | TokenKind::Arrow | TokenKind::Cross,
                ) => return false,
                Some(TokenKind::Open) => break,
                Some(_) => index += 1,
            }
        }
        let Some(close) = self.closes[index] else {
            return false;
        };
        self.opens_dials(index)
            && !(lens..close)
                .any(|at| matches!(self.kind_at(at), Some(TokenKind::Arrow | TokenKind::Cross)))
            && !self.line_has_structure(close + 1)
    }

    /// Whether the token at `index` is a `{` after a space or straight after
    /// the lens, that a word or a quoted text and a colon follow, as in
    /// `{ thickness: calls }`. A quoted
    /// key counts, so the quotes that N0101 removes change no meaning. Braces
    /// glued to a word, as in `GET /users/{id:int}`, are characters of a name.
    fn opens_dials(&self, index: usize) -> bool {
        let key = self.skip(index + 1);
        // A `{` straight after the lens, as in `show flow{thickness: calls}`,
        // cannot be part of a name: `fmt` writes it with a space, and the
        // line must mean the same before and after.
        let after_lens = index >= 3
            && self.kind_at(index - 1) == Some(TokenKind::Word)
            && LENSES.contains(&self.tokens[index - 1].text)
            && self.kind_at(index - 2) == Some(TokenKind::Space)
            && self.is_word(index - 3, "show");
        index > 0
            && (after_lens || self.kind_at(index - 1) == Some(TokenKind::Space))
            && self.kind_at(index) == Some(TokenKind::Open)
            && matches!(self.kind_at(key), Some(TokenKind::Word | TokenKind::Quoted))
            && self.kind_at(self.skip(key + 1)) == Some(TokenKind::Colon)
    }

    /// Whether an arrow, a cross or a brace comes between token `from` and the
    /// end of its line.
    fn line_has_structure(&self, from: usize) -> bool {
        let mut index = from;
        while let Some(kind) = self.kind_at(index) {
            match kind {
                TokenKind::Newline => return false,
                TokenKind::Arrow | TokenKind::Cross | TokenKind::Open | TokenKind::Close => {
                    return true;
                }
                _ => index += 1,
            }
        }
        false
    }

    /// The first token after `show`, a lens and `of`, `from` or `by`, when the
    /// tokens from `show`, at index `at`, start that way. `depth` is the brace
    /// depth of the line.
    fn show_argument(&self, at: usize, depth: usize) -> Option<usize> {
        let lens = at + 2;
        let spaced = |index: usize| self.kind_at(index) == Some(TokenKind::Space);
        // A near lens counts only outside braces and on a line with no arrow,
        // cross or brace. Words such as `teams` and `lines` are one edit from a
        // lens, `show teams of Acme -> Hall` is a link, and `show lines of
        // code: 40` inside a block is a fact.
        let is_lens = self.kind_at(lens) == Some(TokenKind::Word)
            && (LENSES.contains(&self.tokens[lens].text)
                || (near_lens(self.tokens[lens].text).is_some()
                    && depth == 0
                    && !self.line_has_structure(lens)));
        if !spaced(at + 1) || !is_lens || !spaced(lens + 1) {
            return None;
        }
        let word = self.skip(lens + 1);
        let joins = ["of", "from", "by"]
            .iter()
            .any(|join| self.is_word(word, join));
        // A word token is whole, so a comma, a colon or a brace straight after
        // the join word is a mistake in the argument, not a longer word.
        joins.then(|| self.skip(word + 1))
    }

    fn show(&mut self, depth: usize, into: &mut Children<'s>) -> Result<NodeKind, Diagnostic> {
        let start = self.pos;
        let argument = self.show_argument(self.pos, depth);
        match self.show_parts(into) {
            Ok(()) => return Ok(NodeKind::Show),
            Err(Some(error)) => return Err(error),
            Err(None) => {}
        }
        if let Some(first) = argument {
            // The lens comes first: the fix of the argument cannot be applied
            // with confidence to a line that names no lens.
            if let Some(error) = self.misspelt_lens(start) {
                return Err(error);
            }
            if let Some(error) = self.bad_argument(first) {
                return Err(error);
            }
        }
        Err(diagnostic(
            "E0008",
            self.span_at(start).start..self.span_at(self.extent(start, Text::Label) - 1).end,
            "A `show` line is `show` and a lens, as in `show flow`, or with `of`, `from` or `by` and a name, as in `show sequence of checkout`. A thing with the name `show` is written `\"show\"`.",
        ))
    }

    /// E0300 for a `show` line whose lens is one edit from a known lens, when
    /// the line is also wrong elsewhere. `check` gives the same code for a
    /// line that parses, but a line that does not parse never reaches it.
    fn misspelt_lens(&self, start: usize) -> Option<Diagnostic> {
        let lens = start + 2;
        let word = self.tokens[lens].text;
        let near = near_lens(word)?;
        let span = self.tokens[lens].span();
        // A comma makes the line a list on main, so the new lens is a guess.
        let comma = self.line_has_comma(lens);
        Some(Diagnostic {
            fix: Some(Fix {
                confidence: if comma {
                    Confidence::Suggested
                } else {
                    Confidence::Safe
                },
                description: format!("Replace `{word}` with `{near}`."),
                edits: vec![Edit {
                    span: span.clone(),
                    text: near.to_owned(),
                }],
            }),
            ..diagnostic(
                "E0300",
                span,
                format!(
                    "`{word}` is not a lens. Write one of: {}.",
                    LENSES.join(", ")
                ),
            )
        })
    }

    /// Whether a comma comes between token `from` and the end of its line.
    fn line_has_comma(&self, from: usize) -> bool {
        (from..)
            .map_while(|index| self.kind_at(index))
            .take_while(|kind| *kind != TokenKind::Newline)
            .any(|kind| kind == TokenKind::Comma)
    }

    /// The error for an argument of a `show` line that holds a comma, or a
    /// character that only a name in double quotes can hold.
    fn bad_argument(&self, first: usize) -> Option<Diagnostic> {
        // A label runs to the end of the line and keeps the braces that close
        // on it, so the span holds the whole argument.
        let end = self.extent(first, Text::Label);
        if end <= first {
            return None;
        }
        let tokens = &self.tokens[first..end];
        let span = self.span_at(first).start..self.span_at(end - 1).end;
        if tokens.iter().any(|token| token.kind == TokenKind::Comma) {
            return Some(diagnostic(
                "E0008",
                span,
                "A `show` line takes one name after `of`, `from` or `by`. Write one `show` line for each name. A name that holds a comma is written in double quotes.",
            ));
        }
        let reserved = tokens.iter().any(|token| {
            matches!(
                token.kind,
                TokenKind::At
                    | TokenKind::Open
                    | TokenKind::Close
                    | TokenKind::Colon
                    | TokenKind::Arrow
                    | TokenKind::Cross
            )
        });
        // A quoted name with more after it is not cured by more quotes.
        let quoted = self.kind_at(first) == Some(TokenKind::Quoted);
        (reserved && !quoted).then(|| self.needs_quotes(span, Text::Name))
    }

    /// Reads `show`, a lens and its clauses. `Err(None)` leaves the error to
    /// [`Parser::show`], which knows the mistakes of a line that is not one.
    fn show_parts(&mut self, into: &mut Children<'s>) -> Result<(), Option<Diagnostic>> {
        let start = self.pos;
        self.bump_as(Some(TokenKind::Keyword), into);
        self.spaces(into);
        if self.kind() != Some(TokenKind::Word) {
            return Err(None);
        }
        let lens = self.tokens[self.pos].text;
        let from = into.len();
        self.bump(into);
        wrap(into, from, NodeKind::Lens);
        let mut seen: Vec<(Clause, Range<usize>)> = Vec::new();
        while !self.at_line_end() {
            self.spaces(into);
            let Some(clause) = self.clause_at(self.pos) else {
                if self.kind() != Some(TokenKind::Word) {
                    return Err(None);
                }
                // The lens comes first, as in `show`. After a word that is no
                // lens, the line keeps the message of a line with no lens.
                if !LENSES.contains(&lens) {
                    return Err(self.misspelt_lens(start));
                }
                return Err(Some(self.unknown_clause()));
            };
            let begin = self.here();
            self.show = Some(ShowText {
                seen: seen
                    .iter()
                    .map(|(clause, _)| *clause)
                    .chain([clause])
                    .collect(),
                field: false,
            });
            let read = self.clause(clause, into);
            self.show = None;
            read?;
            let span = begin..self.span_at(self.pos - 1).end;
            if let Some((_, first)) = seen.iter().find(|(earlier, _)| *earlier == clause) {
                return Err(Some(diagnostic(
                    "E0008",
                    span.clone(),
                    format!(
                        "A `show` line has each clause once, and this line has `{}` and `{}`. Keep one of them.",
                        quote(&self.source[first.clone()]),
                        quote(&self.source[span])
                    ),
                )));
            }
            seen.push((clause, span));
        }
        Ok(())
    }

    /// The clause that the token at `index` starts on a `show` line.
    fn clause_at(&self, index: usize) -> Option<Clause> {
        let word = |text| self.is_word(index, text);
        if self.opens_dials(index) {
            Some(Clause::Dials)
        } else if word("of") || word("from") || word("by") {
            Some(Clause::Arg)
        } else if word("where") {
            Some(Clause::Where)
        } else if word("at")
            && self.kind_at(index + 1) == Some(TokenKind::Space)
            && self.is_word(self.skip(index + 1), "depth")
        {
            Some(Clause::Depth)
        } else {
            None
        }
    }

    /// Reads one clause of a `show` line, from its first word.
    fn clause(
        &mut self,
        clause: Clause,
        into: &mut Children<'s>,
    ) -> Result<(), Option<Diagnostic>> {
        if clause == Clause::Dials {
            return self.dials(into).map_err(Some);
        }
        let from = into.len();
        self.bump_as(Some(TokenKind::Keyword), into);
        self.spaces(into);
        match clause {
            Clause::Arg => {
                if !self.name(NodeKind::Arg, into) {
                    return Err(None);
                }
                // The argument stays a bare child of the line, as it was
                // before the other clauses.
                return Ok(());
            }
            Clause::Depth => {
                self.bump_as(Some(TokenKind::Keyword), into);
                self.spaces(into);
                self.depth_number()?;
                self.bump(into);
                wrap(into, from, NodeKind::Depth);
            }
            Clause::Where => {
                if let Some(ShowText { field, .. }) = &mut self.show {
                    *field = true;
                }
                let key = self.name(NodeKind::Key, into);
                if let Some(ShowText { field, .. }) = &mut self.show {
                    *field = false;
                }
                if !key {
                    return Err(Some(self.where_form()));
                }
                self.spaces(into);
                if !self.is_word(self.pos, "is") {
                    return Err(Some(self.where_form()));
                }
                self.bump_as(Some(TokenKind::Keyword), into);
                self.spaces(into);
                if !self.name(NodeKind::Value, into) {
                    return Err(Some(self.where_form()));
                }
                wrap(into, from, NodeKind::Where);
            }
            Clause::Dials => unreachable!("read by `dials`"),
        }
        Ok(())
    }

    /// Reads the braces of a `show` line: `{`, `channel: field` pairs with
    /// commas between them, and `}`.
    fn dials(&mut self, into: &mut Children<'s>) -> Result<(), Diagnostic> {
        let from = into.len();
        let close = self.closes[self.pos];
        self.bump(into);
        self.spaces(into);
        let read = self.list(true, into).and_then(|entries| {
            match entries.iter().find(|entry| entry.value.is_none()) {
                Some(entry) => Err(self.dials_form(entry.start)),
                None => Ok(()),
            }
        });
        let read = read.and_then(|()| {
            self.spaces(into);
            if self.kind() == Some(TokenKind::Close) {
                Ok(())
            } else {
                Err(self.dials_form(self.pos))
            }
        });
        if let Err(error) = read {
            // The bad line keeps its `}`, so the `}` closes no group around it.
            while close.is_some_and(|close| self.pos <= close) {
                self.bump(into);
            }
            return Err(error);
        }
        self.bump(into);
        wrap(into, from, NodeKind::Dials);
        Ok(())
    }

    /// The error for braces on a `show` line that do not hold only
    /// `channel: field` pairs.
    fn dials_form(&self, index: usize) -> Diagnostic {
        diagnostic(
            "E0008",
            self.span_at(index),
            "The braces of a `show` line bind a channel to a field, as in `show flow { thickness: calls }`. Write `channel: field` pairs with commas between them, and nothing else, inside the braces.",
        )
    }

    /// `load`, a space, one path that holds a `.` or a `/`, and the end of
    /// the line. Any other line that starts with `load` names a thing, as
    /// `load balancer` does.
    fn is_load(&self) -> bool {
        let path = self.pos + 2;
        let named = match self.kind_at(path) {
            Some(TokenKind::Word | TokenKind::Quoted) => {
                crate::format::holds_a_path(self.tokens[path].text)
            }
            _ => false,
        };
        self.kind_at(self.pos + 1) == Some(TokenKind::Space)
            && named
            && matches!(
                self.kind_at(self.skip(path + 1)),
                None | Some(TokenKind::Newline)
            )
    }

    /// Reads `load` and its path.
    fn load(&mut self, into: &mut Children<'s>) -> NodeKind {
        self.bump_as(Some(TokenKind::Keyword), into);
        self.spaces(into);
        let from = into.len();
        self.bump(into);
        wrap(into, from, NodeKind::Path);
        NodeKind::Load
    }

    /// The error for a number after `at depth` that is no whole number, or
    /// that is 0.
    fn depth_number(&self) -> Result<(), Option<Diagnostic>> {
        let span = self.span_at(self.pos);
        let number = (self.kind() == Some(TokenKind::Word))
            .then(|| self.tokens[self.pos].text)
            .filter(|text| text.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|text| text.parse::<usize>().ok());
        match number {
            Some(0) => Err(Some(Diagnostic {
                fix: Some(Fix {
                    confidence: Confidence::Suggested,
                    description: "Replace `0` with `1`.".to_owned(),
                    edits: vec![Edit {
                        span: span.clone(),
                        text: "1".to_owned(),
                    }],
                }),
                ..diagnostic(
                    "E0305",
                    span,
                    "`at depth 0` draws no level, so the picture would be empty. The depth counts the levels that the picture draws: `at depth 1` draws the top-level things, with each group as one box. Write 1 or more.",
                )
            })),
            Some(_) => Ok(()),
            None => {
                let place = if self.at_line_end() {
                    "at the end of the line".to_owned()
                } else {
                    format!("before `{}`", quote(&self.source[span.clone()]))
                };
                Err(Some(diagnostic(
                    "E0008",
                    if self.at_line_end() {
                        span.start..span.start
                    } else {
                        span
                    },
                    format!(
                        "`at depth` takes a whole number, and none is {place}. Write the number of levels to draw, as in `at depth 1`."
                    ),
                )))
            }
        }
    }

    /// The error for a `where` clause that is not `where <field> is <value>`.
    fn where_form(&self) -> Diagnostic {
        let mut span = self.span_at(self.skip(self.pos));
        if self.at_line_end() {
            span.end = span.start;
        }
        diagnostic(
            "E0008",
            span,
            "A `where` clause is `where`, a field, `is` and a value, as in `where owner is Commerce`. A field or a value that holds `is` is written in double quotes.",
        )
    }

    /// E0008 for a word that starts no clause of a `show` line.
    fn unknown_clause(&self) -> Diagnostic {
        let word = quote(self.tokens[self.pos].text);
        diagnostic(
            "E0008",
            self.span_at(self.pos),
            format!(
                "`{word}` starts no clause of a `show` line. After the lens, write any of `of <name>`, `at depth <n>`, `where <field> is <value>` and `{{ <channel>: <field> }}`, in any order, as in `show flow at depth 1`. `from` and `by` take a name as `of` does. A thing whose name starts with `show` is written in double quotes."
            ),
        )
    }

    /// `story`, a name and `{` start a story. Without the brace, `story` is a
    /// word of a name.
    fn is_story(&self) -> bool {
        let mut index = self.pos + 1;
        if self.kind_at(index) != Some(TokenKind::Space) {
            return false;
        }
        index = self.skip(index);
        match self.kind_at(index) {
            Some(TokenKind::Quoted) => index += 1,
            Some(TokenKind::Word) => {
                while matches!(
                    self.kind_at(index),
                    Some(TokenKind::Word | TokenKind::Space)
                ) {
                    index += 1;
                }
            }
            _ => return false,
        }
        self.kind_at(self.skip(index)) == Some(TokenKind::Open)
    }

    fn story(&mut self, depth: usize, into: &mut Children<'s>) -> Result<NodeKind, Diagnostic> {
        self.bump_as(Some(TokenKind::Keyword), into);
        self.spaces(into);
        if !self.name(NodeKind::Name, into) {
            return Err(self.missing("name"));
        }
        self.spaces(into);
        let outer = std::mem::replace(&mut self.in_story, true);
        let opened = self.open(depth, into);
        self.in_story = outer;
        opened?;
        Ok(NodeKind::Story)
    }

    /// Reads the block of a thing or a group. W0012 says such a block states
    /// what it states outside a story, so the story fix must not reach into it.
    fn open_nested(&mut self, depth: usize, into: &mut Children<'s>) -> Result<(), Diagnostic> {
        let outer = std::mem::replace(&mut self.in_story, false);
        let opened = self.open(depth, into);
        self.in_story = outer;
        opened
    }

    fn block_nested(&mut self, depth: usize, into: &mut Children<'s>) {
        let outer = std::mem::replace(&mut self.in_story, false);
        self.block(depth, into);
        self.in_story = outer;
    }

    /// Reads a block, unless the braces are too deep.
    fn open(&mut self, depth: usize, into: &mut Children<'s>) -> Result<(), Diagnostic> {
        if depth >= MAX_DEPTH {
            return Err(diagnostic(
                "E0007",
                self.span_at(self.pos),
                format!(
                    "Braces nest more than {MAX_DEPTH} deep here. Write the inner groups as their own lines."
                ),
            ));
        }
        self.block(depth, into);
        Ok(())
    }

    /// Whether the `{` at the current token opens a block of a bad line.
    /// `after_link_colon` says whether an arrow and then a colon come before
    /// it outside its blocks: the `{` is then in the label of a link. A label
    /// or a value cannot open a group, so a `{` in one is a stray mark, as in `A -> B: uses {braces`, unless it
    /// closes on its line or ends the line. A `{` in any other place opens a
    /// block, as in `G@x { A`, because quotes repair that line into a group.
    fn opens_block(&self, after_link_colon: bool) -> bool {
        let stray = matches!(self.last, Some((_, Text::Label | Text::Value))) || after_link_colon;
        !stray
            || self.closes[self.pos].is_some()
            || matches!(
                self.kind_at(self.skip(self.pos + 1)),
                None | Some(TokenKind::Newline)
            )
    }

    /// Reads a block that nests too deep as plain tokens, up to the `}` that
    /// closes it. Each `}` inside closes a `{` inside, so the `}` after the
    /// block still closes the group around it. The loop does not call itself,
    /// so any depth fits on the stack.
    fn skip_block(&mut self, into: &mut Children<'s>) {
        let open = self.span_at(self.pos);
        let mut depth = 0;
        while let Some(kind) = self.kind() {
            self.bump(into);
            match kind {
                TokenKind::Open => depth += 1,
                TokenKind::Close => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return;
            }
        }
        self.diagnostics.push(diagnostic(
            "E0002",
            open,
            "This `{` never closes. Add a `}` on the line after the last part.",
        ));
    }

    /// Reads `{`, the lines inside, and `}`.
    fn block(&mut self, depth: usize, into: &mut Children<'s>) {
        let open = self.span_at(self.pos);
        let from = into.len();
        // The lines inside are facts of their own. The text before the block
        // stays the last text of this fact.
        let last = self.last;
        self.bump(into);
        self.lines(depth + 1, into);
        self.last = last;
        if self.kind() == Some(TokenKind::Close) {
            self.bump(into);
        } else {
            self.diagnostics.push(diagnostic(
                "E0002",
                open,
                "This `{` never closes. Add a `}` on the line after the last part.",
            ));
        }
        wrap(into, from, NodeKind::Block);
    }

    /// The `}` of the braces that open at `index`, when those braces are
    /// characters of a name: they hold one word and an arrow is on the line.
    fn name_braces(&self, index: usize) -> Option<usize> {
        let close = self.closes[index]?;
        (close == index + 2
            && self.kind_at(index + 1) == Some(TokenKind::Word)
            && self.in_link[index])
            .then_some(close)
    }

    /// The index after the last token of the text that starts at token
    /// `from`. The text ends at the end of the line, at the `}` that closes
    /// the block around it, or at the guess mark and the citation that end the
    /// fact. A name ends at a comma or an arrow. A value ends at a comma that
    /// a fact follows: in `note: install, list` the comma is in the value.
    ///
    /// A `{` is a character of the text only when it closes on its line. In
    /// a name, the braces are characters only when the name is in a link and
    /// the braces hold one word and no space, as in `A -> GET /users/{id}`.
    /// A link cannot hold a group, so such braces can be nothing else. Any
    /// other braces are a group, as in `Team@x{A}`, `Team@x{ A }` and
    /// `Services { Orders }`, and quotes would make one thing of the group
    /// and lose its parts. So `Services { Orders } -> Postgres` gets no
    /// quotes. A label ends before a `{` that follows a space and holds a
    /// comma, a colon or an arrow.
    fn extent(&self, from: usize, text: Text) -> usize {
        let mut end = from;
        let mut index = from;
        loop {
            let kind = match self.kind_at(index) {
                None | Some(TokenKind::Newline | TokenKind::Close | TokenKind::Semi) => {
                    return end;
                }
                Some(kind) => kind,
            };
            let stops = match kind {
                TokenKind::Comma => match text {
                    Text::Name => true,
                    Text::Value => self.starts_fact(index + 1),
                    Text::Label => false,
                },
                TokenKind::Arrow | TokenKind::Cross => text == Text::Name,
                // After an arrow, a colon starts the label, so it is not a
                // character of the target name. Before an arrow it is, as in
                // `a: b{c} -> D`.
                TokenKind::Colon => text == Text::Name && self.after_arrow(from),
                TokenKind::Open => match self.closes[index] {
                    None => true,
                    Some(close) => {
                        let spaced =
                            index > from && self.kind_at(index - 1) == Some(TokenKind::Space);
                        let block = match text {
                            Text::Value => false,
                            Text::Name => self.name_braces(index).is_none(),
                            Text::Label => {
                                spaced
                                    && self.tokens[index..close].iter().any(|token| {
                                        matches!(
                                            token.kind,
                                            TokenKind::Comma
                                                | TokenKind::Colon
                                                | TokenKind::Arrow
                                                | TokenKind::Cross
                                        )
                                    })
                            }
                        };
                        if !block {
                            // The braces are matched, so the text goes on
                            // after the `}` and reads no token twice.
                            index = close;
                        }
                        block
                    }
                },
                _ => (kind == TokenKind::At || self.is_word(index, "?")) && self.ends_fact(index),
            };
            if stops {
                return end;
            }
            if kind != TokenKind::Space {
                end = index + 1;
            }
            index += 1;
        }
    }

    /// Whether an arrow comes before token `from` on its line, in the same
    /// braces.
    fn after_arrow(&self, from: usize) -> bool {
        self.tokens[..from]
            .iter()
            .rev()
            .take_while(|token| !matches!(token.kind, TokenKind::Newline | TokenKind::Open))
            .any(|token| matches!(token.kind, TokenKind::Arrow | TokenKind::Cross))
    }

    /// W0112: the arrow is Mermaid's, and horsegirl has no form for it. The
    /// line is read as a link, so the warning says what the picture shows and
    /// what to write. `edits` are the habit edits of the line.
    fn foreign_arrow(&self, arrow: ForeignArrow, edits: &[Edit]) -> Diagnostic {
        let text = &self.source[arrow.arrow.clone()];
        let (message, fix) = match arrow.kind {
            Foreign::TwoWay => {
                let message = format!(
                    "`{text}` draws an arrowhead at both ends. A horsegirl link has one direction, so the line states only the link from the names before the arrow to the names after it. Write one link for each direction: `A -> B` and `B -> A`."
                );
                // A line that shares its text with a `{` cannot take a second
                // line without breaking its block.
                let fix = arrow.two_way.filter(|(left, ..)| self.indent(left.start).trim().is_empty()).map(|(left, right, end)| {
                    let (left_text, right_text) =
                        (&self.source[left.clone()], &self.source[right.clone()]);
                    let tail = self.source[right.end..end].trim_start_matches(' ');
                    let indent = self.indent(left.start);
                    let text = format!(
                        "{left_text} -> {right_text}{tail}\n{indent}{right_text} -> {left_text}{tail}"
                    );
                    ("Write one link for each direction.", vec![Edit { span: left.start..end, text }])
                });
                (message, fix)
            }
            Foreign::Dotted | Foreign::Thick => {
                let what = if arrow.kind == Foreign::Dotted {
                    "dotted"
                } else {
                    "thick"
                };
                let message = match &arrow.named {
                    Some(named) => format!(
                        "`{text}` is Mermaid's dotted arrow with a label. horsegirl reads the text before `->` as a name, so the line states a plain link from a thing named `{}`. horsegirl draws no dotted link and writes a label after the target, as in `A -> B: label`. Write the line again in that form.",
                        quote(&self.source[named.clone()])
                    ),
                    None => format!(
                        "`{text}` is Mermaid's {what} arrow. horsegirl draws no {what} link, so the line states a plain link. Write `->`."
                    ),
                };
                // The dotted label of a line with a second label cannot move.
                let description = if arrow.named.is_some() {
                    "Write `->`, and move the label after the target."
                } else {
                    "Write `->`."
                };
                let fix = arrow.edit.map(|edit| {
                    let mut all = edits.to_vec();
                    all.push(edit);
                    sort::by_key(&mut all, |edit| edit.span.start);
                    (description, all)
                });
                (message, fix)
            }
            Foreign::Open => (
                format!(
                    "`{text}` is a Mermaid line with no arrowhead. horsegirl has no form for it: every link has a direction. The line states a link from the names before it to the names after it, and that direction is a guess. Write `->` when the left names send to the right names, or remove the line."
                ),
                None,
            ),
            Foreign::Cross => (
                format!(
                    "`{text}` is a Mermaid line that ends in a cross. The line states a link, not a rule. In horsegirl `-x` is a rule, which forbids a link in that direction, so do not write `-x` for the cross. Write `->` for a link, or remove the line."
                ),
                None,
            ),
            Foreign::Circle => (
                format!(
                    "`{text}` is a Mermaid line that ends in a circle, not an arrowhead. horsegirl has no form for it. The line states a link from the names before it to the names after it. Write `->` when that direction is true, or remove the line."
                ),
                None,
            ),
            Foreign::Invisible => (
                format!(
                    "`{text}` is a Mermaid line with no arrowhead that the picture does not draw. horsegirl has no form for it. The line states a link, and the picture draws an arrow. Remove the line, or write `->` when you want the link."
                ),
                None,
            ),
        };
        Diagnostic {
            fix: fix.map(|(description, edits)| Fix {
                confidence: Confidence::Suggested,
                description: description.to_owned(),
                edits,
            }),
            ..diagnostic("W0112", arrow.arrow, message)
        }
    }

    /// The white space between the start of the line and `at`.
    fn indent(&self, at: usize) -> &str {
        let line = self.source[..at].rfind('\n').map_or(0, |index| index + 1);
        &self.source[line..at]
    }

    /// Says that a fact is written in a habit of Mermaid, and what the canonical
    /// line is. The note has a safe fix, and the file still reads as it is.
    fn note_habits(&mut self, start: usize, kind: NodeKind, edits: Vec<Edit>) {
        if edits.is_empty() {
            return;
        }
        // A group states its parts on the lines inside its braces. Those lines
        // have their own notes.
        let stop = if kind == NodeKind::Things {
            (start..self.pos)
                .find(|&index| self.kind_at(index) == Some(TokenKind::Open))
                .unwrap_or(self.pos)
        } else {
            self.pos
        };
        let last = (start..stop)
            .rev()
            .find(|&index| {
                !matches!(
                    self.kind_at(index),
                    Some(TokenKind::Space | TokenKind::Newline)
                )
            })
            .unwrap_or(start);
        // An edit can lie after the last token, such as the `;` after a group's `}`.
        let end = edits
            .iter()
            .map(|edit| edit.span.end)
            .fold(self.span_at(last).end, usize::max);
        let span = self.span_at(start).start..end;
        let mut canonical = String::new();
        let mut from = span.start;
        for edit in &edits {
            canonical.push_str(&self.source[from..edit.span.start]);
            canonical.push_str(&edit.text);
            from = edit.span.end;
        }
        canonical.push_str(&self.source[from..span.end]);
        // The line as written has no label: `A -- p` and `|q| C` are names. The
        // edit that adds a label moves text out of a name, so the canonical
        // form means something else and the fix is only suggested.
        let moves_label = edits
            .iter()
            .any(|edit| edit.span.is_empty() && edit.text.starts_with(": "));
        let (confidence, message) = if moves_label {
            (
                Confidence::Suggested,
                format!(
                    "`{}` is written the way Mermaid writes a label. horsegirl reads the text of the label as part of a name, and the canonical form is `{}`. Check that this is the line you mean, then apply the fix.",
                    quote(&self.source[span.clone()]),
                    quote(&canonical)
                ),
            )
        } else {
            (
                Confidence::Safe,
                format!(
                    "`{}` is written the way Mermaid writes it. horsegirl reads it, and the canonical form is `{}`.",
                    quote(&self.source[span.clone()]),
                    quote(&canonical)
                ),
            )
        };
        self.diagnostics.push(Diagnostic {
            fix: Some(Fix {
                confidence,
                description: "Write the line in the canonical form.".to_owned(),
                edits,
            }),
            ..diagnostic("N0101", span, message)
        });
    }

    fn needs_quotes(&self, span: Range<usize>, text: Text) -> Diagnostic {
        let what = text.word();
        let text = &self.source[span.clone()];
        // A text in double quotes cannot hold a double quote, so advice to add
        // quotes would ask for a form the language does not have. A bare text
        // holds one, so only the reserved character makes it a mistake.
        if text.contains('"') {
            return diagnostic(
                "E0004",
                span,
                format!(
                    "`{}` holds a character that a bare {what} cannot hold, so the {what} needs double quotes, and a text in double quotes cannot hold a double quote. Remove each double quote from the {what}, or remove the character that needs the quotes, and run check again.",
                    quote(text)
                ),
            );
        }
        // A text longer than `MAX_FIX` gets no fix.
        // In `A -x@b` or `show rings from{id}` the quote would touch the word
        // before it and make one word of the two, so a space goes between them.
        let touches = self.source[..span.start]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric);
        let space = if touches { " " } else { "" };
        let fix = (text.len() <= MAX_FIX).then(|| Fix {
            confidence: Confidence::Safe,
            description: format!("Write the {what} in double quotes."),
            edits: vec![Edit {
                span: span.clone(),
                text: format!("{space}\"{text}\""),
            }],
        });
        let text = quote(text);
        Diagnostic {
            fix,
            ..diagnostic(
                "E0004",
                span,
                format!(
                    "`{text}` holds a character that a bare {what} cannot hold. Write the {what} in double quotes."
                ),
            )
        }
    }

    fn missing(&self, what: &str) -> Diagnostic {
        let index = self.skip(self.pos);
        let mut span = self.span_at(index);
        let place = match self.kind_at(index) {
            Some(TokenKind::Unclosed) => return self.unexpected(index),
            None | Some(TokenKind::Newline) => {
                // The span is the place where the text goes, and not the line
                // break after it.
                span.end = span.start;
                "at the end of the line".to_owned()
            }
            Some(_) => format!("before `{}`", quote(&self.source[span.clone()])),
        };
        let mut message = format!("A {what} is missing {place}. Write the {what} there.");
        // A Mermaid arrow with no form is no reason to expect a name after it.
        let before = &self.tokens[self.last_token(index)];
        if before.kind == TokenKind::Arrow && foreign(before.text).is_some() {
            message = format!(
                "{message} `{}` is a Mermaid arrow that horsegirl has no form for. Write a name on both sides, or remove the line.",
                before.text
            );
        }
        diagnostic("E0006", span, message)
    }

    fn unexpected(&self, index: usize) -> Diagnostic {
        let span = self.span_at(index);
        let text = quote(&self.source[span.clone()]);
        match self.kind_at(index) {
            Some(TokenKind::Unclosed) => diagnostic("E0005", span, UNCLOSED),
            _ => diagnostic(
                "E0001",
                span,
                format!(
                    "Cannot read `{text}` here. Write one fact on a line: a name, a link with `->`, or a name with braces."
                ),
            ),
        }
    }
}

const UNCLOSED: &str =
    "A double quote opens here and does not close. Add the closing `\"` on the same line.";

/// A label as the canonical form writes it: bare when every character is a
/// plain one, else in double quotes. A label with a double quote, or with
/// nothing in it, has no canonical form.
fn canonical_label(text: &str) -> Option<String> {
    if text.is_empty() || text.contains(['"', '\n', '\r']) {
        return None;
    }
    let plain = text
        .chars()
        .all(|c| c.is_alphanumeric() || " .,!/_-()'+=*&%<>[]".contains(c))
        && !text.contains("  ");
    Some(if plain {
        text.to_owned()
    } else {
        format!("\"{text}\"")
    })
}

/// Whether a name that holds `text` reads the same without double quotes. The
/// reader gives a bare name back with one space between words, so `text` must
/// already be written that way. It also must not hold a mark that a bare name
/// cannot, or a word that a bare line reads as something else.
fn bare_is_safe(text: &str) -> bool {
    let plain = text.split(' ').all(|word| {
        !word.is_empty()
            && !word
                .contains(|c: char| c.is_whitespace() || c == '\u{feff}' || ",:{}@\";".contains(c))
            && !matches!(word, "?" | "-x")
            && !word.contains("->")
            // A Mermaid arrow such as `==>`, `---` or `~~~` reads as a second
            // arrow. The reader ends that arrow at a `|`, as in `---|q`.
            && foreign(crate::format::arrow_part(word)).is_none()
    });
    // A bare name that ends in `?` at the end of a line gives W0111, whose fix
    // would make the `?` a guess mark. The quotes keep the `?` in the name.
    plain
        && !text.ends_with('?')
        && !text.starts_with('#')
        && !text.starts_with("show")
        && !text.starts_with("story")
        && !crate::format::load_text(text)
        && !crate::format::header_text(text)
        && !text.contains("->")
}
