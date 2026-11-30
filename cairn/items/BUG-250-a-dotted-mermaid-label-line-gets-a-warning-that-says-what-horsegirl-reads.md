---
id: 250
uid: 22cab8fb-5649-483f-8d81-837a7aa2579f
title: A dotted Mermaid label line gets a warning that says what horsegirl reads
type: bug
status: backlog
milestone: v0.3
created: 2026-11-30
updated: 2026-11-30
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

- [ ] `A -. ok .-> B` gives the Mermaid arrow warning, and its suggested fix writes `A -> B: ok`.
- [ ] `A -. ok .-> B` is in the Mermaid arrow test with the other forms.
- [ ] A name that only holds `-.`, such as `x -.y -> B`, gives no warning.
