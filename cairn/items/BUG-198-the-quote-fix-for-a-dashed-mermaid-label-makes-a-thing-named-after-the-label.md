---
id: 198
uid: eed305db-1251-4c80-94b9-5d5eb1d7551a
title: The quote fix for a dashed Mermaid label makes a thing named after the label
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-29
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: low
surface: none
effort: s
area: language
related:
- 193
---

### Problem

`dashed_label` in `crates/horsegirl-core/src/syntax/parser.rs` gives no label when the text between `--` and `-->` holds a colon, `@`, a brace or a double quote. The names then stop at that character, and the E0004 error quotes the whole names with a safe fix. The result names a thing after the label:

```
A -- yes: no --> B   ->  "A -- yes: no" -> B
A -- x@y --> B       ->  "A -- x@y" -> B
```

Both results check clean. BUG-193 fixed the comma case with E0011, and these lines take the E0004 path before the Mermaid arrow is read.

### Proposal

When the text that E0004 would quote holds a bare `--` word and a Mermaid arrow follows, write the label after the target in quotes (`A -> B: "yes: no"`) or give E0011 with no fix. Do not give the quote fix.

## Acceptance criteria

- [x] `A -- yes: no --> B` and `A -- x@y --> B` get no safe fix that names a thing holding ` -- `. A test in `crates/horsegirl-core/tests/check.rs` covers both.
- [x] `no_safe_fix_makes_a_thing_named_after_a_pipe_label` still passes.

## 2026-11-29

Ran cargo test -p horsegirl-core --test check: 82 passed, including a_dashed_label_with_a_reserved_character_gets_no_quote_fix and no_safe_fix_makes_a_thing_named_after_a_pipe_label. horsegirl check on A -- x@y --> B now prints E0011 with no fix. scripts/task check ran to the end of the lighthouse step.
