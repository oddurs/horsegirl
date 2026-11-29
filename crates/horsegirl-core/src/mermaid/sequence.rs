//! Reads a Mermaid `sequenceDiagram` as one story, as the Answer of SPIKE-194
//! maps it. A message is a step, a participant is a thing, a note is a fact
//! and a box is a group. A construct that changes who talks to whom, or when,
//! and that a story cannot say, gives a warning. A construct that only
//! changes how the picture looks is dropped without one.

use std::collections::BTreeMap;
use std::ops::Range;

use super::{Converted, distinct, names, plain, quoted};
use crate::diagnostic::Diagnostic;

/// The arrows of a message, longest first, so that `-->>` wins over `-->`.
/// The two that start with `<<` point both ways, which a step cannot say.
const ARROWS: [&str; 10] = [
    "<<-->>", "<<->>", "-->>", "--x", "--)", "-->", "->>", "-x", "-)", "->",
];

/// The words that open a block whose condition a story cannot hold.
/// `par_over` is the form of `par` that draws over the participants.
const BLOCKS: [&str; 7] = ["alt", "opt", "loop", "par", "par_over", "critical", "break"];

/// The CSS colour names, which Mermaid reads before the title of a `box`.
const COLOURS: &str = "aliceblue antiquewhite aqua aquamarine azure beige bisque black \
blanchedalmond blue blueviolet brown burlywood cadetblue chartreuse chocolate coral \
cornflowerblue cornsilk crimson cyan darkblue darkcyan darkgoldenrod darkgray darkgreen \
darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon \
darkseagreen darkslateblue darkslategray darkslategrey darkturquoise darkviolet deeppink \
deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite forestgreen fuchsia gainsboro \
ghostwhite gold goldenrod gray green greenyellow grey honeydew hotpink indianred indigo \
ivory khaki lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan \
lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen \
lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime limegreen linen \
magenta maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen \
mediumslateblue mediumspringgreen mediumturquoise mediumvioletred midnightblue mintcream \
mistyrose moccasin navajowhite navy oldlace olive olivedrab orange orangered orchid \
palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru pink plum \
powderblue purple rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown \
seagreen seashell sienna silver skyblue slateblue slategray slategrey snow springgreen \
steelblue tan teal thistle tomato turquoise violet wheat white whitesmoke yellow \
yellowgreen transparent currentcolor";

struct Participant {
    id: String,
    /// The text after `as`, which names the thing.
    alias: Option<String>,
    /// The index of the box that holds it.
    group: Option<usize>,
}

struct Step {
    from: usize,
    to: usize,
    label: Option<String>,
}

/// What an `end` closes.
enum Open {
    /// A `box`, by its index, or `None` for a box with no title.
    Box(Option<usize>),
    /// A block or a `rect`, which holds no thing.
    Other,
}

#[derive(Default)]
struct Diagram {
    participants: Vec<Participant>,
    seen: BTreeMap<String, usize>,
    steps: Vec<Step>,
    /// Each note, in source order: the thing it is on and its text.
    notes: Vec<(usize, String)>,
    /// The id and the title of each box, in source order.
    boxes: Vec<(String, String)>,
    open: Vec<Open>,
    title: Option<String>,
    diagnostics: Vec<Diagnostic>,
}

/// `text`, a Mermaid sequence diagram with its header, front matter and `%%`
/// lines written as spaces, as one story named by its `title` or by `name`.
pub(super) fn convert(text: &str, name: &str) -> Converted {
    let mut diagram = Diagram::default();
    let mut lines = text.split_inclusive('\n');
    let mut at = 0;
    while let Some(line) = lines.next() {
        let start = at;
        at += line.len();
        let body = line.trim_end_matches(['\n', '\r']);
        let lead = body.len() - body.trim_start().len();
        let trimmed = body.trim();
        let span = start + lead..start + lead + trimmed.len();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // `accDescr {` opens a description of several lines.
        if word(trimmed).0.eq_ignore_ascii_case("accDescr") && trimmed.ends_with('{') {
            let mut end = span.end;
            for more in lines.by_ref() {
                end = at + more.trim_end().len();
                at += more.len();
                if more.contains('}') {
                    break;
                }
            }
            diagram.unknown(text, span.start..end);
            continue;
        }
        diagram.line(text, trimmed, span);
    }
    let levels = distinct(|levels| {
        let text = diagram.write(name, levels);
        (text, names(diagram.items(), levels))
    });
    Converted {
        text: diagram.write(name, &levels),
        diagnostics: diagram.diagnostics,
    }
}

/// The first word of `line`, which ends at a space or a `:`, and the rest.
fn word(line: &str) -> (&str, &str) {
    let end = line
        .find(|c: char| c.is_whitespace() || c == ':')
        .unwrap_or(line.len());
    (&line[..end], &line[end..])
}

/// `rest` after a keyword, when the keyword ends at a space.
fn after_space(rest: &str) -> Option<&str> {
    rest.starts_with(char::is_whitespace).then(|| rest.trim())
}

impl Diagram {
    /// Reads one line that is not blank and not a comment.
    fn line(&mut self, text: &str, line: &str, span: Range<usize>) {
        let (first, rest) = word(line);
        let keyword = first.to_ascii_lowercase();
        let known = match keyword.as_str() {
            "participant" | "actor" => after_space(rest).is_some_and(|rest| self.declare(rest)),
            "create" => after_space(rest).is_some_and(|rest| {
                let (kind, rest) = word(rest);
                ["participant", "actor"].contains(&kind.to_ascii_lowercase().as_str())
                    && after_space(rest).is_some_and(|rest| self.declare(rest))
            }),
            "destroy" | "activate" | "deactivate" => after_space(rest).is_some(),
            "autonumber" | "else" | "and" | "option" => true,
            "end" => {
                self.open.pop();
                rest.trim().is_empty()
            }
            "rect" => {
                self.open.push(Open::Other);
                true
            }
            "box" => {
                self.open_box(rest);
                true
            }
            "title" => {
                let title = plain(rest.trim().trim_start_matches(':'), false);
                self.title = (!title.is_empty()).then_some(title);
                true
            }
            "note" => after_space(rest).is_some_and(|rest| self.note(rest)),
            _ if BLOCKS.contains(&keyword.as_str())
                && (rest.is_empty() || rest.starts_with(char::is_whitespace)) =>
            {
                self.open.push(Open::Other);
                self.block(&keyword, rest.trim(), line, span.clone());
                true
            }
            _ => false,
        };
        if !known && !self.message(line, span.clone()) {
            self.unknown(text, span);
        }
    }

    /// The index of the participant `id`, which a first mention adds.
    fn participant(&mut self, id: &str) -> usize {
        if let Some(&index) = self.seen.get(id) {
            return index;
        }
        let index = self.participants.len();
        self.seen.insert(id.to_owned(), index);
        self.participants.push(Participant {
            id: id.to_owned(),
            alias: None,
            group: None,
        });
        index
    }

    /// Reads `A` or `A as Long name` after `participant` or `actor`.
    fn declare(&mut self, rest: &str) -> bool {
        let (id, alias) = match rest.find(" as ") {
            Some(at) => (rest[..at].trim(), Some(rest[at + 4..].trim())),
            None => (rest, None),
        };
        if id.is_empty() {
            return false;
        }
        let index = self.participant(id);
        if let Some(alias) = alias.filter(|alias| !alias.is_empty()) {
            self.participants[index].alias = Some(alias.to_owned());
        }
        let group = self.open.iter().rev().find_map(|open| match open {
            Open::Box(group) => Some(*group),
            Open::Other => None,
        });
        if let Some(group) = group.flatten() {
            self.participants[index].group = Some(group);
        }
        true
    }

    /// Opens a `box`. Mermaid reads a colour before the title, as in
    /// `box Aqua Front end` or `box rgb(0, 0, 0) Front end`.
    fn open_box(&mut self, rest: &str) {
        let rest = rest.trim();
        let lower = rest.to_ascii_lowercase();
        let functional = ["rgb", "rgba", "hsl", "hsla"].iter().any(|f| {
            lower
                .strip_prefix(f)
                .is_some_and(|after| after.trim_start().starts_with('('))
        });
        let title = if functional {
            rest.rfind(')').map_or("", |close| &rest[close + 1..])
        } else {
            let (first, after) = word(rest);
            let colour = COLOURS
                .split_whitespace()
                .any(|name| name.eq_ignore_ascii_case(first));
            if colour { after } else { rest }
        };
        let title = plain(title.trim(), false);
        // A box with no title draws a frame, and names no group.
        let group = (!title.is_empty()).then(|| {
            self.boxes
                .push((format!(":box{}", self.boxes.len()), title));
            self.boxes.len() - 1
        });
        self.open.push(Open::Box(group));
    }

    /// Reads `over A,B: text`, `left of A: text` or `right of A: text`.
    fn note(&mut self, rest: &str) -> bool {
        let lower = rest.to_ascii_lowercase();
        let Some(place) = ["over", "left of", "right of"]
            .iter()
            .find(|place| lower.starts_with(*place))
        else {
            return false;
        };
        let rest = &rest[place.len()..];
        let (names, raw) = rest.split_once(':').unwrap_or((rest, ""));
        let mut first = None;
        for id in names.split(',').map(str::trim) {
            if id.is_empty() {
                return false;
            }
            let index = self.participant(id);
            first.get_or_insert(index);
        }
        let note = plain(raw, false);
        if let Some(first) = first
            && !note.is_empty()
        {
            self.notes.push((first, note));
        }
        true
    }

    /// The warning for a block, whose steps stay in the story.
    fn block(&mut self, kind: &str, condition: &str, line: &str, span: Range<usize>) {
        let condition = if condition.is_empty() {
            "no condition".to_owned()
        } else {
            format!("the condition `{condition}`")
        };
        self.diagnostics.push(Diagnostic {
            code: "W0603",
            span,
            message: format!(
                "`{line}` opens a Mermaid `{kind}` block, and a story holds its steps in one order with no condition. convert kept the steps inside the block in the story, in the order of the file, and dropped the block and {condition}. Read those steps again: when two branches must not follow each other, write a story for each branch by hand."
            ),
            fix: None,
        });
    }

    /// Reads `A->>B: text` as a step. Gives `false` when `line` is no message.
    fn message(&mut self, line: &str, span: Range<usize>) -> bool {
        let found = line.char_indices().skip(1).find_map(|(at, _)| {
            ARROWS
                .iter()
                .find(|arrow| line[at..].starts_with(*arrow))
                .map(|arrow| (at, *arrow))
        });
        let Some((at, arrow)) = found else {
            return false;
        };
        if arrow.starts_with("<<") {
            return false;
        }
        let from = line[..at].trim();
        let rest = line[at + arrow.len()..].trim_start();
        // `+` and `-` after the arrow start and end a bar, which the lens draws.
        let rest = rest.strip_prefix(['+', '-']).unwrap_or(rest);
        let (to, raw) = rest.split_once(':').unwrap_or((rest, ""));
        let to = to.trim();
        // A Mermaid id holds no `:`, so a line such as `accDescr: A->B` is
        // no message.
        if from.is_empty() || to.is_empty() || from.contains(':') {
            return false;
        }
        let from_index = self.participant(from);
        let to_index = self.participant(to);
        let label = plain(raw, false);
        self.steps.push(Step {
            from: from_index,
            to: to_index,
            label: (!label.is_empty()).then_some(label),
        });
        if arrow.ends_with('x') {
            self.diagnostics.push(Diagnostic {
                code: "W0601",
                span,
                message: format!(
                    "`{arrow}` in `{line}` is a Mermaid lost message, which horsegirl has no form for. convert wrote the step with `->`, because `-x` in horsegirl forbids the link. Remove the step when the message must not arrive."
                ),
                fix: None,
            });
        }
        true
    }

    fn unknown(&mut self, text: &str, span: Range<usize>) {
        let line = text[span.clone()].trim();
        self.diagnostics.push(Diagnostic {
            code: "W0600",
            span,
            message: format!(
                "convert does not understand `{line}`, so the facts of this line are left out. Write them in horsegirl by hand."
            ),
            fix: None,
        });
    }

    /// Each participant, then each box, as [`names`] reads them.
    fn items(&self) -> impl Iterator<Item = (&str, Option<&str>, &str)> {
        let participants = self.participants.iter().map(|p| {
            (
                p.id.as_str(),
                Some(p.alias.as_deref().unwrap_or(&p.id)),
                p.id.as_str(),
            )
        });
        let boxes = self
            .boxes
            .iter()
            .map(|(id, title)| (id.as_str(), Some(title.as_str()), "box"));
        participants.chain(boxes)
    }

    /// The horsegirl file: the things in the order of their columns, a box as
    /// a group in the place of its first part, the notes, the story and the
    /// `show` line that draws it.
    fn write(&self, name: &str, levels: &BTreeMap<&str, usize>) -> String {
        let names = names(self.items(), levels);
        let thing = |index: usize| quoted(&names[self.participants[index].id.as_str()]);
        let mut lines = Vec::new();
        let mut written = vec![false; self.boxes.len()];
        for (index, participant) in self.participants.iter().enumerate() {
            match participant.group {
                None => lines.push(thing(index)),
                Some(group) if !written[group] => {
                    written[group] = true;
                    let parts: Vec<_> = (0..self.participants.len())
                        .filter(|&i| self.participants[i].group == Some(group))
                        .map(thing)
                        .collect();
                    let title = quoted(&names[self.boxes[group].0.as_str()]);
                    lines.push(format!("{title} {{ {} }}", parts.join(", ")));
                }
                Some(_) => {}
            }
        }
        for (index, note) in &self.notes {
            lines.push(format!("{} {{ note: {} }}", thing(*index), quoted(note)));
        }
        let story = quoted(self.title.as_deref().unwrap_or(name));
        lines.push(String::new());
        lines.push(format!("story {story} {{"));
        for step in &self.steps {
            let link = format!("  {} -> {}", thing(step.from), thing(step.to));
            lines.push(match &step.label {
                Some(label) => format!("{link}: {}", quoted(label)),
                None => link,
            });
        }
        lines.push("}".to_owned());
        lines.push(String::new());
        lines.push(format!("show sequence of {story}"));
        lines.join("\n") + "\n"
    }
}

#[cfg(test)]
mod tests {
    use crate::check::check;
    use crate::diagnostic::LineIndex;
    use crate::mermaid::{blocks, convert};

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

    fn errors(text: &str) -> Vec<String> {
        let found = check(text).into_iter();
        found
            .filter(|d| d.code.starts_with('E'))
            .map(|d| d.message)
            .collect()
    }

    #[test]
    fn every_arrow_is_a_step_and_an_alias_is_the_name() {
        let source = "sequenceDiagram\nparticipant W as Web app\nW->>+A: a\nA-->>-W: b\nW->A: c\nA-->W\nW-)A: e\nA--)W: f\nW->>W: self\n";
        assert_eq!(
            text(source),
            "Web app\nA\n\nstory S {\n  Web app -> A: a\n  A -> Web app: b\n  Web app -> A: c\n  A -> Web app\n  Web app -> A: e\n  A -> Web app: f\n  Web app -> Web app: self\n}\n\nshow sequence of S\n"
        );
        assert_eq!(warnings(source), []);
    }

    #[test]
    fn a_lost_message_is_a_step_with_a_warning() {
        let source = "sequenceDiagram\nA-xB: gone\nB--xA: gone too\n";
        let converted = text(source);
        assert!(converted.contains("  A -> B: gone\n  B -> A: gone too\n"));
        assert!(!converted.contains("-x"), "{converted}");
        assert_eq!(warnings(source), [("W0601", 2), ("W0601", 3)]);
    }

    #[test]
    fn two_participants_with_one_name_are_two_things() {
        let source = "sequenceDiagram\nparticipant A as Web\nparticipant B as Web\nA->>B: hi\n";
        assert!(text(source).starts_with("Web\nWeb B\n"), "{}", text(source));
        assert_eq!(errors(&text(source)), Vec::<String>::new());
    }

    #[test]
    fn keywords_are_read_in_any_case() {
        let source = "sequenceDiagram\nAutonumber\nActivate A\nA->>B: x\nNOTE Right of B: n\nLoop every second\nB->>A: y\nEND\ndeactivate A\n";
        assert_eq!(warnings(source), [("W0603", 6)]);
        assert_eq!(
            text(source),
            "A\nB\nB { note: n }\n\nstory S {\n  A -> B: x\n  B -> A: y\n}\n\nshow sequence of S\n"
        );
    }

    #[test]
    fn a_block_warning_quotes_the_condition() {
        let source = "sequenceDiagram\nalt\nA->>B: x\nelse no\nB->>A: y\nend\ncritical lock\nA->>B: z\noption fails\nB->>A: w\nend\n";
        let converted = convert(source, "S").unwrap();
        let messages: Vec<_> = converted.diagnostics.iter().map(|d| &d.message).collect();
        assert!(messages[0].contains("and no condition."), "{}", messages[0]);
        assert!(
            messages[1].contains("the condition `lock`"),
            "{}",
            messages[1]
        );
        assert_eq!(warnings(source), [("W0603", 2), ("W0603", 7)]);
    }

    #[test]
    fn a_line_the_reader_does_not_know_is_named_and_states_nothing() {
        let source = "sequenceDiagram\nA->>B: x\nA<<->>B: both\nproperties A: {}\naccDescr: from A->B\naccDescr {\n  two\n  lines\n}\nB->>A: y\n";
        assert_eq!(
            warnings(source),
            [("W0600", 3), ("W0600", 4), ("W0600", 5), ("W0600", 6)]
        );
        assert!(text(source).contains("story S {\n  A -> B: x\n  B -> A: y\n}"));
    }

    #[test]
    fn a_box_with_a_colour_or_no_title() {
        let source = "sequenceDiagram\nbox rgb(0, 10, 20) Shop\nparticipant A\nend\nbox Purple\nparticipant B\nend\nbox #fff Back\nparticipant C\nend\nA->>B: x\nB->>C: y\n";
        assert!(
            text(source).starts_with("Shop { A }\nB\n\"#fff Back\" { C }\n"),
            "{}",
            text(source)
        );
    }

    #[test]
    fn a_box_named_like_a_part_keeps_check_quiet() {
        for source in [
            "sequenceDiagram\nbox Client\nparticipant Client\nend\nClient->>API: x\n",
            "sequenceDiagram\nbox Clients\nparticipant Client\nend\nClient->>API: x\n",
        ] {
            let converted = text(source);
            assert_eq!(errors(&converted), Vec::<String>::new(), "{converted}");
            assert_eq!(check(&converted).len(), 0, "{converted}");
        }
    }

    #[test]
    fn a_title_names_the_story_and_gets_quotes_when_it_needs_them() {
        let source = "sequenceDiagram\ntitle: Pay: card, cash\nA->>B: x\n";
        assert!(text(source).ends_with("show sequence of \"Pay: card, cash\"\n"));
        assert_eq!(errors(&text(source)), Vec::<String>::new());
    }

    #[test]
    fn a_comment_and_a_directive_state_nothing() {
        let source = "%%{init: {'theme': 'base'}}%%\nsequenceDiagram\n%% a\n# b\nA->>B: x\n";
        assert_eq!(warnings(source), []);
        assert!(text(source).starts_with("A\nB\n\nstory S {"));
    }

    #[test]
    fn a_story_comes_back_through_mermaid() {
        let source = "Web\nAPI\nDB\n\nstory S {\n  Web -> API: POST /x\n  API -> DB: find\n  DB -> API\n  API -> Web: \"200, ok\"\n}\n\nshow sequence of S\n";
        let written = blocks(source).unwrap();
        let back = convert(&written.blocks[0].text, "S").unwrap();
        assert_eq!(back.diagnostics, []);
        assert_eq!(back.text, source);
    }
}
