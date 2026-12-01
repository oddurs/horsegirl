---
id: 258
uid: aee72880-2125-460b-bfb2-492c04e3f938
title: What a citation means, and what verify holds it to
type: decision
status: done
milestone: v0.3
created: 2026-12-01
updated: 2026-12-01
closed_at: 2026-12-01
priority: p2
risk: low
surface: language
area: language
effort: s
related:
- 77
---

## Context

Item 77 makes citations do something. The card already states the form in one line: `End a line with  @ path:line  to cite evidence.` The parser of item 23 already reads it as a `Cite` node at the end of a link, a rule or a line of names, and the formatter keeps it. Until item 77 the model dropped it, and no command read it. A diagram written from code then goes stale in silence.

Item 77 must decide what a citation means, so that `verify` can hold it to that meaning, and how a cited link and a guess look.

## Options and tradeoffs

Syntax:

- Keep `@ path:line` as the card states it. No change to the card, the parser or the benchmark prompt.
- Add a range (`path:17-20`) or a symbol (`path#save`). More exact, but each is new syntax on the card, and nothing asks for it yet.

What the cited line must hold:

- Name either end of the link or rule. Lenient: a moved line still passes when it keeps one name. It catches the common case, a line that now holds something else.
- Name both ends. Strict: many real lines name one end only, as in `db.insert(order)` for `Orders -> Postgres`.
- Hold the label. Labels are prose and rarely appear in code.

How a name matches a line:

- Exact text. `Web app` never matches `webApp` or `web_app`, so nearly every citation of a name with a space fails.
- Case and every character that is not a letter or a digit left out of both. `Web app` matches `webApp`, `web_app` and `WEB_APP`. A short name such as `A` matches many lines.

Where a path is read from:

- The repository root: the nearest folder above the file that holds `.git`, or `--root DIR`. Paths read as a person writes them in a pull request.
- The folder of the file. Paths change when the file moves.

A link that is a guess and has a citation (`A -> B ? @ src/a.rs:3`):

- Draw it dashed. The `?` says that nobody confirmed it; the citation says where to look.
- Draw it solid. The citation wins.

## Decision

Decided under the owner's delegation for milestone v0.3:

- The syntax stays `@ path:line`, as the card states it. The card does not change.
- A citation belongs to the link or the rule of its line. A link keeps every distinct citation of its statements (`Link::evidence`, `Rule::evidence`). A citation on a line of names or of facts is kept by the tree and not verified.
- The cited line must name at least one end of the link or rule, as item 77 proposes. Case and every character that is not a letter or a digit are left out of both the name and the line.
- A path is read from the repository root: `--root DIR`, or the nearest folder above the file that holds `.git`, or else the folder of the file. An absolute path, a path with a `..` part and a symbolic link that leads out of the root are never read (`E0701`).
- A guess draws dashed in every lens, with or without a citation. Every other link draws solid. The final `?` is the only mark of doubt.
- `verify` reports with errors (`E0700` to `E0703`), so that a check in CI fails on a stale citation. A suggested fix cites the nearest line that names both ends, when one does. It is never safe, because a line that names both ends can still say something else.

Evidence:

- The language card, the parser and the formatter do not change, so the benchmark prompt does not change. The recorded runs `m1`, `m2`, `m3`, `hand`, `story` and `show-clauses` score the same bytes before and after item 77 (`horsegirl-bench score`): m1 91/91/82 and 71 of 86, m2 95/95/92 and 79 of 86, m3 100/100/98 and 85 of 86.
- The tests in `crates/horsegirl-core/tests/verify.rs` and the `verify` module of `crates/horsegirl/tests/cli.rs` hold each rule above.

Consequences:

- A citation can pass while it is wrong, when the line still names one end. `verify` finds a stale citation, and does not prove a true one.
- A short name matches many lines. This is a known weakness of the lenient rule.
- The MCP server has no `verify` tool. A tool that reads files from the host needs its own decision about the root.

## Revisit when

A real repository shows citations that pass `verify` and are wrong, or agents ask for a range or a symbol in a citation.

## Acceptance criteria

- [x] The choice, its evidence and its consequences are recorded.

## Result

Citations keep the card form @ path:line; verify holds the cited line to naming either end, reads only inside the repository root, and a guess draws dashed even when cited.
