---
id: 252
uid: bf8e2c3d-2da7-49b2-aeda-b79e0fe34bf5
title: A keystroke in the playground redraws within one frame on a CI runner
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
created: 2026-11-30
updated: 2026-12-01
closed_at: 2026-12-01
priority: p1
risk: low
surface: none
effort: m
area: site
---

## Problem

0068 set the goal that each keystroke redraws in 16 ms, one frame. The number came from the core alone under Node: 3.3 ms for `corpus/horse/0208.horse`. The page measures more: the input event, check, draw, describe, highlighting and the SVG swap. On a desktop the page measures a median of 12.7 ms. On CI runners the same code measured medians of 13.2 to 19.2 ms. So the CI gate holds 25 ms (BUG-251), and the one-frame goal is not met on a runner.

## Proposal

Profile one keystroke in headless Chrome on a CI runner, and cut the work that does not need to run on every keystroke. For example, describe only when the read-back panel is open, or reuse the check result for the highlighting. Then lower the strict budget in `site/scripts/check-playground.mjs` to 16 ms.

## Acceptance criteria

- [x] The pull request gives a profile of one keystroke on a CI runner, with the time of each step.
- [x] The strict budget in `site/scripts/check-playground.mjs` is 16 ms for the median, and the `check` job passes on three runs in a row.

## 2026-12-01

Profile of one keystroke into corpus/horse/0208.horse (2026-12-01, this machine: 10 cores, load average 11 to 30, so CPU time is the reliable number; no CI runner was profiled). (1) Page, wall time per keystroke, medians of 150 keystrokes at load 12, from performance marks added for the profile only: input to onChange 0.2 ms; draw() in WebAssembly with its JSON answer 12.9 to 13.5 ms at opt-level=z; React work and the SVG swap after draw() 1.5 to 1.7 ms (innerHTML of the 42 KB, 340-element SVG alone 0.7 ms); the measure playground:draw 14.7 to 15.6 ms. After the measure: the browser lays out the page once inside the editing command (about 3 ms forced style and layout) and the frame takes a further 3.3 to 4 ms of style, layout and paint; the measure does not count these. Describe already waits 150 ms for a pause, so it costs a keystroke nothing. (2) Core, CPU time per drawing, native, opt-level 3 / z: check 0.6-0.9 / 2.2-2.6 ms; parse and lower 0.3-0.5 / 0.5-0.8; lens (bind, layout, scene) 0.9-1.3 / 1.6-1.9; SVG 1.8-2.6 / 4.3-4.9, of which the read-back in the desc element is 1.1 / 3.1-3.4 (overlaps 0.7 / 2.3, crossings 0.3 / 0.7). draw() runs check and then parses again for the picture. (3) WebAssembly in Node, CPU time per call, mean of 500: draw 14.7 ms at z, 7.7 at s, 6.0-6.6 at 2, 5.9-6.8 at 3; check 3.9 / 1.3 / 1.1-1.3 / 1.0-1.2. JSON.parse of the 43 KB answer: 0.05 ms. So opt-level=z doubles the cost of the core, and the core is about 85 % of the measure.

## 2026-12-01

Decision (ADR-274): build the package at opt-level=s and raise its budget to 300 KiB. It is the smallest change with the largest measured effect: one line of Cargo.toml halves draw(). The package grows from 239,713 B to 276,202 B after gzip. Every corpus file still gives the SVG of the command (node --test crates/horsegirl-wasm/test, 14 pass). Not chosen: debounce or frame-aligned drawing (the measure would then time a different thing, and a typist would see an older picture); skipping unchanged text (a keystroke always changes it); cheaper DOM updates (React and the swap are about 1.6 ms of 15); a fast path in the overlap count of the desc element (worth about a third of a drawing at z, less at s; a candidate for later, and it must keep every byte of the SVG). The gate: CI (HORSEGIRL_TIMING=strict) holds a median of 16 ms and a maximum of 50 ms, fastest of three rounds; a local run holds 100 ms and 400 ms, so load on a shared machine cannot fail a push.

## 2026-12-01

Before and after, same machine, same harness (site/scripts/check-playground.mjs with HORSEGIRL_TIMING=strict), builds alternated: before (z), after (s), three times, load average 13.4 to 29.6. Fastest-round medians: before 21.6, 21.6, 23.8 ms; after 13.1, 13.8, 15.6 ms. Every after run held the 16 ms median; two after runs crossed the 50 ms maximum (58.6, 52.4 ms) under a load of 21 and 30, which is why the strict budget applies only on CI. Per-phase run at load 12 (marks added for the profile only, not committed): measure median 14.7 to 15.6 ms before, 6.9 to 10.4 ms after; draw() 12.9 to 13.5 ms before, 5.2 to 8.0 ms after. A default local run after the change at load 32.7 passed: fastest-round median 12.7 ms, max 26.4 ms.

## 2026-12-01

The page now keeps three step measures beside playground:draw: playground:input (input event to the call of the core), playground:core (draw() in WebAssembly with its JSON answer) and playground:commit (React commit and SVG swap). check-playground prints the median of each step of the round held to the budget, in local and strict modes, with no budget. Four clearMeasures and measure pairs cost 23 us a keystroke in headless Chrome (10,000 runs). Local default run at load 25.6: fastest-round median 20.2 ms; steps: input 0.5 ms, draw() 14.1 ms, commit and swap 3.8 ms. The CI log of the pull request gives the same lines for criterion 1.

## 2026-12-01

CI run 46628222024 on 4c56857, three attempts of the check job, all success. Fastest-round medians: 9.3, 7.9, 6.6 ms against the 16 ms strict budget; max 10.7, 9.2, 8.3 ms against 50. Step profile on the runner (median of the held round): input event to draw() 0.2 / 0.2 / 0.3 ms; draw() in WebAssembly 7.7 / 6.2 / 5.0 ms; React commit and SVG swap 1.4 / 1.5 / 1.4 ms. The core is still most of the keystroke, at about 75 %.
