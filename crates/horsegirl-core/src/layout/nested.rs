//! The nested solver: each group is a rectangle divided among its parts in
//! proportion to a numeric weight.
//!
//! The solver lays out a squarified treemap (Bruls, Huizing and van Wijk,
//! 2000). Within each rectangle, the parts are ordered largest first (ties in
//! input order) and packed into strips along the shorter side while the worst
//! aspect ratio of the strip improves.
//!
//! Each group keeps room inside its border for its name ([`Options::group_title`])
//! and padding ([`Options::group_pad`]). That room must not shrink the leaves
//! inside a small or deep group, so the frame grows to hold it.
//!
//! The solver works in two steps:
//!
//! 1. Cut: squarify every group for an estimate of its size. The result is a
//!    tree of cells, each of which puts its parts in a row or in a stack.
//! 2. Solve: keep the cuts and move them until every leaf has its exact area.
//!
//! For fixed cuts, exactly one layout with the aspect ratio of the frame has
//! exact areas. The height that a leaf needs falls as its width rises, on a
//! convex curve. A row, a stack and a margin all keep that property, so each
//! cell has one such curve, and the curve of the whole picture meets the line
//! of the frame once.
//!
//! The solver finds that point with Newton's method. It replaces the curve of
//! each leaf by the tangent at the current aspect ratio of the leaf. The
//! layout for straight lines follows from one pass up the tree and one pass
//! down. That layout gives each leaf a new aspect ratio, and so a new tangent.
//! Near the answer, each step squares the error. A tangent can give a leaf a
//! side below 0 when the aspect ratio is far off. The solver then multiplies
//! or divides the ratio by [`STRIDE`], which goes towards the answer.
//!
//! Every leaf area is within 0.0001 percent of its share while the largest
//! weight is at most 1e12 times the smallest. For a tree of a few tens of items
//! the bound holds to 1e30 times. The point above exists for every tree, but no
//! proof bounds the number of steps from a distant start, so these limits are
//! measured: sweeps of trees up to 20000 items did not find a miss inside them.
//! Beyond them, the rounding of a large side can hide a tiny leaf. Every leaf
//! still gets a box, but its area can be far off. A leaf below 1e-30 of the
//! largest always gets a box that is too large. [`Layout::error`] states the
//! worst error of the layout in every case.
//!
//! The solver uses sums, differences, products, quotients and square roots
//! only, and iterates no hash map, so the same tree gives the same bits on
//! every machine.

use crate::scene::Rect;

/// The most Newton steps. Most trees need fewer than 20. The most that a sweep
/// needed was 326, for a chain of 1000 groups.
const MAX_STEPS: usize = 500;
/// The change of the aspect ratio of a leaf when its tangent gives no usable
/// size.
const STRIDE: f64 = 256.0;
/// The relative area error at which the solver stops.
const TOLERANCE: f64 = 1e-9;
/// The smallest weight, as a part of the largest, that the solver draws to
/// scale.
const MIN_WEIGHT: f64 = 1e-30;

/// How the nested solver sizes the picture and pads each group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// The target width of the picture, in pixels. When the tree has groups,
    /// the frame grows to hold their titles and padding, and keeps its aspect
    /// ratio.
    pub width: f64,
    /// The target height of the picture, in pixels.
    pub height: f64,
    /// The room between the border of a group and what it holds, on the left,
    /// right and bottom. A value that is negative or not finite counts as 0.
    pub group_pad: f64,
    /// The room at the top of a group for its name. A value that is negative or
    /// not finite counts as 0.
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
    /// The worst relative error of a leaf: how far its part of the total leaf
    /// area is from its part of the total weight. 0.02 is 2 percent. The value
    /// is 0 when no leaf has a box, and infinite when a weight is too small
    /// beside the largest to compare, or a padding or title is so large that an
    /// area overflows.
    pub error: f64,
}

/// A rectangle of the picture that holds its parts in a row or in a stack: the
/// frame, a group, a strip, what is left beside a strip, or a leaf.
struct Cell {
    /// The cell that holds this one. It comes earlier in the list. The frame
    /// names itself.
    parent: usize,
    /// The item that this cell draws.
    item: Option<usize>,
    /// Whether the parts lie one above the other, not side by side.
    stacked: bool,
    /// The room that a group keeps around its parts, in total.
    margin: Size,
    /// The leaf area that the cell must hold.
    target: f64,
    /// The size inside the margin. It is stored apart from the outer size so
    /// that a tiny leaf in a group loses no digits to the margin.
    inner: Size,
}

#[derive(Clone, Copy, Default)]
struct Size {
    width: f64,
    height: f64,
}

impl Size {
    fn plus(self, other: Self) -> Self {
        Self {
            width: self.width + other.width,
            height: self.height + other.height,
        }
    }

    fn area(self) -> f64 {
        self.width * self.height
    }
}

/// Places every weighted item of `items` inside its parent group.
///
/// The top-left corner of the picture is at `0, 0`. No two sibling boxes
/// overlap, and every child lies inside the padded interior of its parent.
/// No item gets a box when the width or the height of the picture is not
/// above 0, or when their product is not a normal number.
///
/// # Panics
///
/// When an item names a parent that is not in `items`, or when a parent chain
/// forms a cycle.
#[must_use]
pub fn layout(items: &[Item], options: &Options) -> Layout {
    let tree = Tree::build(items);
    let mut result = Layout {
        rects: vec![None; items.len()],
        error: 0.0,
    };
    let frame = Size {
        width: options.width,
        height: options.height,
    };
    let drawable = frame.width > 0.0 && frame.height > 0.0 && frame.area().is_normal();
    if tree.active_roots.is_empty() || !drawable {
        return result;
    }

    let room = |value: f64| {
        if value.is_finite() {
            value.max(0.0)
        } else {
            0.0
        }
    };
    let pad = room(options.group_pad);
    let title = room(options.group_title);
    let margin = Size {
        width: 2.0 * pad,
        height: title + pad,
    };

    let total: f64 = tree.active_roots.iter().map(|&id| tree.weight[id]).sum();
    let scale = frame.area() / total;
    let targets: Vec<f64> = tree.weight.iter().map(|weight| weight * scale).collect();
    let outer = estimate_outer_areas(&tree, &targets, margin);
    let mut cells = cut(&tree, &targets, &outer, frame, margin);
    solve(&mut cells, frame);
    place(&cells, pad, title, &mut result.rects);
    result.error = worst_share_error(items, &tree, &result.rects);
    result
}

struct Tree {
    /// Every item, each parent before its children.
    preorder: Vec<usize>,
    /// Top-level items with a weight, in input order.
    active_roots: Vec<usize>,
    /// Children of each item with a weight, in input order.
    active_children: Vec<Vec<usize>>,
    /// The weight of each item as a part of the largest leaf weight, or `0.0`.
    /// A sum of such parts cannot overflow.
    weight: Vec<f64>,
    /// The largest leaf weight.
    largest: f64,
}

impl Tree {
    fn build(items: &[Item]) -> Self {
        let n = items.len();
        let mut children = vec![Vec::new(); n];
        let mut roots = Vec::new();
        for (id, item) in items.iter().enumerate() {
            match item.parent {
                Some(parent) => {
                    assert!(parent < n, "an item names a parent that is not in the list");
                    children[parent].push(id);
                }
                None => roots.push(id),
            }
        }

        // Iterative, so a deep tree cannot overflow the stack.
        let mut preorder = Vec::with_capacity(n);
        let mut stack: Vec<usize> = roots.iter().copied().rev().collect();
        while let Some(id) = stack.pop() {
            preorder.push(id);
            stack.extend(children[id].iter().rev());
        }
        // A cycle has no way in from the top level.
        assert!(preorder.len() == n, "a group holds itself");

        let weighted = |id: usize| {
            let weight = items[id].weight;
            children[id].is_empty() && weight.is_finite() && weight > 0.0
        };
        let largest = (0..n)
            .filter(|&id| weighted(id))
            .map(|id| items[id].weight)
            .fold(0.0, f64::max);
        let mut weight = vec![0.0_f64; n];
        for &id in preorder.iter().rev() {
            if weighted(id) {
                weight[id] = (items[id].weight / largest).max(MIN_WEIGHT);
            } else {
                weight[id] = children[id].iter().map(|&child| weight[child]).sum();
            }
        }

        roots.retain(|&id| weight[id] > 0.0);
        for list in &mut children {
            list.retain(|&id| weight[id] > 0.0);
        }
        Self {
            preorder,
            active_roots: roots,
            active_children: children,
            weight,
            largest,
        }
    }
}

/// A first guess at the area of each item with its margin: every group is
/// square inside.
fn estimate_outer_areas(tree: &Tree, targets: &[f64], margin: Size) -> Vec<f64> {
    let mut outer = targets.to_vec();
    for &id in tree.preorder.iter().rev() {
        let parts = &tree.active_children[id];
        if !parts.is_empty() {
            let side = parts.iter().map(|&part| outer[part]).sum::<f64>().sqrt();
            outer[id] = (side + margin.width) * (side + margin.height);
        }
    }
    outer
}

/// Squarifies the frame and every group for the estimated `outer` areas.
fn cut(tree: &Tree, targets: &[f64], outer: &[f64], frame: Size, margin: Size) -> Vec<Cell> {
    let mut cells = vec![Cell {
        parent: 0,
        item: None,
        stacked: false,
        margin: Size::default(),
        target: tree.active_roots.iter().map(|&id| targets[id]).sum(),
        inner: frame,
    }];
    squarify(&tree.active_roots, 0, targets, outer, &mut cells);
    let mut at = 1;
    while at < cells.len() {
        if let Some(id) = cells[at].item
            && !tree.active_children[id].is_empty()
        {
            let size = cells[at].inner;
            let inside = Size {
                width: size.width - margin.width,
                height: size.height - margin.height,
            };
            // The estimate can be too small for the margin. The shape of the
            // group is then the best guide to the cuts, and `solve` makes room.
            if inside.width > 0.0 && inside.height > 0.0 {
                cells[at].inner = inside;
            }
            cells[at].margin = margin;
            squarify(&tree.active_children[id], at, targets, outer, &mut cells);
        }
        at += 1;
    }
    cells
}

/// Cuts the cell `at` into strips for `ids`, and adds a cell for each strip,
/// each remainder and each item. The new cells have estimated sizes.
fn squarify(ids: &[usize], at: usize, targets: &[f64], outer: &[f64], cells: &mut Vec<Cell>) {
    let mut order = ids.to_vec();
    crate::sort::by(&mut order, |&a, &b| {
        outer[b].total_cmp(&outer[a]).then(a.cmp(&b))
    });
    // What is left from each item on, summed from the smallest so that a tiny
    // remainder keeps its digits.
    let mut left: Vec<(f64, f64)> = vec![(0.0, 0.0); order.len() + 1];
    for (index, &id) in order.iter().enumerate().rev() {
        let (area, target) = left[index + 1];
        left[index] = (area + outer[id], target + targets[id]);
    }

    let mut rest = at;
    let mut start = 0;
    while start < order.len() {
        let size = cells[rest].inner;
        let stacked = size.width >= size.height;
        let short = size.width.min(size.height);
        let scale = size.area() / left[start].0;
        let largest = outer[order[start]] * scale;
        let mut end = start;
        let mut strip_area = 0.0;
        let mut strip_target = 0.0;
        let mut worst = f64::INFINITY;
        while end < order.len() {
            let area = outer[order[end]] * scale;
            let next = worst_aspect(short, strip_area + area, largest, area);
            if end > start && next > worst {
                break;
            }
            worst = next;
            strip_area += area;
            strip_target += targets[order[end]];
            end += 1;
        }

        let part = |along: f64, across: f64| {
            let (width, height) = if stacked {
                (across, along)
            } else {
                (along, across)
            };
            Size { width, height }
        };
        let long = size.width.max(size.height);
        let last = end == order.len();
        let (strip, thickness) = if last {
            cells[rest].stacked = stacked;
            (rest, long)
        } else {
            cells[rest].stacked = !stacked;
            let filled = strip_area / scale + left[end].0;
            let thickness = long * (strip_area / scale / filled);
            cells.push(Cell {
                parent: rest,
                item: None,
                stacked,
                margin: Size::default(),
                target: strip_target,
                inner: part(short, thickness),
            });
            (cells.len() - 1, thickness)
        };
        for &id in &order[start..end] {
            let share = outer[id] * scale / strip_area;
            cells.push(Cell {
                parent: strip,
                item: Some(id),
                stacked: false,
                margin: Size::default(),
                target: targets[id],
                inner: part(short * share, thickness),
            });
        }
        if !last {
            cells.push(Cell {
                parent: rest,
                item: None,
                stacked: false,
                margin: Size::default(),
                target: left[end].1,
                inner: part(short, long * (left[end].0 / left[start].0)),
            });
            rest = cells.len() - 1;
        }
        start = end;
    }
}

/// The worst aspect ratio of the largest and the smallest rectangle in a strip
/// of length `side` and area `sum`.
fn worst_aspect(side: f64, sum: f64, largest: f64, smallest: f64) -> f64 {
    let thickness = sum / side;
    (largest / thickness / thickness).max(thickness / (smallest / thickness))
}

/// Moves the cuts until the area of every leaf is its target. When
/// [`MAX_STEPS`] steps are not enough, leaves the best sizes it found. Every
/// side is above 0 in each case.
fn solve(cells: &mut [Cell], frame: Size) {
    let leaves = leaves(cells);
    let least = least_sizes(cells);
    start(cells, &least, frame);
    let mut ratios: Vec<f64> = leaves
        .iter()
        .map(|&at| cells[at].inner.width / cells[at].inner.height)
        .collect();
    let mut best: Vec<Size> = cells.iter().map(|cell| cell.inner).collect();
    let mut best_error = worst_area_error(cells, &leaves);
    for _ in 0..MAX_STEPS {
        if best_error <= TOLERANCE {
            break;
        }
        step(cells, &leaves, &mut ratios, frame);
        if worst_area_error(cells, &leaves).is_finite() {
            align(cells, &least);
            let error = worst_area_error(cells, &leaves);
            if error < best_error {
                best_error = error;
                for (size, cell) in best.iter_mut().zip(&*cells) {
                    *size = cell.inner;
                }
            }
        }
    }
    for (cell, size) in cells.iter_mut().zip(best) {
        cell.inner = size;
    }
}

/// Moves every leaf to its tangent and takes the next aspect ratios from the
/// result.
fn step(cells: &mut [Cell], leaves: &[usize], ratios: &mut [f64], frame: Size) {
    let changes = tangent_changes(cells, leaves, ratios, frame.width / frame.height);
    for (cell, change) in cells.iter_mut().zip(changes) {
        cell.inner = cell.inner.plus(change);
    }
    for (&at, ratio) in leaves.iter().zip(ratios) {
        let Size { width, height } = cells[at].inner;
        match (width > 0.0, height > 0.0) {
            (true, true) => *ratio = width / height,
            (false, true) => *ratio /= STRIDE,
            (true, false) => *ratio *= STRIDE,
            (false, false) => {}
        }
    }
}

/// The index of each cell that holds no other cell.
fn leaves(cells: &[Cell]) -> Vec<usize> {
    let mut holds = vec![false; cells.len()];
    for cell in &cells[1..] {
        holds[cell.parent] = true;
    }
    (0..cells.len()).filter(|&at| !holds[at]).collect()
}

/// The room that the margins inside each cell need: the size of the cell when
/// every leaf in it has no area.
fn least_sizes(cells: &[Cell]) -> Vec<Size> {
    let mut least = vec![Size::default(); cells.len()];
    for at in (1..cells.len()).rev() {
        let outer = least[at].plus(cells[at].margin);
        let parent = cells[at].parent;
        let Size { width, height } = least[parent];
        least[parent] = if cells[parent].stacked {
            Size {
                width: width.max(outer.width),
                height: height + outer.height,
            }
        } else {
            Size {
                width: width + outer.width,
                height: height.max(outer.height),
            }
        };
    }
    least
}

/// Gives every cell a first size in which every side is above 0. Without
/// margins, this layout is the answer.
fn start(cells: &mut [Cell], least: &[Size], frame: Size) {
    // How much the frame grows, in parts of its size. The side that decides it
    // has exactly the size of the options to spare.
    let growth = (least[0].width / frame.width).max(least[0].height / frame.height);
    let spare = Size {
        width: frame.width + (frame.width * growth - least[0].width).max(0.0),
        height: frame.height + (frame.height * growth - least[0].height).max(0.0),
    };
    let targets: Vec<f64> = cells.iter().map(|cell| cell.target).collect();
    fill(cells, least, spare, &targets);
}

/// Makes the sizes of the cells agree again. A step from a distant start can
/// be far larger than the picture, and its rounding moves boxes off the edges
/// of their neighbours.
fn align(cells: &mut [Cell], least: &[Size]) {
    // Summed up from the leaves, because a difference between the size and the
    // least size of a group would lose the digits of a tiny leaf.
    let mut spare = vec![Size::default(); cells.len()];
    let mut along = vec![0.0_f64; cells.len()];
    let mut holds = vec![false; cells.len()];
    for at in (0..cells.len()).rev() {
        if !holds[at] {
            spare[at] = cells[at].inner;
        }
        if at == 0 {
            break;
        }
        let parent = cells[at].parent;
        holds[parent] = true;
        let outer = least[at].plus(cells[at].margin);
        // Across the parent, a part that needs the most room has the same
        // spare room as the parent.
        if cells[parent].stacked {
            along[at] = spare[at].height;
            spare[parent].height += spare[at].height;
            if outer.width >= least[parent].width {
                spare[parent].width = spare[at].width;
            }
        } else {
            along[at] = spare[at].width;
            spare[parent].width += spare[at].width;
            if outer.height >= least[parent].height {
                spare[parent].height = spare[at].height;
            }
        }
    }
    fill(cells, least, spare[0], &along);
}

/// Sizes every cell from the frame down: its least size, and a part of the
/// `spare` room of its parent in proportion to `along`.
///
/// The spare room stays apart from the least size on the way down, because it
/// can be tiny beside the margins.
fn fill(cells: &mut [Cell], least: &[Size], spare: Size, along: &[f64]) {
    let mut sum = vec![0.0_f64; cells.len()];
    for at in 1..cells.len() {
        sum[cells[at].parent] += along[at];
    }
    let mut spares = vec![spare; cells.len()];
    cells[0].inner = least[0].plus(spare);
    for at in 1..cells.len() {
        let parent = cells[at].parent;
        let outer = least[at].plus(cells[at].margin);
        let part = along[at] / sum[parent];
        let Size { width, height } = spares[parent];
        spares[at] = if cells[parent].stacked {
            Size {
                width: least[parent].width - outer.width + width,
                height: height * part,
            }
        } else {
            Size {
                width: width * part,
                height: least[parent].height - outer.height + height,
            }
        };
        cells[at].inner = least[at].plus(spares[at]);
    }
}

/// The change of every size that puts every leaf on its tangent: the line that
/// touches the curve `width * height = target` at the aspect ratio of the leaf.
///
/// Each cell obeys `width + slope * height = gain`, in changes. A row adds the
/// slopes and the gains of its parts. A stack does the same with the two axes
/// exchanged. A margin changes neither.
fn tangent_changes(cells: &[Cell], leaves: &[usize], ratios: &[f64], aspect: f64) -> Vec<Size> {
    let mut slope = vec![0.0_f64; cells.len()];
    let mut gain = vec![0.0_f64; cells.len()];
    for (&at, &ratio) in leaves.iter().zip(ratios) {
        let Size { width, height } = cells[at].inner;
        slope[at] = ratio;
        gain[at] = 2.0 * cells[at].target.sqrt() * ratio.sqrt() - width - ratio * height;
    }
    for at in (0..cells.len()).rev() {
        if cells[at].stacked {
            slope[at] = 1.0 / slope[at];
            gain[at] *= slope[at];
        }
        if at > 0 {
            let parent = cells[at].parent;
            if cells[parent].stacked {
                slope[parent] += 1.0 / slope[at];
                gain[parent] += gain[at] / slope[at];
            } else {
                slope[parent] += slope[at];
                gain[parent] += gain[at];
            }
        }
    }

    let mut change = vec![Size::default(); cells.len()];
    // The frame also takes back what rounding did to its aspect ratio.
    let lack = aspect * cells[0].inner.height - cells[0].inner.width;
    let height = (gain[0] - lack) / (aspect + slope[0]);
    change[0] = Size {
        width: aspect * height + lack,
        height,
    };
    for at in 1..cells.len() {
        let Size { width, height } = change[cells[at].parent];
        change[at] = if cells[cells[at].parent].stacked {
            Size {
                width,
                height: (gain[at] - width) / slope[at],
            }
        } else {
            Size {
                width: gain[at] - slope[at] * height,
                height,
            }
        };
    }
    change
}

/// How far the worst leaf is from its target: the larger of the two over the
/// smaller, less 1. Infinite when a side is not above 0.
fn worst_area_error(cells: &[Cell], leaves: &[usize]) -> f64 {
    leaves.iter().fold(0.0, |worst, &at| {
        let size = cells[at].inner;
        if size.width > 0.0 && size.height > 0.0 {
            let ratio = size.area() / cells[at].target;
            worst.max(ratio.max(1.0 / ratio) - 1.0)
        } else {
            f64::INFINITY
        }
    })
}

/// Turns the sizes of the cells into boxes.
fn place(cells: &[Cell], pad: f64, title: f64, rects: &mut [Option<Rect>]) {
    // Where the next part of each cell goes.
    let mut next = vec![(0.0_f64, 0.0_f64); cells.len()];
    for (at, cell) in cells.iter().enumerate() {
        let (x, y) = next[cell.parent];
        let size = cell.inner.plus(cell.margin);
        if at > 0 {
            if cells[cell.parent].stacked {
                next[cell.parent].1 += size.height;
            } else {
                next[cell.parent].0 += size.width;
            }
        }
        let Some(id) = cell.item else {
            next[at] = (x, y);
            continue;
        };
        next[at] = (x + pad, y + title);
        rects[id] = Some(Rect {
            x,
            y,
            width: size.width,
            height: size.height,
        });
    }
}

/// The worst relative difference between the part of the area and the part of
/// the weight that a leaf has. Infinite when the numbers of the layout are too
/// far apart to give one.
fn worst_share_error(items: &[Item], tree: &Tree, rects: &[Option<Rect>]) -> f64 {
    let leaves: Vec<(f64, f64)> = rects
        .iter()
        .enumerate()
        .filter(|&(id, _)| tree.active_children[id].is_empty())
        .filter_map(|(id, rect)| {
            rect.map(|r| (r.width * r.height, items[id].weight / tree.largest))
        })
        .collect();
    let area: f64 = leaves.iter().map(|leaf| leaf.0).sum();
    let weight: f64 = leaves.iter().map(|leaf| leaf.1).sum();
    leaves.iter().fold(0.0, |worst, leaf| {
        let error = ((leaf.0 / area) / (leaf.1 / weight) - 1.0).abs();
        if error.is_nan() {
            f64::INFINITY
        } else {
            worst.max(error)
        }
    })
}
