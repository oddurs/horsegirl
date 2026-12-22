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
updated: 2026-12-22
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

## 2026-12-22

The first version, which repeated the squarify passes, missed the 2 percent bound: a leaf of a five-item tree was 16 times too large. The solver now cuts once and solves the sizes of those cuts with Newton steps. Each leaf is within 0.0001 percent for weights up to 1e12 times apart (measured, not proved), and Layout::error states the worst error. For LENS-88: an exact area can be too thin to read, for example 0.13 by 520 px for a weight of 60 beside 500000, so the lens needs a rule or a diagnostic for that.
