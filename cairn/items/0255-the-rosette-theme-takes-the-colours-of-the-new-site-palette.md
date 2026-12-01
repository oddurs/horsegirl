---
id: 255
uid: 9138c957-8166-4a42-ad86-2999943eae94
title: The rosette theme takes the colours of the new site palette
type: feature
status: done
milestone: v0.3
assignee: Oddur Sigurdsson
depends_on:
- 254
created: 2026-11-30
updated: 2026-12-01
closed_at: 2026-12-01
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

- [x] each rosette value equals the value .hg-brand resolves to in light and in dark, and a test holds the two together
- [x] horsegirl theme check passes for rosette
- [x] the golden pictures drawn with rosette are blessed in one commit, and the CHANGELOG names the theme change

## 2026-12-01

Decision: every rosette value is the one .hg-brand resolves to, with no exception. muted is gray-500 #767985 in both modes, because .hg-brand sets --hg-muted outside the dark block; it measures 4.34:1 on paper in light and 4.09:1 in dark. accent-ink in dark is pink-950 #2E0A1A, the site's --color-on-accent, and c1 in dark is pink-950 too, so the first owner fill and the text on an accent fill are the same colour; no picture puts one on the other.

## 2026-12-01

Decision: a new test, each_link_head_and_box_edge_has_3_to_1_on_the_page_and_in_a_group, holds ink, accent, muted, s2 and s3 to 3:1 on paper and on c0 for all four themes, and passes. It leaves out line, the stroke of a group: rosette line is 1.60:1 on paper (light) and 1.86:1 (dark). The old rosette line and the plain line fail 3:1 too. The group fill and its label mark a group, and line is --color-border-strong, which the site also uses as a quiet border. I did not add edges to theme::check, because that changes the output of horsegirl theme check for every theme, which is a surface of its own.

## 2026-12-01

Contrast, light/dark: ink on paper 17.74/16.29, on c0 16.29/14.57, on c1 16.24/16.42, on c2 15.22/15.35, on c3 15.55/14.60; accent-ink on accent 5.17/6.22. Edges on paper and c0: muted 4.34,3.98 / 4.09,3.66; accent 5.17,4.75 / 6.17,5.51; s2 6.82,6.27 / 7.56,6.76; s3 6.33,5.81 / 8.87,7.93. Least slot distance: tritanopia slot 1 and 3, 12.69 light and 12.31 dark (needed 10).

## 2026-12-01

No golden file is drawn with rosette: the golden tests draw in plain, and a search for the old values #D4246F and #FF5C9E found them only in theme.rs, docs/theme.md, cli.rs, the concept page and item 0034. The golden test passed unchanged, so nothing was blessed. Looked at examples/checkout.horse drawn with --theme rosette in light and dark with webshot: the pink, blue and amber owners read apart, the labels are clear, and the group border is faint in light, as on the site.

## 2026-12-01

Criterion 1: cargo test -p horsegirl-core --test theme passed 13 tests, natively and in wasm32-wasip1; rosette_has_the_colours_that_the_site_brand_gives_each_token reads primitives.css and semantic.css and failed when the dark accent was changed by one digit. Criterion 2: horsegirl theme check rosette printed 'rosette: 36 measures, 0 failed'. Criterion 3: no golden picture is drawn with rosette, so the blessing is empty; the golden test passed unchanged, and CHANGELOG.md names the change under Unreleased, Changed.

## 2026-12-01

Review follow-up: a_picture_drawn_with_rosette_carries_each_value_it_paints holds 11 of the 12 pairs in the style of checkout.horse. No shape in svg.rs paints accent-ink, so the test asserts that it is absent; theme::check still measures it. The site token test now asserts that it read dark rules in :root and in .hg-brand, and it failed when the dark match was broken.
