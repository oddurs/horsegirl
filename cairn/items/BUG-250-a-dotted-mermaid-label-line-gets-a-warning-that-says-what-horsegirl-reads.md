---
id: 250
uid: 22cab8fb-5649-483f-8d81-837a7aa2579f
title: A dotted Mermaid label line gets a warning that says what horsegirl reads
type: bug
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-11-30
updated: 2026-12-01
closed_at: 2026-12-01
priority: p1
risk: low
surface: diagnostics
effort: s
area: check
---

## Problem

`A -. ok .-> B` gives no diagnostic. The lexer reads `.->` as a word that ends in `.` and the native arrow `->`, so the line states one link from a thing named `A -. ok .` to `B`, and the picture is wrong with no word. The corpus uses this form in `0044.mmd`, `0129.mmd` and `0225.mmd`. Found in the review of #176 (BUG-246), which stops the safe fix for the same line when it holds an error.

## Proposal

Give the dotted label `-. text .->` the warning that 0142 gives the other Mermaid arrows, with a suggested fix that writes `A -> B: ok`.

## Acceptance criteria

- [x] `A -. ok .-> B` gives the Mermaid arrow warning, and its suggested fix writes `A -> B: ok`.
- [x] `A -. ok .-> B` is in the Mermaid arrow test with the other forms.
- [x] A name that only holds `-.`, such as `x -.y -> B`, gives no warning.

## 2026-12-01

Decision: the dotted label reuses W0112 (kind Dotted), not a new code. The warning spans `-. ok .->`, names the thing the line states (`A -. ok .`), and carries a suggested fix (never safe: it moves text out of a name) that removes `-. ok .` and appends `: ok`. Detection is in the parser (dotted_label), not the lexer: the last name before a native `->` holds the word `-.` alone, a word comes before it, at least one word after it, and the word that touches `->` ends in `.`. A closing run of dots (`..->`) and a dot glued to the label (`ok.->`) also count. A line with a colon label (`A -. ok .-> B: no`) gets the warning with no fix, since a second label leaves no place to move the first. Not covered: glued forms such as `A-.ok.->B` and `A -.ok.-> B`, where `-.` sits inside a word; the safe-fix guard of BUG-246 already marks those lines. The quoted form `TT -. "x" .-> RG` (0129.mmd) and the label with a colon (0225.mmd:26) were already errors and are unchanged.

## 2026-12-01

Evidence: before the fix, a_dotted_or_thick_arrow_gets_a_suggested_fix_that_writes_the_arrow and a_dotted_label_says_what_horsegirl_reads failed with 'no W0112 for "A -. ok .-> B\n": []'. After it, both pass; cargo test -p horsegirl-core: 600 passed, 0 failed; cargo test -p horsegirl: 133 passed; scripts/task lint passes. horsegirl check now gives W0112 on 0044.mmd:35 and 0225.mmd:13-14. No golden file changed.

## 2026-12-01

Review fix: fmt wrote `A -. ok .-> B` as `A -. ok . -> B`, and the warning went away. Decision: widen dotted_label instead of a formatter exception. Why: the name that the line states is the same in both forms, so the reader must warn on both; this also covers a hand-written `. ->` and the glued forms `A -.x.-> B`, and keeps the formatter with one rule for arrows. A formatter exception would leave every hand-spaced form silent. The rule now: in the last name before a native `->`, a word after the first word starts with `-.`, and the last word ends in `.`. Cost: a name such as `x -.y. -> B` now gets a suggested fix, never a safe one. Before: a_formatted_dotted_label_keeps_its_warning failed with 'no W0112 for "A -. ok . -> B\n": []', and the fix test failed on 'A -.x.-> B, C'. After: cargo test -p horsegirl-core 601 passed, 0 failed; lint passes.

## 2026-12-01

Second review fix: the BUG-246 guard (holds_mermaid_label) required the `.` to touch `->`, so `fix` applied a meaning-changing safe fix to `A -. ok . -> B{x}` (quoted the target), `A -.ok. -> B{x}` (same) and `A -. ok . -> B -> C` (split the line). Now the guard and dotted_label share closes_dotted: a native `->`, the last word before it ends in `.`, and a word from the line or name start holds `-.`. dotted_label adds what it needs to cut the label out (all words, a word after the first that starts with `-.`), so `A-.yes.->B` keeps the guard and gets no warning. Before: an_error_on_a_line_with_a_mermaid_label_has_no_safe_fix failed on "A -. ok . -> B{x}\n", and `horsegirl fix` applied 1 safe fix to each of the three lines. After: 0 safe fixes applied to each; cargo test -p horsegirl-core 601 passed, 0 failed; lint passes. Accepted by the owner's coordinator: the wider match has false positives, such as `a -.b. -> c`, which now gets W0112 with a suggested fix and, on an error line, loses its safe fix. Both are the safe side.
