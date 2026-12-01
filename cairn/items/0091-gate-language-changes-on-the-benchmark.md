---
id: 91
uid: 4fd7596f-8c47-4639-8817-e92f6c71c6ac
title: Gate language changes on the benchmark
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 41
created: 2026-11-25
updated: 2026-12-01
closed_at: 2026-12-01
priority: p1
risk: medium
surface: none
effort: m
area: bench
track:
- language
- workflow
---

## Problem

A change to the syntax can make models worse at writing it, and nobody would notice.

## Proposal

Run the benchmark in CI on every pull request whose item has `surface: language`, against recorded model outputs and a nightly live run. A drop in the score fails the check.

## Acceptance criteria

- [x] A pull request that removes a forgiving-reader rule fails the gate.
- [x] The gate's threshold and the last three scores are in the report.

## 2026-12-01

Decision: the gate runs in scripts/task test on every pull request, not only on an item with surface: language. Scoring the recorded replies needs no network and takes under a second per run, and a gate keyed on the surface field would let a mislabelled item skip it.

## 2026-12-01

Decision: the recorded gate has a tolerance of 0. A recorded reply does not change and the scorer is deterministic, so any drop is a real change. The live gate (scripts/bench-live, nightly bench workflow) uses a tolerance of 5 tasks, because a live model does not give the same reply twice. 5 is a first guess; tune it after real nightly runs. The gate holds the four task scores, not the seed and control counts: those replies were written against an older read-back, so they say little about a change to the language.

## 2026-12-01

Finding: m1, m2 and m3 use almost no Mermaid habits (only 2 replies of m1 hit N0101, for quotes), so removing a forgiving-reader rule left their scores unchanged. bench/runs/habits holds 8 hand-written replies, one per habit (-->, ;, header graph/flowchart, unneeded quotes, space before colon, pipe label, dash label). Removing the ; rule, the header rule, the --> rule or the space-before-colon rule each failed the gate locally; the m runs did not move in any of the four.

## 2026-12-01

Finding: bench/gate.tsv starts with three real rows per run, scored with the code of 514aab8, 1673bb2 and v0.2.0 (each built from git archive with its own target dir; a shared target dir gave stale builds because the archive mtimes are old). 1673bb2 (#172) made the label-move fix a suggestion, and the habits run lost 2 facts and 2 intents. The gate would have stopped that change and asked for a decision.

## 2026-12-01

Open: the nightly live run is built and tested offline only (tests/bench-live.sh replays recorded replies through the command adapter). No repository secret HORSEGIRL_BENCH_M1..M3 exists, so the nightly job fails until one is set or the workflow is disabled. That is deliberate: a nightly that passes with no model would be a silent gap.

## 2026-12-01

Evidence for 1: with the ; rule removed (parser.rs: if false && self.next() == Some(TokenKind::Semi)), the bench_gate step of scripts/task exited 1 and stopped the script; the report said 'habits: Valid on the first try is 7, below the threshold of 8'. The header, --> and space-before-colon removals also exited 1. Watched locally through the same step CI runs, not on a real pull request.

## 2026-12-01

Evidence for 2: cargo run -p horsegirl-bench -- gate prints, for each run, a table with the columns 514aab8, 1673bb2, v0.2.0 (the last three scores on record), Threshold, Now and Gate. In CI the same report goes to the job summary. Tests: the_gate_report_shows_the_threshold_and_the_last_three_scores, tests/bench-live.sh.

## 2026-12-01

Reversal by the lead (52cd9a2): the nightly bench job now skips with a ::notice and a summary line when no model secret is set, and passes. My earlier note chose a red run; the lead reversed it because a red run every night teaches people to ignore the job, and then the job hides a real drop. scripts/bench-live itself still fails when no command is set, so a person who runs it sees the gap.

## 2026-12-01

Scope of criterion 1, as built: the recorded gate catches a pull request that removes a rule of the reader, or changes check, fix or a task, because the recorded replies then score differently. It does not catch a change to the card (spec.txt) that makes models write worse: the recorded replies were written from an older card and do not change. Only the nightly live run shows that drop, after the merge. Rules covered, each tried by disabling it once and watching the gate fail: --> arrow, ; at line end, space before the colon, graph/flowchart header, pipe label, dash label, and the W0112 foreign arrows (==>, -.->, ---, --x, --o, ~~~, <->, <-->). Not covered: the N0101 note on unneeded quotes, because the quotes are valid without it and no score changes.

## 2026-12-01

Review fixes: recorded scores are an equality gate (a rise fails until a row keeps it; the live gate with a tolerance still lets a rise pass). bench/gate.tsv is held to its history at BENCH_BASE (CI: HEAD^1 with fetch-depth 2) or the merge base with origin/main: it only gains lines at the end, and a lower row names a decision item id in a seventh field. Every directory in bench/runs needs rows; hand, show-clauses and story now have rows scored at 514aab8, 1673bb2 and v0.2.0 (unchanged at all three). The check does not prove that the decision is about this drop; a reviewer must read it.

## 2026-12-01

Second review fixes: a lower row in bench/gate.tsv must name a decision item that is done and that the change adds or changes (bench_gate passes the items from git diff --name-only --diff-filter=AMR against the base). bench_gate fails when a recorded reply in bench/runs is changed, removed or renamed against the base (report.* files are excluded: they are output, and a bless rewrites hand/report.md). With no merge base it now fails with a message. Choice on the header: it stays under the append-only rule, and the header comment says it can never change; a second rule for a header would be one more thing to get wrong. Limit: the check proves that a done decision is touched in the same change, not that the decision is about this drop; a reviewer still reads it.

## 2026-12-01

Third review fixes: bench_gate refuses every status but an addition in bench/runs (--diff-filter=a), so a reply replaced by a symlink (T) fails. It also refuses a reply added to a run that exists at the base, committed or untracked, because totals are per run and a new passing reply could make up for a lost one; new replies go into a new run with its own rows. Known limit for the PR body: a whitespace edit to any done decision still makes it count as touched and accepts a drop, but that edit is in the diff for a reviewer to see.

## 2026-12-01

Bootstrap rule: when the base holds no row of bench/gate.tsv (the change that first adds it), the history check accepts the rows as they stand; only the scores of the checkout are held to the last rows. Without it, the 1673bb2 habits drop failed the full check after the rebase, because the merge base has no gate.tsv. The rule does not depend on ADR-253. Watched: bench_gate with BENCH_BASE=$(git merge-base HEAD origin/main) exits 0.
