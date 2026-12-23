//! The formatter: a file to its one canonical form.
//!
//! The formatter reads the lossless tree and prints it again. It changes the
//! layout and the spelling of a name, and nothing that the file states:
//!
//! - One statement on each line, indented two spaces for each level of braces.
//! - One space around an arrow, none before a colon, one after it.
//! - A comma and a space between names and between facts.
//! - The facts of one statement in the order of their keys.
//! - A block that holds one line of names or facts stays on the line of its
//!   name. Any other block has a line for each part.
//! - A name or a value in quotes loses them when a bare one reads the same
//!   (ADR-119). A name that needs quotes keeps them.
//! - A run of white space inside a name or a label is one space. A comment
//!   stays as it is, and a run of blank lines is one blank line.
//! - Line breaks are `\n`, and the file ends with one.
//!
//! A file with an error has no canonical form, so the formatter refuses it.
//!
//! Two bare names need quotes and cannot have them, because quotes cannot hold
//! a `"`: a name that starts with `#` and holds a `"`, and a fact value that
//! ends in ` ?` and holds a `"`. A file with such a name has no canonical form
//! that states the same things. The formatter returns that file as it is, and
//! [`unquotable_name`] gives the name.

use crate::sort;
use crate::syntax::{Diagnostic, Element, Node, NodeKind, Token, TokenKind, foreign, parse};

/// Prints `source` in its canonical form.
///
/// # Errors
///
/// Returns the errors of the file when it has any. The warnings do not stop
/// the formatter.
pub fn format(source: &str) -> Result<String, Vec<Diagnostic>> {
    let parse = parse(source);
    let errors: Vec<_> = parse
        .diagnostics
        .into_iter()
        .filter(|diagnostic| diagnostic.code.starts_with('E'))
        .collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    // Two bare names need quotes. A name that starts with `#` reads as a name
    // after a `{` and as a comment at the start of a line, and the formatter
    // can move it there. A fact value that ends in ` ?` reads as a guess when
    // the sort moves it to the end of the line. Quotes cannot hold a `"`, so
    // with a `"` in such a name no form is both canonical and the same file,
    // and the file stays as it is.
    if unquotable(&parse.tree).is_some() {
        return Ok(source.to_owned());
    }
    let mut out = String::new();
    lines(&parse.tree.children, 0, &mut out);
    Ok(out)
}

/// The first name in `source` that keeps the file from a canonical form.
///
/// The name is bare, needs quotes and holds a `"`: it starts with `#`, or it
/// is a fact value that ends in ` ?`. [`format`] returns a file with such a
/// name as it is, so a caller asks here whether the file is in canonical form
/// or has none.
#[must_use]
pub fn unquotable_name(source: &str) -> Option<String> {
    unquotable(&parse(source).tree)
}

fn unquotable(node: &Node<'_>) -> Option<String> {
    let named = matches!(
        node.kind,
        NodeKind::Name | NodeKind::Key | NodeKind::Value | NodeKind::Arg
    );
    if named {
        let text = squeeze(node);
        let needs_quotes =
            text.starts_with('#') || (node.kind == NodeKind::Value && text.ends_with(" ?"));
        return (needs_quotes && text.contains('"')).then_some(text);
    }
    node.children.iter().find_map(|child| match child {
        Element::Node(inner) => unquotable(inner),
        Element::Token(_) => None,
    })
}

/// Prints the statements and the comments of a file or of a block, a line for
/// each. Two or more line breaks between two of them keep one blank line.
fn lines(children: &[Element<'_>], depth: usize, out: &mut String) {
    let mut breaks = 0;
    let mut first = true;
    for child in children {
        let text = match child {
            Element::Token(token) => match token.kind {
                TokenKind::Newline => {
                    breaks += 1;
                    continue;
                }
                TokenKind::Comment => token.text.trim_end().to_owned(),
                _ => continue,
            },
            Element::Node(node) => statement(node, depth),
        };
        if !first && breaks > 1 {
            out.push('\n');
        }
        first = false;
        breaks = 0;
        out.push_str(&"  ".repeat(depth));
        out.push_str(&text);
        out.push('\n');
    }
}

/// The text of a statement. A block inside it ends with its own `}`.
fn statement(node: &Node<'_>, depth: usize) -> String {
    let mut text = match node.kind {
        NodeKind::Link | NodeKind::Rule => link(node),
        NodeKind::Things => things(node, depth),
        NodeKind::Facts => facts(node),
        NodeKind::Show => show(node),
        NodeKind::Story => story(node, depth),
        NodeKind::Load => load(node),
        // An error never reaches here, and any other shape keeps its text.
        _ => return node.to_string(),
    };
    if node.kind != NodeKind::Show && node.kind != NodeKind::Story {
        for child in &node.children {
            match child {
                Element::Token(token) if token.kind == TokenKind::Guess => text.push_str(" ?"),
                Element::Node(cite) if cite.kind == NodeKind::Cite => {
                    text.push_str(" @ ");
                    text.push_str(&path(cite));
                }
                _ => {}
            }
        }
    }
    text
}

fn link(node: &Node<'_>) -> String {
    let mut text = String::new();
    for child in &node.children {
        match child {
            Element::Node(inner) if inner.kind == NodeKind::Names => {
                text.push_str(&names(inner));
            }
            // A colon with no label stays. Without it, a name that ends in a
            // `?` would read as a guess.
            Element::Token(token) if token.kind == TokenKind::Colon => text.push(':'),
            Element::Node(inner) if inner.kind == NodeKind::Label => {
                text.push(' ');
                text.push_str(&label(inner));
            }
            // An arrow with no horsegirl form stays as written: " -> " would
            // state a link that the author did not write, and drop W0112.
            Element::Token(token) if token.kind == TokenKind::Arrow => {
                let arrow = if crate::syntax::foreign(token.text).is_some() {
                    token.text
                } else {
                    "->"
                };
                text.push(' ');
                text.push_str(arrow);
                text.push(' ');
            }
            Element::Token(token) if token.kind == TokenKind::Cross => text.push_str(" -x "),
            _ => {}
        }
    }
    text
}

fn things(node: &Node<'_>, depth: usize) -> String {
    let mut text = String::new();
    for child in &node.children {
        match child {
            Element::Node(inner) if inner.kind == NodeKind::Names => text.push_str(&names(inner)),
            Element::Node(inner) if inner.kind == NodeKind::Block => {
                text.push(' ');
                text.push_str(&block(inner, depth, true));
            }
            _ => {}
        }
    }
    text
}

fn story(node: &Node<'_>, depth: usize) -> String {
    let mut text = String::from("story");
    for child in &node.children {
        match child {
            Element::Node(inner) if inner.kind == NodeKind::Name => {
                text.push(' ');
                text.push_str(&name(inner));
            }
            Element::Node(inner) if inner.kind == NodeKind::Block => {
                text.push(' ');
                text.push_str(&block(inner, depth, false));
            }
            _ => {}
        }
    }
    text
}

/// `load` and its path, as written.
fn load(node: &Node<'_>) -> String {
    let path = node.children.iter().find_map(|child| match child {
        Element::Node(path) if path.kind == NodeKind::Path => Some(path.to_string()),
        _ => None,
    });
    format!("load {}", path.unwrap_or_default())
}

/// A `show` line with its clauses in the order of the grammar: the argument,
/// `at depth`, `where` and the braces.
fn show(node: &Node<'_>) -> String {
    let mut text = String::from("show");
    let (mut arg, mut depth, mut select, mut dials) = (None, None, None, None);
    let mut keyword = "of";
    for child in &node.children {
        match child {
            Element::Node(inner) if inner.kind == NodeKind::Lens => {
                text.push(' ');
                text.push_str(&inner.to_string());
            }
            Element::Token(token) if token.kind == TokenKind::Keyword => keyword = token.text,
            Element::Node(inner) if inner.kind == NodeKind::Arg => {
                arg = Some(format!(" {keyword} {}", show_text(inner)));
            }
            Element::Node(inner) if inner.kind == NodeKind::Depth => {
                let number = inner
                    .children
                    .iter()
                    .rev()
                    .find_map(|element| match element {
                        Element::Token(token) if token.kind == TokenKind::Word => Some(token.text),
                        _ => None,
                    });
                depth = number.map(|number| format!(" at depth {number}"));
            }
            Element::Node(inner) if inner.kind == NodeKind::Where => {
                let mut parts = inner.children.iter().filter_map(|element| match element {
                    Element::Node(part) => Some(show_text(part)),
                    Element::Token(_) => None,
                });
                if let (Some(key), Some(value)) = (parts.next(), parts.next()) {
                    select = Some(format!(" where {key} is {value}"));
                }
            }
            Element::Node(inner) if inner.kind == NodeKind::Dials => {
                dials = Some(format!(" {{ {} }}", facts(inner)));
            }
            _ => {}
        }
    }
    for clause in [arg, depth, select, dials].into_iter().flatten() {
        text.push_str(&clause);
    }
    text
}

/// A text of a `show` line. A bare text there ends before a word that starts
/// a clause, and `fmt` moves the clauses, so a text that holds such a word
/// keeps or gets double quotes.
fn show_text(node: &Node<'_>) -> String {
    let text = name(node);
    // Quotes cannot hold a `"`, so such a text stays as it is.
    if starts_clause(&text) && !text.contains('"') {
        format!("\"{text}\"")
    } else {
        text
    }
}

/// Whether `text` holds a word that starts a clause of a `show` line, so a
/// bare text there would end before that word.
pub(crate) fn starts_clause(text: &str) -> bool {
    // The words are split as the lexer splits them, so a name whose words are
    // separated by a tab or a no-break space is still seen to start a clause.
    let words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || c == '\u{feff}')
        .collect();
    words
        .iter()
        .any(|word| ["of", "from", "by", "where", "is"].contains(word))
        || words.windows(2).any(|pair| pair == ["at", "depth"])
}

/// A block, from its `{` to its `}`. `depth` is the level of the line that
/// holds the `{`. `inline` allows the block to stay on that line.
fn block(node: &Node<'_>, depth: usize, inline: bool) -> String {
    let inside: Vec<_> = node
        .children
        .iter()
        .filter(|child| match child {
            Element::Node(_) => true,
            Element::Token(token) => token.kind == TokenKind::Comment,
        })
        .collect();
    if inside.is_empty() {
        return "{}".to_owned();
    }
    // A comment ends its line, so a block with one cannot be one line.
    if inline && let [Element::Node(only)] = inside[..] {
        let short = match only.kind {
            NodeKind::Facts => true,
            NodeKind::Things => !only
                .children
                .iter()
                .any(|child| matches!(child, Element::Node(n) if n.kind == NodeKind::Block)),
            _ => false,
        };
        if short {
            return format!("{{ {} }}", statement(only, depth));
        }
    }
    let mut out = String::from("{\n");
    lines(&node.children, depth + 1, &mut out);
    out.push_str(&"  ".repeat(depth));
    out.push('}');
    out
}

/// The names of a list, with a comma and a space between them.
fn names(node: &Node<'_>) -> String {
    let parts: Vec<_> = node
        .children
        .iter()
        .filter_map(|child| match child {
            Element::Node(inner) => Some(name(inner)),
            Element::Token(_) => None,
        })
        .collect();
    parts.join(", ")
}

fn facts(node: &Node<'_>) -> String {
    let mut parts: Vec<(String, String)> = node
        .children
        .iter()
        .filter_map(|child| match child {
            Element::Node(fact) if fact.kind == NodeKind::Fact => {
                let mut key = String::new();
                let mut value = String::new();
                for part in &fact.children {
                    match part {
                        Element::Node(inner) if inner.kind == NodeKind::Key => {
                            key = name(inner);
                        }
                        Element::Node(inner) if inner.kind == NodeKind::Value => {
                            value = name(inner);
                        }
                        _ => {}
                    }
                }
                Some((key.clone(), format!("{key}: {value}")))
            }
            _ => None,
        })
        .collect();
    // The sort is stable, so two facts with one key keep their order.
    sort::by(&mut parts, |a, b| a.0.cmp(&b.0));
    let parts: Vec<_> = parts.into_iter().map(|(_, text)| text).collect();
    parts.join(", ")
}

/// A name, a key, a value or an argument.
fn name(node: &Node<'_>) -> String {
    let tokens: Vec<&Token<'_>> = node
        .children
        .iter()
        .filter_map(|child| match child {
            Element::Token(token) => Some(token),
            Element::Node(_) => None,
        })
        .collect();
    if let [token] = tokens[..]
        && token.kind == TokenKind::Quoted
    {
        // The model keeps the text inside quotes exactly, so the formatter
        // drops the quotes only when the bare text is the same text.
        let inside = &token.text[1..token.text.len() - 1];
        return if bare(inside) && inside == squeeze_text(inside) {
            inside.to_owned()
        } else {
            token.text.to_owned()
        };
    }
    // A bare name moves to the start of a line when a block opens out, and `#`
    // starts a comment there. `unquotable` has dealt with a name that
    // quotes cannot hold.
    let bare_name = squeeze(node);
    // A trailing `?` in a fact value would become a guess when the fact sort
    // moves the value to the end of the line.
    if bare_name.starts_with('#') || (node.kind == NodeKind::Value && bare_name.ends_with(" ?")) {
        return format!("\"{bare_name}\"");
    }
    // A thing whose name starts with `show`, `story` or `load` and a path can
    // read as that kind of line once `fmt` moves its braces or its spaces, as
    // `show flow at depth 1{owner: team}` would. `bare` says such a name
    // needs quotes, and quotes keep it a thing wherever its braces go.
    if node.kind == NodeKind::Name && starts_a_line(&bare_name) && !bare_name.contains('"') {
        return format!("\"{bare_name}\"");
    }
    bare_name
}

/// Whether a bare name starts with a word that starts a line of its own:
/// `show`, `story`, or `load` and a path.
fn starts_a_line(text: &str) -> bool {
    let first = text.split(' ').next().unwrap_or_default();
    ["show", "story"].contains(&first) || load_text(text)
}

/// Whether `text` is a Mermaid header: `graph` or `flowchart`, then an
/// optional direction. Bare on the first line of a file it reads as a header
/// and states no thing, so the name keeps its quotes.
pub(crate) fn header_text(text: &str) -> bool {
    let mut words = text.split(' ');
    matches!(words.next(), Some("graph" | "flowchart"))
        && match (words.next(), words.next()) {
            (None, _) => true,
            (Some(direction), None) => ["TD", "TB", "BT", "LR", "RL"].contains(&direction),
            _ => false,
        }
}

/// Whether `text` reads back as one name when it has no quotes. It is a
/// one-line text of words with single spaces.
pub(crate) fn bare(text: &str) -> bool {
    let words: Vec<_> = text.split(' ').collect();
    !text.is_empty()
        && !text.contains(['"', ',', ':', '{', '}', '@'])
        && !text.contains("->")
        // The reader reads U+FEFF as space, so a name that holds one needs quotes.
        && !text.contains('\u{feff}')
        // `#` starts a comment at the start of a line.
        && !text.starts_with('#')
        // A bare name that ends in `?` at the end of a line gives W0111.
        && !text.ends_with('?')
        // A `;` at the end of a line is a mark, not part of the name.
        && !text.ends_with(';')
        && !words.iter().any(|word| word.is_empty() || ["-x", "?"].contains(word))
        // A Mermaid arrow such as `==>`, `---` or `~~~` reads as a second
        // arrow. The reader ends that arrow at a `|`, as in `---|q`.
        && !words.iter().any(|word| foreign(arrow_part(word)).is_some())
        // `show` and `story` start a line of their own.
        && !["show", "story"].contains(&words[0])
        && !load_text(text)
        && !header_text(text)
}

/// Whether `text`, bare and alone on a line, reads as a `load` line: `load`
/// and one word that holds a `.` or a `/`. Such a name keeps its quotes.
pub(crate) fn load_text(text: &str) -> bool {
    text.strip_prefix("load ")
        .is_some_and(|path| !path.contains(' ') && holds_a_path(path))
}

/// Whether the word after `load` holds a `.` or a `/`, so it reads as a path.
// Bytes, not a `[char]` pattern: a char pattern costs the WebAssembly
// package its own search code.
pub(crate) fn holds_a_path(word: &str) -> bool {
    word.bytes().any(|b| b == b'.' || b == b'/')
}

/// The part of a word that the reader tests for a Mermaid arrow: the part
/// before the first `|`.
pub(crate) fn arrow_part(word: &str) -> &str {
    word.split('|').next().unwrap_or(word)
}

/// A label. A label of one quoted text keeps that text exactly, as the model
/// does. Any other label has one space between words.
fn label(node: &Node<'_>) -> String {
    let mut tokens = Vec::new();
    collect(node, &mut tokens);
    if let [token] = tokens[..]
        && token.kind == TokenKind::Quoted
    {
        return token.text.to_owned();
    }
    squeeze(node)
}

fn collect<'a, 's>(node: &'a Node<'s>, into: &mut Vec<&'a Token<'s>>) {
    for child in &node.children {
        match child {
            Element::Node(inner) => collect(inner, into),
            Element::Token(token) => into.push(token),
        }
    }
}

/// The tokens of a node as text, with each run of spaces as one space.
/// A quoted token is exact text, as in the model, so its spaces stay.
fn squeeze(node: &Node<'_>) -> String {
    let mut tokens = Vec::new();
    collect(node, &mut tokens);
    let mut out = String::new();
    let mut gap = false;
    for token in tokens {
        if token.kind == TokenKind::Quoted {
            if gap && !out.is_empty() {
                out.push(' ');
            }
            gap = false;
            out.push_str(token.text);
            continue;
        }
        for c in token.text.chars() {
            // The lexer reads a byte order mark as a space, so the formatter does too.
            if c.is_whitespace() || c == '\u{feff}' {
                gap = true;
            } else {
                if gap && !out.is_empty() {
                    out.push(' ');
                }
                gap = false;
                out.push(c);
            }
        }
    }
    out
}

fn squeeze_text(text: &str) -> String {
    // The lexer reads a byte order mark as a space, so the formatter does too.
    text.split(|c: char| c.is_whitespace() || c == '\u{feff}')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The path of a citation, without the `@`.
fn path(node: &Node<'_>) -> String {
    node.children
        .iter()
        .filter_map(|child| match child {
            Element::Token(token) if !matches!(token.kind, TokenKind::At | TokenKind::Space) => {
                Some(token.text)
            }
            _ => None,
        })
        .collect()
}
