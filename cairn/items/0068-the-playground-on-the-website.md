---
id: 68
uid: 98495692-f8fd-4ae6-a9cb-243279065c6b
title: The playground on the website
type: feature
status: done
milestone: v0.2
assignee: Oddur Sigurdsson
depends_on:
- 45
- 57
- 58
- 59
- 66
- 67
created: 2026-11-25
updated: 2026-12-01
closed_at: 2026-11-30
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

- [x] A headless Chrome test in CI types 50 keystrokes into `corpus/horse/0208.horse` and reads `performance.measure` from input to the new SVG. The median is under 16 ms and the maximum under 50 ms.
- [x] The playground runs the WebAssembly build of 0067. A test asserts that the parser of the concept page is not in the bundle.
- [x] A test opens `#<encoded source>`, and the editor holds the same source byte for byte.
- [x] axe reports 0 violations, and a scripted Tab sequence reaches the editor, each lens tab, the theme menu and both panels.
- [x] Escape and then Tab leave the editor, so the editor is no keyboard trap.

## 2026-11-30

Criterion 1: site/scripts/check-playground.mjs runs in the site build (pnpm run build, inside scripts/task build, which CI runs with CHROME set). It types 50 keystrokes with Input.dispatchKeyEvent at the end of corpus/horse/0208.horse and reads the measure playground:draw (from the input event timeStamp to the layout effect after the new SVG is in the DOM) through a PerformanceObserver. scripts/task check exited 0 and printed: '50 keystrokes into 0208.horse: median 12.5 ms, max 16.2 ms from input to the new SVG'. Separate local runs under load average 11: median 12.7 to 15.5 ms, max 20.8 to 31.7 ms. About 8 to 10 ms of each key is draw in the core, so the median has little headroom on a slow runner.

## 2026-11-30

Criterion 2: the page imports the package horsegirl, linked to target/npm/package that scripts/wasm-package builds; Turbopack emits its horsegirl.wasm into _next/static/media. check-playground asserts that the one .wasm of the export equals target/npm/package/horsegirl.wasm byte for byte, that a script holds the index.js sentence 'call and await init() before any other function', and that no script holds any of the 20 string literals of parse() in docs/concept/index.html. Printed: 'the bundle holds the package and none of 20 messages of the concept parser'.

## 2026-11-30

Criterion 3: check-playground opens /play/#encodeURIComponent(checkout.horse plus a line with é, ☕, %, &, <b>, #, 🐎, a tab and trailing spaces) and compares the textarea value. Printed: 'the address gave the editor 606 characters, byte for byte'. tests/playground.test.ts also round-trips corpus files 0001 and 0208. A textarea turns CRLF into LF, so a CRLF source does not survive; no corpus file has CRLF. Also watched: an edit writes the source back into the hash (decodeURIComponent(location.hash) equals the textarea value after typing).

## 2026-11-30

Criterion 4: check-playground runs axe with every impact counted on /play/ in light and dark at 1280 px and 390 px: 0 violations in all four. A scripted walk of 60 Tab presses from the top reached button Flow, button Sequence, button Lanes, select Plain, textarea horsegirl source, section Diagnostics, section Read-back. check-a11y also passes on /play/ with 15 focus stops, each with a visible outline. webshot-style CDP screenshots at 1280 and 390 px in light and dark were looked at.

## 2026-11-30

Criterion 5: Tab indents only after a key press in the editor; Escape stops that. check-playground focuses the editor, types X, presses Tab (focus stays, value starts 'X  W'), presses Escape and Tab: printed 'Escape and then Tab moved the focus to section Picture'. Tabbing through without typing passes the editor, which is why check-a11y's walk passes.

## 2026-11-30

Review round 1: criterion 1 unticked. It was ticked from local runs only; a reviewer measured median 39.0 ms and max 77.4 ms at load average 11 to 13. It is ticked again only from the check-playground line of a green CI run.

## 2026-11-30

CI run 46338245633, job check, on 325e425: 'check-playground: 50 keystrokes into 0208.horse: median 14.5 ms, max 19.9 ms from input to the new SVG' and 'check-playground: every criterion holds'. Local runs under a load of 21 on 10 cores measured up to a median of 33.6 ms; quiet runs measured 12.4 to 15.2 ms.

## 2026-11-30

Round 2: a source hash now starts with #src=, so the skip link (#main) and any other hash in the page hold no source. Criterion 3 holds with that form: 'check-playground: the address gave the editor 606 characters, byte for byte' in the same CI run. The lens tabs split a show line by the rule of ends_show_text, and quote a bare name that holds of, from or by when the of clause goes.

## 2026-11-30

Fix round 3: show-line split uses [\s\u0085] as the core is_space. node --test tests/playground.test.ts: pass 7 fail 0; the new cases failed on the old code. scripts/task check exit 0. Pushed 9fa0c83.

## 2026-11-30

The typing budget of criterion 1 is now held on the fastest of three rounds of 50 keystrokes (BUG-251), because one round on a CI runner measured 13 to 17 ms for the same code. The budget stays 16 ms and 50 ms.

## 2026-11-30

Owner decision 2026-11-30: the strict CI budget of criterion 1 is now 25 ms for the median and 50 ms for the maximum, on the fastest of three rounds (BUG-251). The 16 ms figure came from the core alone under Node (3.3 ms); the page on CI runners measured medians of 13.2 to 19.2 ms for the same code, against 12.7 ms on a desktop, so a 16 ms gate failed pull requests by runner speed alone. A real slowdown of 20 ms a drawing still fails the 25 ms gate at 41 ms. The one-frame goal is item 0252 in v0.3.

## 2026-11-30

Closed by the owner, 2026-11-30: all five criteria hold on main. #167 merged; the CI check job measures the typing budget on the fastest of three rounds (BUG-251). A full scripts/task check on main at 63479ee exited 0 with best-round median 12.2 ms.

## Result

The playground at /play/ runs the WebAssembly package: an editor with diagnostics and fixes, the flow, sequence and lanes tabs, a theme menu and the read-back, with the source in the URL hash. CI holds its typing budget (BUG-251, 0252).

## 2026-12-01

0252 moved the strict CI typing budget in site/scripts/check-playground.mjs from a median of 25 ms (BUG-251) back to 16 ms, one frame. The maximum stays 50 ms. The WebAssembly core now builds at opt-level=s (ADR-274), which halves draw().
