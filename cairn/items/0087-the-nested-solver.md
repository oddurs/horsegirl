---
id: 87
uid: 42f0d563-2d79-4b1f-b7cf-9a77caa7a778
title: The nested solver
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 31
- 86
created: 2026-11-25
updated: 2026-12-21
closed_at: 2026-12-21
priority: p2
risk: medium
surface: none
effort: m
area: layout
track:
- pictures
---

## Problem

A treemap places things inside their group with an area from a number. That is a fourth kind of layout.

## Proposal

Build the nested solver: each group is a rectangle divided among its parts by a numeric fact.

## Acceptance criteria

- [x] Areas are within 2 percent of the proportions in the data.

## 2026-12-21

Implemented layout::nested as a squarified treemap with overhead-aware fixed-point passes (and frozen-partition fallback for oscillating strip splits). Verified via cargo test -p horsegirl-core --test nested (10 tests including 500 generated trees, deep nesting, extreme 1000:1 ratios, scene overlap check) and full scripts/agent check: all leaf areas stay within 2 percent of weight proportions.
