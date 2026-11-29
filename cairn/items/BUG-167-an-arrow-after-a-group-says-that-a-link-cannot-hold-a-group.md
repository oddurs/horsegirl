---
id: 167
uid: c3c7aff8-46d1-4c83-afe2-15c7e875810a
title: An arrow after a group says that a link cannot hold a group
type: bug
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p2
risk: low
surface: diagnostics
area: language
effort: s
---

## Problem

`Services { Orders } -> Postgres` and `G{ A, B } -> C` give E0001 "Cannot read `->` here. Write one fact on a line". The message does not say why: a link cannot hold a group. BUG-134 made these lines give E0001 at the arrow instead of a fix that quoted the group into a name.

## Acceptance criteria

- [x] An arrow after a group gives a message that says a link cannot hold a group, and to write the group on its own line.
- [x] A test holds `Services { Orders } -> Postgres` and `G{ A, B } -> C` to that message.

## 2026-11-28

Checked 2026-11-28: the summary of E0001 already says an arrow after a block. The work is a new message on E0001, not a new code.

## 2026-11-29

scripts/task check passed. cargo test -p horsegirl-core: a_group_or_an_open_block test and the braces_before_an_arrow test now assert the message for 'Services { Orders } -> Postgres' and 'G{ A, B } -> C' ('A link cannot hold a group ... on its own line'). mistakes.txt and mistakes.jsonl snapshots show the new message.

## 2026-11-29

Correction to the 2026-11-29 note: a_group_or_an_open_block_is_never_quoted_into_a_name checks the code and the absent fix, not the message. The message test is braces_before_an_arrow_are_characters_only_around_one_word. Review found it lacked 'G{ A, B } -> C'; the case is now in its loop. cargo test -p horsegirl-core --test syntax: 52 passed.
