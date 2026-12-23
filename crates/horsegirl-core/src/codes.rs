//! Every diagnostic code, and what it means.
//!
//! A code is stable: it keeps its meaning in every release, and a code that
//! goes out of use is not given to a new mistake. The catalogue in
//! `docs/diagnostics.md` is made from this list, and a test fails when the
//! source uses a code that the list does not hold.

/// One code and what it means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Code {
    /// `E`, `W` or `N` and four digits.
    pub code: &'static str,
    /// What the code reports, in one sentence.
    pub summary: &'static str,
}

/// Every code, sorted.
pub const CATALOGUE: &[Code] = &[
    Code {
        code: "E0001",
        summary: "A token stands where the line cannot hold it: an arrow after a block, a `@` that is not a citation, or a word after the end of a fact.",
    },
    Code {
        code: "E0002",
        summary: "A `{` never closes.",
    },
    Code {
        code: "E0003",
        summary: "A `}` closes nothing.",
    },
    Code {
        code: "E0004",
        summary: "A name, a value or a label holds a character that only a text in double quotes can hold. The fix adds the quotes. A bare text can hold a double quote, but a text in double quotes cannot. So a text that holds a double quote and also needs quotes gets no fix, and the message says to remove the double quote or the character that needs the quotes.",
    },
    Code {
        code: "E0005",
        summary: "A double quote opens and does not close on its line.",
    },
    Code {
        code: "E0006",
        summary: "A name or a value is missing. At the end of a line, the span is empty.",
    },
    Code {
        code: "E0007",
        summary: "Braces nest deeper than the parser reads.",
    },
    Code {
        code: "E0008",
        summary: "A `show` line is not `show`, a lens and its clauses: `of`, `from` or `by` and a name, `at depth` and a whole number, and `where`, a field, `is` and a value. The clauses come in any order. A word that starts no clause, a clause written twice and a clause with a part missing are each this error.",
    },
    Code {
        code: "E0009",
        summary: "A fact stands outside braces, or a line mixes names and facts.",
    },
    Code {
        code: "E0010",
        summary: "A link has a second arrow, as in `A -> B -> C`. The fix writes each link on its own line with the same indent. It is safe when the line ends at the last name, and suggested when the line ends in a label, a `?` or a citation, which the fix gives to each link.",
    },
    Code {
        code: "E0011",
        summary: "A link is written the Mermaid way with a label, in pipes after the arrow or as in `A -- yes --> B`, and the line cannot move the label after the target: it has a second label, a second target, a comma, a double quote or no target. The line gets no fix, because a fix of the arrow alone would make a thing named after the label.",
    },
    Code {
        code: "E0012",
        summary: "A story stands inside another story or inside the braces of a group. A story holds links only, at the top level, so the inner story is no story and its links are plain links. There is no fix, because the writer must choose where the links belong.",
    },
    Code {
        code: "E0013",
        summary: "Two stories have one name. The message names both lines. There is no fix.",
    },
    Code {
        code: "E0300",
        summary: "A `show` line names a lens that does not exist. The message lists the lenses, and a lens one edit from a known lens gets a safe fix. A line with such a lens and `of`, `from` or `by` is a `show` line, so the lens is named first even when the argument is also wrong.",
    },
    Code {
        code: "E0301",
        summary: "A `show` line picks a lens that needs facts the file does not state, such as `show flow` or `show matrix` in a file with no link, or `show sequence`, `show lanes` or `show storyline` in a file with no story or of a story with no step, or `show weight` in a file where nothing states the number. The message names the missing facts.",
    },
    Code {
        code: "E0302",
        summary: "A `show` line names a lens of the language card that this version does not draw, so `draw` gives no picture. The message names the lenses this version draws. `draw --to text` gives it for `show sequence`, `show lanes`, `show matrix`, `show rings`, `show seams` and `show storyline` too, because they draw in pixels only.",
    },
    Code {
        code: "E0303",
        summary: "A `show` line of a lens that draws a story names no story: the name after `of` is not the name of a story of the file. The message lists the stories the file has. There is no fix, because the writer must choose the story. A line with no `of` in a file with a story gets the code too, because a picture draws one story. Its fix adds `of` and the first story: safe when the file has one story, suggested when it has more.",
    },
    Code {
        code: "E0304",
        summary: "A `where` clause on a `show` line selects nothing: no thing states a fact with its field, or no thing states its value for that field. The message lists the fields of the file, or the values of that field. A clause on a `show` line of a story lens gets the code too when it keeps no step of the story, because a step is drawn only when the clause keeps both of its things.",
    },
    Code {
        code: "E0305",
        summary: "A `show` line has `at depth 0`, which draws no level. The depth counts the levels of things that a picture draws, from 1. The suggested fix writes 1.",
    },
    Code {
        code: "E0306",
        summary: "`draw --to text` gives a picture wider than its width limit: 100 columns, or the number after `--width`. A cut picture would draw a link to nowhere, so `draw` gives no picture. The message names the width and the limit. Give a larger limit, draw the picture as SVG, or draw a part of it with `at depth` or `where`.",
    },
    Code {
        code: "E0307",
        summary: "A `show rings` line has no thing at its centre: the line names none after `from`, the name is no thing of the file, or the `where` clause leaves that thing out. The message names the closest thing of the picture, within two edits, and the fix writes it; a name further from every thing gets the list of things and no fix. A line with no `from` gets a fix that adds `from` and the thing with the most links. Each fix is only suggested, because the writer must choose the centre.",
    },
    Code {
        code: "E0308",
        summary: "The braces of a `show` line bind a channel that this version cannot draw: a channel other than `thickness`, `thickness` on a lens other than `flow`, or one channel twice. The message names the channel and says what to write.",
    },
    Code {
        code: "E0309",
        summary: "A `show seams` line whose drawn things state fewer than two values of its key: the key after `by`, or `owner` when the line has none. A thing with no value goes in the box `no owner`, which does not count. A part with no `owner` of its own takes the `owner` of its group, and no other fact passes to a part. A group is drawn only when it has a link of its own, so the value of a group with no link does not count either. The message names the drawn things with no value and shows a fact to add, with a value that the file states when it has one. A word after `of`, `from` or `by` that is a value of a key gets a suggested fix that writes `by` and that key; a word that is a thing gets one that writes `rings from` the thing; a key within two edits of a key of the file gets one that writes that key. A line with no `by` in a file with one key and no `owner` gets one that adds `by` and that key. A `where` clause that leaves fewer than two values, where the file has two, is the span of the error. Every fix is only suggested, because only the writer knows who owns what.",
    },
    Code {
        code: "E0412",
        summary: "A name is written once and is one edit from a name written more often, so it is likely a typo that makes a new thing. The suggested fix writes the other name. It is never safe, because two names one edit apart, such as `APP` and `API`, are often two things, and only the writer knows. When more than one such name is one edit away, the message names each and there is no fix. Two names are not a typo when they differ only in a final word that is a number, one letter or a version such as `v2` (`Service A` and `Service B`, `Billing v1` and `Billing v2`), when the one edit changes, adds, removes or swaps digits anywhere in the name, in any script (`Block0` and `Block2`, `BB0_state` and `BB2_state`, `Block12` and `Block21`), or when both are shorter than three characters.",
    },
    Code {
        code: "E0420",
        summary: "A name in braces is not placed in their group: the thing is in another group already, the group is the thing or inside it, or the braces follow several names. A thing is in one group. The suggested fix removes the name when the line names other things and says nothing else. It is never safe, because only the writer knows whether the two mentions mean one thing.",
    },
    Code {
        code: "E0500",
        summary: "A link breaks a `-x` rule in the same direction.",
    },
    Code {
        code: "E0600",
        summary: "`convert` was given a file that is no Mermaid flowchart and no sequence diagram: its first line is not `flowchart`, `graph` or `sequenceDiagram`. The message names the kind of diagram and lists what `convert` reads. Nothing is written.",
    },
    Code {
        code: "E0601",
        summary: "`draw --to mermaid` was given a `show` line that has no Mermaid form: a lens other than `flow` and `sequence`, or a `sequence` that names no story of the file. The message says what to write. Nothing is written.",
    },
    Code {
        code: "E0700",
        summary: "`verify` cannot read the file that a citation names: no file is there, permission is denied, it is not a regular file (a folder, a FIFO or a device), or it is larger than 8 MiB. The message names the old path and the reason, in the same words on every machine.",
    },
    Code {
        code: "E0701",
        summary: "A citation names a path outside the repository root: an absolute path, a path with a `..` part, or a symbolic link that leads out, whether or not its target exists. `verify` does not read it.",
    },
    Code {
        code: "E0702",
        summary: "A citation names a line past the end of its file, or line 0. A suggested fix cites the nearest line that names both ends of the link, when one does.",
    },
    Code {
        code: "E0703",
        summary: "The line that a citation names names neither end of its link or rule, so the evidence may be stale. Case and every character that is not a letter or a digit are ignored, so `webApp` names `Web app`. A suggested fix cites the nearest line that names both ends, when one does.",
    },
    Code {
        code: "E0800",
        summary: "A `load` line names a table that cannot be read: no file is there, permission is denied, it is not a regular file, or it is larger than 8 MiB. The MCP server and the WebAssembly package read no file, so there each `load` line is this error. The message names the path and the reason.",
    },
    Code {
        code: "E0801",
        summary: "A `load` line names a path outside the repository root: an absolute path, a path with a `..` part, or a symbolic link that leads out. The table is not read.",
    },
    Code {
        code: "E0802",
        summary: "A `load` line names a file that is not a CSV table: its name does not end in `.csv`, its lines end in a carriage return alone, it has no header row, its header has one column, an empty header or one header twice, a row has more cells than the header, or a double quote does not close on its line.",
    },
    Code {
        code: "N0101",
        summary: "A line is written the way Mermaid writes it: `-->`, quotes that a name does not need, a space before the colon of a label, or a `;` at the end, or a first line `graph` or `flowchart` with an optional direction. The fix writes the canonical form, or removes the header line.",
    },
    Code {
        code: "N0200",
        summary: "A link or a rule ends in `?` in every statement, so it is a guess.",
    },
    Code {
        code: "N0300",
        summary: "A picture would draw more boxes than the budget of its lens, 60, where a thing and a group are one box each. It folds the open group with the most things inside into one box until the picture fits, and only a group that holds no open group folds, and a link to a thing inside ends at the box. The note names each folded group and each open group with the things inside it.",
    },
    Code {
        code: "N0301",
        summary: "A `show lanes` picture is wider than 2400 px, the width budget of a lanes picture, because each step of its story adds a box to the right. The note names the story and its width, and says to split the story: it names the last step of the longest start of the story that fits in one picture.",
    },
    Code {
        code: "N0302",
        summary: "A box of a `show weight` picture is too small to hold its name, because each area is in proportion to its number. The note names each such thing.",
    },
    Code {
        code: "N0900",
        summary: "An earlier picture gave no places, or not all of them, so `draw`, `describe` or `diff` lays the picture out without them, or the lens keeps no places. The note names the picture and the reason.",
    },
    Code {
        code: "W0010",
        summary: "No longer given. Before v0.2 it said that a story was parsed and its links were not ordered. A story now keeps its links in order.",
    },
    Code {
        code: "W0012",
        summary: "A line in a story is not a link: a fact, a rule, a name or a `show` line, as in `A { owner: X }` or `A: note`. It is no step. A fact on a thing stays a fact, and a bare `key: value` states nothing. The message says to move the line outside the story.",
    },
    Code {
        code: "W0107",
        summary: "A thing has no link and no rule, so it stands alone in every picture. A link or a rule that names its group, at any depth, counts as its own. A link from a group to itself or to a part of it does not count, because `W0110` reports it and the picture leaves it out. A group needs no link of its own. In a file with a `show seams` line, the message adds that the seams picture counts the thing in its box with no seam.",
    },
    Code {
        code: "W0108",
        summary: "A name that ends in `/` is followed by braces that hold one bare name, as in `GET /users/{id}`. The parser reads a group, and the writer likely meant one name. The suggested fix writes the whole text in double quotes.",
    },
    Code {
        code: "W0109",
        summary: "A label holds an arrow, a name and a colon, as in `A -> B: pay -> C: ship`. The parser reads one link with a long label, and the writer likely meant two links. The suggested fix writes the second link on its own line. A label with an arrow and no colon after it, and a label in double quotes, give no warning.",
    },
    Code {
        code: "W0110",
        summary: "A link joins a group to itself or to a thing inside it, at any depth. A picture draws a group as a box around its parts, so the flow lens leaves the link out. A link between a group and a thing outside it is drawn, and meets the border of the group box. The sequence, the lanes, the matrix, the rings and the storyline lens draw a group like any other thing and draw the link, so a file whose `show` lines all pick `sequence`, `lanes`, `matrix`, `rings` or `storyline` gets no warning for a link that its pictures draw. The seams lens draws such a link when the group and the part state different owners themselves.",
    },
    Code {
        code: "W0111",
        summary: "A bare name ends the line and ends in `?` with no space, as in `A -> Archive?`. Only a `?` on its own marks a guess, so the line states a firm link to a thing named `Archive?`. The fix adds the space and makes the link a guess. It is only suggested, because it changes the meaning of the line, so `fix` leaves the line as it is. A name that must end in `?` is written in double quotes, as in `\"Archive?\"`. When the file writes the same name with its `?` where the `?` cannot be a guess, as in `Archive? -> Store` or `\"Archive?\"`, the name is a name and there is no warning.",
    },
    Code {
        code: "W0112",
        summary: "A line uses a Mermaid arrow that horsegirl has no form for: `<->` and `<-->` (an arrowhead at both ends), `-.->` (dotted), `==>` (thick), `---` (no arrowhead), `--x` (a cross), `--o` (a circle) and `~~~` (invisible). The line is read as a link from the names before the arrow to the names after it, with no rule. The message says what to write. Mermaid's dotted arrow with a label, `A -. yes .-> B`, reads as a link from a thing named `A -. yes .`, so it gets the warning too. The suggested fix writes two links for `<->` and `<-->`, `->` for `-.->` and `==>`, and `A -> B: yes` for the dotted label. A line with no arrowhead has no form, so it has no fix: the direction of the link is a guess.",
    },
    Code {
        code: "W0221",
        summary: "A thing in the story of a `show lanes` picture states no `owner`, so the picture puts it in the lane `no owner`. The warning lists each such thing once, at the `show` line. Add the fact in braces. The example copies an owner that the file states. When a thing states the owner `no owner`, the lane of the things with no owner is `no owner stated`.",
    },
    Code {
        code: "W0310",
        summary: "A thing of a `show weight` picture states no number for the area, or a text, or 0, or more than 1000000000000000, so the picture leaves it out. The warning names each such thing.",
    },
    Code {
        code: "W0311",
        summary: "The numbers of a `show weight` picture lie so far apart that an area is wrong by more than 2 percent.",
    },
    Code {
        code: "W0600",
        summary: "`convert` does not understand a line of a Mermaid flowchart or sequence diagram, so it leaves out the facts of that line. The message quotes the line.",
    },
    Code {
        code: "W0601",
        summary: "A Mermaid arrow states something that a horsegirl link cannot. `convert` writes `---` (no arrowhead), `--x` (a cross) and `--o` (a circle) as `->` from the names before it to the names after it, so the direction is a guess, and never as a `-x` rule. It writes no link for `~~~` (invisible). `<-->`, `-.->` and `==>` convert with no warning: two links, and a plain link. In a sequence diagram, a lost message (`-x` or `--x`) becomes a step with `->`, never a `-x` rule.",
    },
    Code {
        code: "W0602",
        summary: "`draw --to mermaid` leaves out a construct that Mermaid has no form for: a `-x` rule, a fact, a citation, or an `at depth` or `where` clause of a `show` line. The warning names the line. The horsegirl file keeps the construct.",
    },
    Code {
        code: "W0603",
        summary: "A Mermaid sequence diagram has a block that a story cannot hold: `alt`, `opt`, `loop`, `par`, `critical` or `break`. `convert` keeps the messages inside the block as steps, in the order of the file, and drops the block, its condition and its branches. The warning names the line of the opening word and quotes the condition.",
    },
    Code {
        code: "W0800",
        summary: "Rows of a loaded table name no thing, or no link, of the file, or have an empty first cell, so their facts go nowhere. One warning for each table counts the rows and names the first three, with the line and the name.",
    },
    Code {
        code: "W0801",
        summary: "A `show flow` line binds `thickness` to a field that is no number on some link, or that no link states as a number. Each such link draws 1 px wide. The message names the links and their values.",
    },
    Code {
        code: "W0802",
        summary: "A bare name starts with `load` and a path, as in `load a.csv, b.csv`, `load x.csv extra`, `load x.csv { ... }` or `G { load x.csv }`. It names a thing, and no table is read: a `load` line is `load` and one path, alone on a top-level line. A name in double quotes gives no warning.",
    },
    Code {
        code: "W0803",
        summary: "A loaded table holds bytes that are not UTF-8. Each reads as U+FFFD, so a name that holds one matches no thing.",
    },
    Code {
        code: "W0804",
        summary: "Rows of a loaded table name a thing or a link that an earlier row names. The earlier row wins. One warning for each table counts the rows and names the first three lines.",
    },
];

/// The catalogue as a Markdown table, as `docs/diagnostics.md` holds it.
#[must_use]
pub fn catalogue_markdown() -> String {
    let rows = CATALOGUE.iter().map(|entry| {
        let severity = crate::diagnostic::Severity::of(entry.code)
            .map_or("unknown", crate::diagnostic::Severity::word);
        format!("| `{}` | {severity} | {} |\n", entry.code, entry.summary)
    });
    let header = "| Code | Severity | Meaning |\n| --- | --- | --- |\n".to_owned();
    std::iter::once(header).chain(rows).collect()
}
