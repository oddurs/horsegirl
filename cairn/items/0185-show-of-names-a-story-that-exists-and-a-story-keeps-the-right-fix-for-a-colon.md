---
id: 185
uid: db760ee5-8dba-4ec5-8c6b-0cb5a242c5c4
title: show of names a story that exists, and a story keeps the right fix for a colon
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 55
created: 2026-11-28
updated: 2026-11-29
closed_at: 2026-11-29
priority: p0
risk: low
surface: diagnostics
effort: s
area: model
---

## Problem

`show sequence of nothing` gives no diagnostic today. `Show.arg` keeps the name and nothing resolves it (`model.rs:114-121`). Inside a story, `Sensors: wind -> Hub` gets the safe E0004 fix `Sensors: "wind -> Hub"`, which makes a fact. In a story the author meant a link, so the fix there must be `"Sensors: wind" -> Hub` (note on 0055, from the review of item 23).

## Proposal

Resolve the name after `of` against the stories of the model. A name that is no story is E0303, which is free, and the message lists the stories the file has. Inside a story block, the E0004 fix quotes the left side of the link.

## Acceptance criteria

- [x] `show sequence of nothing` in a file with the story `checkout` gives E0303, and the message names `checkout`. A test in `crates/horsegirl-core/tests/check.rs` holds this.
- [x] Inside a story, the fix for `Sensors: wind -> Hub` is `"Sensors: wind" -> Hub`, and outside a story it stays `Sensors: "wind -> Hub"`. A test holds both.
- [x] `docs/diagnostics.md` lists E0303.

## 2026-11-29

scripts/task check passed (exit 0). New tests in crates/horsegirl-core/tests/check.rs: show_of_a_name_that_is_no_story_lists_the_stories, the_fix_for_a_colon_in_a_story_quotes_the_left_side_of_the_link. E0303 is in codes.rs and the generated catalogue in docs/diagnostics.md.

## 2026-11-29

Fix round 1: scripts/task check exit 0 after rebase on 1b43ce0; check.rs tests 85 passed incl. two new story-fix inputs and the no-story E0303 test.
