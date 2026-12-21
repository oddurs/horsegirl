//! The nested solver: each group is a rectangle divided among its parts in
//! proportion to a numeric weight.
//!
//! The solver lays out a squarified treemap (Bruls, Huizing and van Wijk,
//! 2000). Within each rectangle, the parts are ordered largest first (ties in
//! input order) and packed into strips along the shorter side while the worst
//! aspect ratio of the strip improves.
//!
//! Each group keeps room inside its border for its name ([`Options::group_title`])
//! and padding ([`Options::group_pad`]). That room would shrink the area of
//! leaves inside small or deep groups relative to leaves outside them. To keep
//! every leaf area proportional to its weight across the whole tree, the
//! solver estimates the outer area each group needs so its interior holds its
//! parts at a single global scale, lays out the tree, updates each group's
//! aspect ratio from the box it received, and repeats until the worst leaf
//! area error is within 0.01%. If a borderline strip split oscillates during
//! the free passes, the solver freezes the strip partition and finishes the
//! fixed-point passes on that continuous geometry.
//!
//! The solver uses sums, differences, products, quotients and square roots
//! only, and iterates no hash map, so the same tree gives the same bits on
//! every machine.

use crate::scene::Rect;

/// How many free squarify passes run before freezing the strip partition.
const FREE_ITERS: usize = 8;
/// How many passes refine group areas on a frozen strip partition.
const FROZEN_ITERS: usize = 24;
/// Stop early once every leaf's area share is within this relative error of
/// its weight share (0.01%).
const TOLERANCE: f64 = 1e-4;
/// Minimum aspect ratio clamped during updates, keeping the quadratic well
/// conditioned even on extreme weight ratios.
const MIN_RATIO: f64 = 1e-4;
const MAX_RATIO: f64 = 1e4;

/// How the nested solver sizes the picture and pads each group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// The target width of the picture, in pixels. When the tree has groups,
    /// the frame grows by the area of their headers and padding so every leaf
    /// keeps the global scale.
    pub width: f64,
    /// The target height of the picture, in pixels.
    pub height: f64,
    /// The room between the border of a group and what it holds, on the left,
    /// right and bottom.
    pub group_pad: f64,
    /// The room at the top of a group for its name.
    pub group_title: f64,
}

impl Options {
    /// The defaults of an SVG picture, in px.
    pub const PIXELS: Self = Self {
        width: 960.0,
        height: 600.0,
        group_pad: 8.0,
        group_title: 30.0,
    };
}

/// One item in a nested layout: a leaf with a numeric weight, or a group that
/// holds other items.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    /// The index of the group that holds this item, or `None` at the top
    /// level. No item holds itself, directly or through other items.
    pub parent: Option<usize>,
    /// The weight of a leaf: a finite number above 0. Ignored on a group,
    /// whose weight is the sum of its parts.
    pub weight: f64,
}

/// Where the nested solver placed each item.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    /// The box of each item, in the order of the input. `None` for a leaf
    /// with no positive finite weight, or a group with no weighted leaf inside
    /// it.
    pub rects: Vec<Option<Rect>>,
}

/// One strip of items placed side-by-side inside a container rectangle.
#[derive(Clone)]
struct Strip {
    vertical: bool,
    items: Vec<usize>,
}

/// The strip partitions of the root and every group, so a refinement pass can
/// adjust box sizes continuously without flipping strip splits.
#[derive(Clone)]
struct Partitions {
    root: Vec<Strip>,
    groups: Vec<Vec<Strip>>,
}

/// Places every weighted item of `items` inside its parent group.
///
/// The top-left corner of the picture is at `0, 0`. No two sibling boxes
/// overlap, and every child lies inside the padded interior of its parent.
///
/// # Panics
///
/// When an item names a parent that is not in `items`, or when a parent chain
/// forms a cycle.
#[must_use]
pub fn layout(items: &[Item], options: &Options) -> Layout {
    let n = items.len();
    validate(items);
    if n == 0
        || !options.width.is_finite()
        || !options.height.is_finite()
        || options.width <= 0.0
        || options.height <= 0.0
    {
        return Layout {
            rects: vec![None; n],
        };
    }

    let tree = Tree::build(items);
    if tree.active_roots.is_empty() || tree.total_weight <= 0.0 {
        return Layout {
            rects: vec![None; n],
        };
    }

    let pad = options.group_pad.max(0.0);
    let title = options.group_title.max(0.0);
    let scale = (options.width * options.height) / tree.total_weight;
    let aspect = options.width / options.height;

    let mut ratios = vec![1.0_f64; n];
    let mut outer_areas = vec![0.0_f64; n];
    let mut best: Option<(f64, Vec<Option<Rect>>, Partitions)> = None;

    for _ in 0..FREE_ITERS {
        compute_outer_areas(&tree, &ratios, scale, pad, title, &mut outer_areas);
        let frame = root_frame(&tree, &outer_areas, aspect);
        let (rects, partitions, crushed) = place_free(&tree, &outer_areas, frame, pad, title);
        let err = if crushed {
            f64::INFINITY
        } else {
            leaf_error(&tree, &rects)
        };
        if best.as_ref().is_none_or(|(best_err, _, _)| err < *best_err) {
            best = Some((err, rects.clone(), partitions));
        }
        if err <= TOLERANCE {
            break;
        }
        update_ratios(&tree, &rects, &mut ratios, false);
    }

    // If free squarify oscillated across a strip split, freeze the best
    // partition and refine continuously on that fixed topology.
    if let Some((best_err, _, mut frozen)) = best.clone()
        && best_err > TOLERANCE
    {
        // Reset ratios from the best layout when it was uncrushed; otherwise
        // keep the latest ratios which already expanded any crushed groups.
        if best_err.is_finite()
            && let Some((_, ref best_rects, _)) = best
        {
            update_ratios(&tree, best_rects, &mut ratios, false);
        }
        for iter in 0..FROZEN_ITERS {
            compute_outer_areas(&tree, &ratios, scale, pad, title, &mut outer_areas);
            let frame = root_frame(&tree, &outer_areas, aspect);
            let (rects, crushed) =
                place_frozen(&tree, &mut frozen, &outer_areas, frame, pad, title);
            let err = if crushed {
                f64::INFINITY
            } else {
                leaf_error(&tree, &rects)
            };
            if best.as_ref().is_none_or(|(b, _, _)| err < *b) {
                best = Some((err, rects.clone(), frozen.clone()));
            }
            if err <= TOLERANCE {
                break;
            }
            update_ratios(&tree, &rects, &mut ratios, iter >= 4);
        }
    }

    Layout {
        rects: best.map_or_else(|| vec![None; n], |(_, rects, _)| rects),
    }
}

fn compute_outer_areas(
    tree: &Tree,
    ratios: &[f64],
    scale: f64,
    pad: f64,
    title: f64,
    outer_areas: &mut [f64],
) {
    let dx = 2.0 * pad;
    let dy = title + pad;
    for &id in tree.preorder.iter().rev() {
        if tree.weight[id] <= 0.0 {
            outer_areas[id] = 0.0;
        } else if tree.active_children[id].is_empty() {
            outer_areas[id] = scale * tree.weight[id];
        } else {
            let inner: f64 = tree.active_children[id]
                .iter()
                .map(|&c| outer_areas[c])
                .sum();
            outer_areas[id] = outer_for_inner(inner, ratios[id], dx, dy);
        }
    }
}

fn root_frame(tree: &Tree, outer_areas: &[f64], aspect: f64) -> Rect {
    let root_area: f64 = tree.active_roots.iter().map(|&r| outer_areas[r]).sum();
    Rect {
        x: 0.0,
        y: 0.0,
        width: (root_area * aspect).sqrt(),
        height: (root_area / aspect).sqrt(),
    }
}

fn update_ratios(tree: &Tree, rects: &[Option<Rect>], ratios: &mut [f64], damp: bool) {
    for &id in &tree.preorder {
        if tree.active_children[id].is_empty() {
            continue;
        }
        if let Some(r) = rects[id]
            && r.width > 0.0
            && r.height > 0.0
        {
            let actual = (r.width / r.height).clamp(MIN_RATIO, MAX_RATIO);
            ratios[id] = if damp {
                (ratios[id] * actual).sqrt()
            } else {
                actual
            };
        }
    }
}

struct Tree {
    /// Every item in pre-order (parent before child).
    preorder: Vec<usize>,
    /// Active top-level items (positive weight), in input order.
    active_roots: Vec<usize>,
    /// Active children of each item (positive weight), in input order.
    active_children: Vec<Vec<usize>>,
    /// Whether each item has no children in the input (a leaf).
    is_leaf: Vec<bool>,
    /// Positive weight of each active item, or `0.0`.
    weight: Vec<f64>,
    /// Sum of weights of all active leaves.
    total_weight: f64,
}

impl Tree {
    fn build(items: &[Item]) -> Self {
        let n = items.len();
        let mut children = vec![Vec::new(); n];
        let mut roots = Vec::new();
        for (id, item) in items.iter().enumerate() {
            match item.parent {
                Some(parent) => children[parent].push(id),
                None => roots.push(id),
            }
        }

        // Iterative pre-order so deep trees cannot overflow the stack.
        let mut preorder = Vec::with_capacity(n);
        let mut stack: Vec<usize> = roots.iter().copied().rev().collect();
        while let Some(id) = stack.pop() {
            preorder.push(id);
            for &child in children[id].iter().rev() {
                stack.push(child);
            }
        }

        let is_leaf: Vec<bool> = children.iter().map(Vec::is_empty).collect();
        let mut weight = vec![0.0_f64; n];
        for &id in preorder.iter().rev() {
            if is_leaf[id] {
                let w = items[id].weight;
                weight[id] = if w.is_finite() && w > 0.0 { w } else { 0.0 };
            } else {
                weight[id] = children[id].iter().map(|&c| weight[c]).sum();
            }
        }

        let active_roots: Vec<usize> = roots.into_iter().filter(|&r| weight[r] > 0.0).collect();
        let active_children: Vec<Vec<usize>> = children
            .into_iter()
            .map(|list| list.into_iter().filter(|&c| weight[c] > 0.0).collect())
            .collect();
        let total_weight = active_roots.iter().map(|&r| weight[r]).sum();

        Self {
            preorder,
            active_roots,
            active_children,
            is_leaf,
            weight,
            total_weight,
        }
    }
}

/// Checks that every parent index is in bounds and no parent chain cycles.
fn validate(items: &[Item]) {
    let n = items.len();
    for item in items {
        if let Some(parent) = item.parent {
            assert!(parent < n, "an item names a parent that is not in the list");
        }
    }
    for start in 0..n {
        let mut at = items[start].parent;
        for _ in 0..n {
            match at {
                Some(parent) => at = items[parent].parent,
                None => break,
            }
        }
        assert!(at.is_none(), "a group holds itself");
    }
}

/// The outer area of a rectangle with aspect ratio `r = width / height` whose
/// interior after removing `dx` horizontally and `dy` vertically has area
/// `inner`. Solves `(r*h - dx) * (h - dy) = inner` for `h > max(dy, dx/r)`.
fn outer_for_inner(inner: f64, r: f64, dx: f64, dy: f64) -> f64 {
    let sum = r * dy + dx;
    let diff = r * dy - dx;
    let h = (sum + (diff * diff + 4.0 * r * inner).sqrt()) / (2.0 * r);
    r * h * h
}

/// Places every active item top-down with fresh squarification at every
/// container, recording the strip partitions chosen.
fn place_free(
    tree: &Tree,
    outer_areas: &[f64],
    frame: Rect,
    pad: f64,
    title: f64,
) -> (Vec<Option<Rect>>, Partitions, bool) {
    let n = tree.weight.len();
    let mut rects = vec![None; n];
    let root = squarify(&tree.active_roots, frame, outer_areas, &mut rects);
    let mut groups = vec![Vec::new(); n];
    let mut crushed = false;
    for &id in &tree.preorder {
        if tree.active_children[id].is_empty() {
            continue;
        }
        let Some(r) = rects[id] else {
            continue;
        };
        let inner = inner_rect(r, pad, title);
        if inner.width > 0.0 && inner.height > 0.0 {
            groups[id] = squarify(&tree.active_children[id], inner, outer_areas, &mut rects);
        } else {
            crushed = true;
        }
    }
    (rects, Partitions { root, groups }, crushed)
}

/// Places every active item top-down using the frozen strip partitions. If a
/// group was previously crushed and now has room, it is squarified once and
/// saved into `partitions`.
fn place_frozen(
    tree: &Tree,
    partitions: &mut Partitions,
    outer_areas: &[f64],
    frame: Rect,
    pad: f64,
    title: f64,
) -> (Vec<Option<Rect>>, bool) {
    let mut rects = vec![None; tree.weight.len()];
    place_strips(&partitions.root, frame, outer_areas, &mut rects);
    let mut crushed = false;
    for &id in &tree.preorder {
        if tree.active_children[id].is_empty() {
            continue;
        }
        let Some(r) = rects[id] else {
            continue;
        };
        let inner = inner_rect(r, pad, title);
        if inner.width > 0.0 && inner.height > 0.0 {
            if partitions.groups[id].is_empty() {
                partitions.groups[id] =
                    squarify(&tree.active_children[id], inner, outer_areas, &mut rects);
            } else {
                place_strips(&partitions.groups[id], inner, outer_areas, &mut rects);
            }
        } else {
            crushed = true;
        }
    }
    (rects, crushed)
}

fn inner_rect(r: Rect, pad: f64, title: f64) -> Rect {
    Rect {
        x: r.x + pad,
        y: r.y + title,
        width: r.width - 2.0 * pad,
        height: r.height - title - pad,
    }
}

/// Maximum relative error between each active leaf's area share and its weight
/// share across the whole tree.
fn leaf_error(tree: &Tree, rects: &[Option<Rect>]) -> f64 {
    let mut total_area = 0.0;
    for (id, &leaf) in tree.is_leaf.iter().enumerate() {
        if leaf && tree.weight[id] > 0.0 {
            let Some(r) = rects[id] else {
                return f64::INFINITY;
            };
            total_area += r.width * r.height;
        }
    }
    if total_area <= 0.0 {
        return f64::INFINITY;
    }
    let mut worst = 0.0_f64;
    for (id, &leaf) in tree.is_leaf.iter().enumerate() {
        if leaf && tree.weight[id] > 0.0 {
            let Some(r) = rects[id] else {
                return f64::INFINITY;
            };
            let actual = (r.width * r.height) / total_area;
            let expected = tree.weight[id] / tree.total_weight;
            worst = worst.max((actual / expected - 1.0).abs());
        }
    }
    worst
}

/// Partitions `bounds` among `ids` using their weights in `areas` via the
/// squarified treemap algorithm, returning the strips created.
fn squarify(ids: &[usize], bounds: Rect, areas: &[f64], out: &mut [Option<Rect>]) -> Vec<Strip> {
    if ids.is_empty() || bounds.width <= 0.0 || bounds.height <= 0.0 {
        return Vec::new();
    }
    let total_input: f64 = ids.iter().map(|&id| areas[id]).sum();
    if total_input <= 0.0 {
        return Vec::new();
    }
    let scale = (bounds.width * bounds.height) / total_input;
    let mut entries: Vec<(usize, f64)> = ids.iter().map(|&id| (id, areas[id] * scale)).collect();
    entries.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut strips = Vec::new();
    let mut rem = bounds;
    let mut start = 0;
    while start < entries.len() {
        let vertical = rem.width >= rem.height;
        if start + 1 == entries.len() {
            let id = entries[start].0;
            out[id] = Some(rem);
            strips.push(Strip {
                vertical,
                items: vec![id],
            });
            break;
        }
        let side = if vertical { rem.height } else { rem.width };
        let mut end = start + 1;
        let mut strip_area = entries[start].1;
        let mut max_a = entries[start].1;
        let mut min_a = entries[start].1;
        let mut cur_worst = worst_aspect(side, strip_area, max_a, min_a);

        while end < entries.len() {
            let a = entries[end].1;
            let cand_area = strip_area + a;
            let cand_max = max_a.max(a);
            let cand_min = min_a.min(a);
            let cand_worst = worst_aspect(side, cand_area, cand_max, cand_min);
            if cand_worst <= cur_worst {
                strip_area = cand_area;
                max_a = cand_max;
                min_a = cand_min;
                cur_worst = cand_worst;
                end += 1;
            } else {
                break;
            }
        }

        let slice = &entries[start..end];
        let is_last = end == entries.len();
        place_one_strip(vertical, slice, strip_area, is_last, &mut rem, out);
        strips.push(Strip {
            vertical,
            items: slice.iter().map(|&(id, _)| id).collect(),
        });
        start = end;
    }
    strips
}

/// Places a precomputed sequence of strips inside `bounds`, resizing each
/// strip and item smoothly in proportion to `areas`.
fn place_strips(strips: &[Strip], bounds: Rect, areas: &[f64], out: &mut [Option<Rect>]) {
    if strips.is_empty() || bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }
    let total_input: f64 = strips
        .iter()
        .flat_map(|s| &s.items)
        .map(|&id| areas[id])
        .sum();
    if total_input <= 0.0 {
        return;
    }
    let scale = (bounds.width * bounds.height) / total_input;
    let mut rem = bounds;
    let mut entries = Vec::new();
    for (index, strip) in strips.iter().enumerate() {
        entries.clear();
        let mut strip_area = 0.0;
        for &id in &strip.items {
            let a = areas[id] * scale;
            entries.push((id, a));
            strip_area += a;
        }
        let is_last = index + 1 == strips.len();
        place_one_strip(strip.vertical, &entries, strip_area, is_last, &mut rem, out);
    }
}

fn place_one_strip(
    vertical: bool,
    slice: &[(usize, f64)],
    strip_area: f64,
    is_last: bool,
    rem: &mut Rect,
    out: &mut [Option<Rect>],
) {
    if vertical {
        let thickness = if is_last || rem.height <= 0.0 {
            rem.width
        } else {
            (strip_area / rem.height).min(rem.width)
        };
        let mut cursor = rem.y;
        for (k, &(id, area)) in slice.iter().enumerate() {
            let h = if k + 1 == slice.len() {
                (rem.y + rem.height - cursor).max(0.0)
            } else if strip_area > 0.0 {
                (area / strip_area) * rem.height
            } else {
                0.0
            };
            out[id] = Some(Rect {
                x: rem.x,
                y: cursor,
                width: thickness,
                height: h,
            });
            cursor += h;
        }
        rem.x += thickness;
        rem.width = (rem.width - thickness).max(0.0);
    } else {
        let thickness = if is_last || rem.width <= 0.0 {
            rem.height
        } else {
            (strip_area / rem.width).min(rem.height)
        };
        let mut cursor = rem.x;
        for (k, &(id, area)) in slice.iter().enumerate() {
            let w = if k + 1 == slice.len() {
                (rem.x + rem.width - cursor).max(0.0)
            } else if strip_area > 0.0 {
                (area / strip_area) * rem.width
            } else {
                0.0
            };
            out[id] = Some(Rect {
                x: cursor,
                y: rem.y,
                width: w,
                height: thickness,
            });
            cursor += w;
        }
        rem.y += thickness;
        rem.height = (rem.height - thickness).max(0.0);
    }
}

/// The worst aspect ratio among rectangles of areas in `[min_a, max_a]` packed
/// into a strip of length `side` and total area `sum`.
fn worst_aspect(side: f64, sum: f64, max_a: f64, min_a: f64) -> f64 {
    let thickness = sum / side;
    if thickness <= 0.0 || min_a <= 0.0 {
        return f64::INFINITY;
    }
    let longest = max_a / thickness;
    let shortest = min_a / thickness;
    (longest / thickness).max(thickness / shortest)
}
