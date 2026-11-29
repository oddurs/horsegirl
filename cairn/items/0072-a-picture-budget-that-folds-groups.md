---
id: 72
uid: 058f364e-5029-460a-9420-ca3259c6425b
title: A picture budget that folds groups
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 36
- 190
created: 2026-11-25
updated: 2026-11-29
closed_at: 2026-11-29
priority: p1
risk: medium
surface: language
effort: m
area: lens
track:
- pictures
---

## Problem

Agents write too much, and a picture with sixty boxes helps nobody.

## Proposal

Give each lens a budget of things. Over the budget, fold groups into single boxes, largest first, and emit note N0300 that lists what was folded and how to draw one group alone. `show flow at depth 1` folds on request.

`show flow at depth 1` gives E0008 today. ADR-190 decides the grammar. No project setting exists, so the budget is a constant that this item states, 60 boxes unless the pull request argues for another.

## Acceptance criteria

- [x] A file of 61 things in four groups draws at most 60 boxes, and N0300 names the four groups.
- [x] `show flow at depth 1` draws each top-level group as one box.
- [x] The budget constant and the depth clause are in `docs/reference.md`.

- [x] `crates/horsegirl-core/src/spec.txt` holds the show line that ADR-190 gives, unless 0073 added it first.

## 2026-11-29

Criterion 1: cargo test -p horsegirl-core --test lens a_picture_over_the_budget_folds_the_largest_group ... ok. The file has 61 things: four groups (Orders, Payments, Shipping 14 parts each, Stock 15). The picture draws 46 boxes (3 open groups, 43 things), no collision. N0300 says 'would draw 61 boxes, and it draws at most 60', folds 'Stock (15 things)' and keeps open Orders, Payments and Shipping, so it names the four groups. Choice: the budget folds largest first only until the picture fits, as the Proposal says, so here one group folds; the note names the open groups too. horsegirl draw of the same file in the scratch folder gave 43 things, 3 groups; the picture was read with webshot.

## 2026-11-29

Criterion 2: lens test at_depth_1_draws_each_top_level_group_as_one_box ... ok (no group shape, Services is one box, two links into it merge to 'create, pay', the inner link is gone; at depth 2 folds Core only). CLI test at_depth_1_draws_each_top_level_group_as_one_box ... ok: draw of 'show flow at depth 1' prints <desc>3 things, 0 groups and 2 links.</desc>. webshot of the four-group file at depth 1 showed four boxes in a row.

## 2026-11-29

Criterion 3: docs/reference.md 'The show line' now gives the three clauses, at depth, and a section 'The budget' that states 60 boxes and lens::BUDGET. golden test the_reference_names_every_diagnostic_code ... ok with E0305 and N0300 rows.

## 2026-11-29

Criterion 4: spec.txt line 9 is 'show L of S at depth N where F is V: any clause, any order.' (ADR-190). The card has 163 words; the_card_fits_in_a_prompt passes. 0073 has not added it.

## 2026-11-29

Benchmark (as for 0055): cargo run --release -p horsegirl-bench -- run --name show-clauses --command <adapter> bench/runs/show-clauses printed 97 valid on the first try, 97 after one fix, 97 with every expected fact. The last recorded run (v0.1) was 99, 100, 95; the run of main adfaa7f in 0055 was 98, 99, 97. The three failures (072, 096, 098) all write a rule as '-x A -> B' (E0006), the form that 0202 covers; no reply hits E0008 or E0305, and 21 replies with a show line are all valid. Every-fact score is higher; the validity scores are lower by the -x form, not the show line.

## 2026-11-29

scripts/task check passed (exit 0) after the lens table kept its five columns: a Budget column made docs/lenses 461px wide at 390px and failed check-a11y, so the budget is stated in prose. Follow-up filed: 0210 (a show line draws one folded group alone). where is read into Show::select and filters nothing until 0073.

## 2026-11-29

Review round 1: the budget now folds only open groups that hold no open group. lens test the_budget_folds_inner_groups_before_the_group_around_them ... ok: Outer { In0..In6 } with 10 things each would draw 78 boxes; it folds In0 and In1 and draws 58 (before the fix it folded Outer into one box). an_outer_group_folds_after_its_inner_groups ... ok. A where clause gives W0300 (syntax test a_where_clause_warns_that_it_selects_nothing ... ok); horsegirl check of 'show flow where owner is Nobody' prints warning[W0300] and 0 errors, 1 warning, 0 notes. N0300 offers 'show L at depth 1' only with more than one top-level thing. scripts/task check exit 0.
