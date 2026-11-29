---
id: 177
uid: 72e6d327-6f19-480f-a070-38d44b498f39
title: The SVG of a wide labelled fan grows with the square of the fan
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 180
created: 2026-11-26
updated: 2026-11-29
closed_at: 2026-11-29
priority: p2
risk: low
surface: svg
area: render
related:
- 170
effort: s
---

## Problem

Links from one thing share the line that leaves it. When a label sits on that shared line, the SVG backend stops the line of every link that runs along it at the label (BUG-170). Each link path is drawn whole, so in a fan every link carries a cut for each label on the shared line. A fan of 400 labelled links out of one thing and 400 into another draws 2.2 MB of SVG, against 0.3 MB when only the own label cuts a line. Writing that SVG takes about 50 ms of the 0.3 s draw.

## Proposal

Draw a part that two links share once, or cut a link only at the labels on the parts that no earlier link has drawn. Keep each link path in the SVG whole enough that a reader can select one link.

## Acceptance criteria

- [x] The SVG of a fan of 400 labelled links out of one thing and 400 into another is at most twice the size of the same fan with no label on a shared line.
- [x] No link line is drawn across the text of a link label, by the test of tests/svg.rs.

- [x] The labelled fan of 400 in and 400 out is at most 400,000 bytes. A test in `crates/horsegirl-core/tests/svg.rs` holds that number. On 2026-11-28 it was 2,165,504 bytes, and 168,556 with no labels.

## 2026-11-26

Triage: v0.2 at p2: the playground redraws the SVG on every key press.

## 2026-11-29

Measured on the branch (BUG-180 merged): fan of 400 out of hub and 400 into sink, release build: labelled 363,408 bytes, no labels 247,686 (ratio 1.47). No backend change needed. Added test the_svg_of_a_wide_labelled_fan_stays_small in tests/svg.rs (passes; svg tests 20 passed). no_link_line_is_drawn_across_the_text_of_a_link_label passes. scripts/task check exit 0.

## 2026-11-29

Round 1 review: the test now holds the item's fan (hub -> t<i>, t<i> -> sink) at picture::STYLE (14 px); it passes. At 12 px the backend still cuts every link at every label; filed as BUG-218.
