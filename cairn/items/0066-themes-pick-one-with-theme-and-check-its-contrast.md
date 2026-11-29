---
id: 66
uid: 24181aa5-2e29-47f7-ac51-d1119752bdbc
title: 'Themes: pick one with --theme and check its contrast'
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 35
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: medium
surface: theme
effort: m
area: render
track:
- pictures
related:
- 192
---

## Problem

A team needs its own accent and font without painting single boxes.

## Proposal

Add `--theme plain|rosette|blueprint|ink` to `draw`, and `horsegirl theme check <theme>`. Move the contrast code from `tests/theme.rs:25` into `theme.rs`. A theme changes colours only, so the scene stays the same. Theme blocks in a file are new syntax, and ADR-192 (in `later`) decides whether they exist.

## Acceptance criteria

- [x] For each corpus diagram, the scene JSON is byte-identical under each theme.
- [x] `horsegirl theme check` on a theme with ink `#777777` on paper `#FFFFFF` exits 1 and prints `4.48:1`.
- [x] Each pair of colour slots of each shipped theme stays apart under simulated deuteranopia, protanopia and tritanopia, by a CIEDE2000 threshold that this item states and a test holds.

## 2026-11-29

Criterion 1: cargo test -p horsegirl --test themes printed 'test result: ok. 2 passed'. each_corpus_diagram_has_one_scene_under_every_theme draws the 239 files of corpus/horse and examples/checkout.horse through flow, and for each of plain, rosette, blueprint and ink asserts the scene JSON is byte-identical and the SVG outside its style element is byte-identical to plain. The scene takes no theme as input, so the SVG comparison is the part that can fail. cli.rs draw::a_theme_changes_the_style_and_no_shape holds the same through the binary.

## 2026-11-29

Criterion 2: grey.json is {"ink": ["#777777", "#E6E8EB"]}. horsegirl theme check grey.json exited 1 and printed first 'grey.json: light: ink #777777 on paper #FFFFFF is 4.48:1. Text needs 4.5:1. Make ink and paper further apart in lightness.', then the four tinted fills, then 'grey.json: 36 measures, 5 failed'. cli.rs theme::grey_ink_on_white_paper_fails_at_4_48_to_1 holds it.

## 2026-11-29

Criterion 3: the threshold is CIEDE2000 10 (theme::SLOT_DISTANCE): two owner slots are apart when their fills or their strokes differ by 10, under typical vision and Machado (2009) deuteranopia, protanopia and tritanopia at severity 1, in light and dark. cargo test -p horsegirl-core --test theme each_pair_of_owner_slots_stays_apart_under_each_colour_vision passed, and horsegirl theme check printed '36 measures, 0 failed' for plain, rosette, blueprint and ink. Least distance (light/dark): plain 12.39/11.23, rosette 14.84/15.38, blueprint 16.39/24.33, ink 19.89/17.26. CIEDE2000 is checked against five pairs of the Sharma, Wu and Dalal test data to 1e-4.

## 2026-11-29

Theme values: rosette has no s2/s3 on the concept page; with plain's green s2 it measured 6.34 under deuteranopia (dark), so s2 is #1971C2/#74C0FC and s3 #8A5A00/#E3A75C. Blueprint's light accent #D9480F gave white text 4.30:1, so it is #C2410C. Looked at each theme drawn from examples/checkout.horse in light and dark with webshot. Found that two pictures inline on one page share the marker id hg-head; filed BUG-200. Filed 0201 for a theme on the MCP draw tool.

## 2026-11-29

Fix round 1: blueprint and ink now use theme::FONT, because svg.rs holds each label to its Arial width with textLength and a monospace face was drawn compressed. New test every_shipped_theme_draws_in_the_face_the_core_measures failed on the previous commit (blueprint: JetBrains Mono) and passes now. webshot of checkout in blueprint shows labels at natural width. scripts/task check exited 0. Follow-up 0205 measures labels in the theme face.
