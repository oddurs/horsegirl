---
id: 255
uid: 9138c957-8166-4a42-ad86-2999943eae94
title: The rosette theme takes the colours of the new site palette
type: feature
status: backlog
milestone: v0.3
depends_on:
- 254
created: 2026-11-30
updated: 2026-11-30
priority: p3
risk: low
surface: theme
effort: s
area: render
---

## Problem

The rosette theme in crates/horsegirl-core/src/theme.rs takes its colours
from the old site: a pink accent on a warm white. Item 0254 gave the site a
new palette in site/system/tokens/primitives.css: pink-600 (#c92c6d) on a
cool neutral. The site's own figures take the new colours through the
--hg-* variables, but a picture drawn with --theme rosette outside the site
still has the old ones. docs/theme.md says rosette has the colours of the
website, which is no longer exact.

## Proposal

Set the twelve rosette values from the semantic and primitive tokens of the
site, as .hg-brand in site/system/tokens/semantic.css maps them. Keep the
blue second stroke: green beside pink fails SLOT_DISTANCE under
deuteranopia. Run horsegirl theme check on the result.

## Acceptance criteria

- [ ] each rosette value equals the value .hg-brand resolves to in light and in dark, and a test holds the two together
- [ ] horsegirl theme check passes for rosette
- [ ] the golden pictures drawn with rosette are blessed in one commit, and the CHANGELOG names the theme change
