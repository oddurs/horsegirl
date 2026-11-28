---
id: 68
uid: 98495692-f8fd-4ae6-a9cb-243279065c6b
title: The playground on the website
type: feature
status: planned
milestone: v0.2
depends_on:
- 45
- 57
- 58
- 59
- 66
- 67
created: 2026-11-25
updated: 2026-11-28
priority: p0
risk: medium
surface: none
effort: l
area: site
track:
- site
---

## Problem

The concept page has a toy editor. The site needs the real one.

## Proposal

Build the playground page: an editor with highlighting and inline diagnostics, the lens tabs, the theme menu, the check panel and the read-back panel, all on the WebAssembly build. The source lives in the URL hash.

## Acceptance criteria

- [ ] A headless Chrome test in CI types 50 keystrokes into `corpus/horse/0208.horse` and reads `performance.measure` from input to the new SVG. The median is under 16 ms and the maximum under 50 ms.
- [ ] The playground runs the WebAssembly build of 0067. A test asserts that the parser of the concept page is not in the bundle.
- [ ] A test opens `#<encoded source>`, and the editor holds the same source byte for byte.
- [ ] axe reports 0 violations, and a scripted Tab sequence reaches the editor, each lens tab, the theme menu and both panels.
- [ ] Escape and then Tab leave the editor, so the editor is no keyboard trap.
