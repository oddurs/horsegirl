---
id: 254
uid: fc061315-2eac-4c3b-9d40-fa4fb0db7a88
title: The website runs on one design system with a pink brand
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
effort: l
area: site
---

## Problem

The site copies its tokens from the concept page (docs/concept/index.html):
three type families, one flat token layer, and styles written per page.
Each page sets its own sizes and gaps, so the pages drift apart. The
favicon is missing (404). The home page still says that nothing is
released, but v0.2.0 is released.

## Proposal

One design system in site/, in four layers. A layer uses only the layers
above it.

- Tokens: a primitive layer (colour ramps, space, type, radius, shadow,
  motion, z-index) and a semantic layer (what a value is for). Only the
  semantic layer is used outside the token files.
- Primitives: Stack, Inline, Grid, Text, Heading, Container. Props accept
  only token steps.
- Components: only those the site uses. Each has hover, active,
  focus-visible and disabled states where it is interactive.
- Brand: pink as the primary colour, Inter for text, JetBrains Mono for
  code, a new mark and a favicon.

Every page moves onto the system. /design documents it. The figures on the
site take the brand colours through the --hg-* variables of the SVG. The
playground keeps the theme the reader picks.

## Acceptance criteria

- [x] site/system/tokens holds a primitive and a semantic layer, and a test fails when a CSS module outside it holds a hex colour or a named colour
- [x] a test computes WCAG contrast for each text and surface pair in light and dark, and fails under 4.5:1 for text and 3:1 for borders of controls and the focus ring
- [x] the type families are Inter and JetBrains Mono, served from the site with their licences, and the old families are gone
- [x] every page (home, docs, gallery, playground, design) uses the primitives and components, and no page module sets its own font size or colour
- [x] /design shows every token in light and dark, the type scale, the space scale, and each component in each variant and its disabled state; hover, pressed and focus show live
- [x] the site has a favicon and the new mark, and the header and the favicon use the same mark
- [x] scripts/task build passes: the export, axe, the playground typing gate and Lighthouse
- [x] each page looked at with webshot, desktop and phone, light and dark

## 2026-11-30

Criterion 5 now says that hover, pressed and focus show live. A static export cannot force :hover or :focus-visible, and a fake state class would be a second style for each state to drift from. The page says: press Tab to see the ring.

## 2026-11-30

No new dependency. The system is CSS custom properties and CSS modules, with React primitives whose props take only token steps. The site has three interactive controls (SegmentedControl, Select, Button), all native elements, so a headless behaviour library would carry no load. The core keeps its built-in themes: the site's figures take the brand through the --hg-* variables inside .hg-brand, and 0255 moves the rosette theme to the new palette.
