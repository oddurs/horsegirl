//! The nested solver on fixed and generated trees: area accuracy, containment,
//! no overlap and determinism.

use horsegirl_core::layout::nested::{self, Item, Options};
use horsegirl_core::model::lower;
use horsegirl_core::overlap::overlaps;
use horsegirl_core::scene::{self, Placement, Rect};
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;

const SLACK: f64 = 1e-6;
/// The bound of the solver: every leaf area stays within 0.0001 percent of its
/// share of the total weight. The backlog item asks for 2 percent.
const MAX_ERROR: f64 = 1e-6;
const ROUNDS: u32 = 500;
const STYLE: Style = Style { size: 14.0 };

/// A deterministic run of numbers, each below `below`.
fn generated(seed: u32) -> impl FnMut(usize) -> usize {
    let mut state = seed;
    move |below| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 16) as usize % below
    }
}

/// Builds a random tree of groups and leaves with varied weights, including
/// skewed ratios, zero-weight leaves and empty groups.
fn random_tree(seed: u32) -> Vec<Item> {
    let mut next = generated(seed);
    let groups = 1 + next(8);
    let mut items = Vec::new();
    // Create groups; each may sit at the top or inside an earlier group.
    for g in 0..groups {
        let parent = if g == 0 || next(3) == 0 {
            None
        } else {
            Some(next(g))
        };
        items.push(Item {
            parent,
            weight: 0.0,
        });
    }
    // Add leaves: some at the top, some inside groups, with varied weights.
    let leaves = 2 + next(24);
    for _ in 0..leaves {
        let parent = if next(4) == 0 {
            None
        } else {
            Some(next(groups))
        };
        let weight = match next(10) {
            0 => 0.0,
            1 => 1.0,
            2..=4 => f64::from(u32::try_from(1 + next(10)).expect("small")),
            5..=7 => f64::from(u32::try_from(10 + next(100)).expect("small")),
            _ => f64::from(u32::try_from(100 + next(1000)).expect("small")),
        };
        items.push(Item { parent, weight });
    }
    items
}

fn share(a: Rect, b: Rect) -> bool {
    let wide = (a.x + a.width).min(b.x + b.width) - a.x.max(b.x);
    let high = (a.y + a.height).min(b.y + b.height) - a.y.max(b.y);
    wide > 0.01 && high > 0.01
}

/// Checks every geometric invariant of a nested layout and returns the first
/// fault found, if any.
fn check_invariants(items: &[Item], options: &Options, rects: &[Option<Rect>]) -> Option<String> {
    if rects.len() != items.len() {
        return Some(format!(
            "rect count {} != item count {}",
            rects.len(),
            items.len()
        ));
    }

    let pad = options.group_pad.max(0.0);
    let title = options.group_title.max(0.0);

    // Every placed box has positive finite size and non-negative origin.
    for (id, rect) in rects.iter().enumerate() {
        let Some(r) = *rect else { continue };
        if !(r.x.is_finite()
            && r.y.is_finite()
            && r.width.is_finite()
            && r.height.is_finite()
            && r.x >= -SLACK
            && r.y >= -SLACK
            && r.width > 0.0
            && r.height > 0.0)
        {
            return Some(format!("item {id} has invalid rect {r:?}"));
        }
    }

    // Every placed child lies inside the padded interior of its parent.
    for (id, item) in items.iter().enumerate() {
        let (Some(child), Some(parent_id)) = (rects[id], item.parent) else {
            continue;
        };
        let Some(parent) = rects[parent_id] else {
            return Some(format!(
                "child {id} is placed but parent {parent_id} is None"
            ));
        };
        let inside = child.x >= parent.x + pad - SLACK
            && child.y >= parent.y + title - SLACK
            && child.x + child.width <= parent.x + parent.width - pad + SLACK
            && child.y + child.height <= parent.y + parent.height - pad + SLACK;
        if !inside {
            return Some(format!(
                "child {id} ({child:?}) escapes parent {parent_id} ({parent:?})"
            ));
        }
    }

    // No two siblings overlap. Every child is inside its parent, so no other
    // two boxes that are not nested can overlap. Sorted by the left edge, so a
    // box meets only the boxes that start before it ends.
    let mut placed: Vec<(Option<usize>, usize, Rect)> = rects
        .iter()
        .enumerate()
        .filter_map(|(id, rect)| rect.map(|r| (items[id].parent, id, r)))
        .collect();
    placed.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.x.total_cmp(&b.2.x)));
    for (index, &(parent, i, a)) in placed.iter().enumerate() {
        for &(_, j, b) in placed[index + 1..]
            .iter()
            .take_while(|next| next.0 == parent && next.2.x < a.x + a.width)
        {
            if share(a, b) {
                return Some(format!("items {i} ({a:?}) and {j} ({b:?}) overlap"));
            }
        }
    }

    // The picture has the aspect ratio of the options.
    let edge = |far: fn(&Rect) -> f64| rects.iter().flatten().map(far).fold(0.0, f64::max);
    let (width, height) = (edge(|r| r.x + r.width), edge(|r| r.y + r.height));
    if height > 0.0 && (width / height * options.height / options.width - 1.0).abs() > 1e-6 {
        return Some(format!("the picture is {width} by {height}"));
    }

    // Leaf areas are in proportion to the weights. The largest weight divides
    // the others first, so a sum cannot overflow.
    let mut leaf = vec![true; items.len()];
    for item in items {
        if let Some(parent) = item.parent {
            leaf[parent] = false;
        }
    }
    let weighted: Vec<usize> = (0..items.len())
        .filter(|&id| leaf[id] && items[id].weight.is_finite() && items[id].weight > 0.0)
        .collect();
    let largest = weighted
        .iter()
        .map(|&id| items[id].weight)
        .fold(0.0, f64::max);
    let mut total_weight = 0.0;
    let mut total_area = 0.0;
    for &id in &weighted {
        let Some(r) = rects[id] else {
            return Some(format!("weighted leaf {id} was not placed"));
        };
        total_weight += items[id].weight / largest;
        total_area += r.width * r.height;
    }
    for &id in &weighted {
        let r = rects[id].expect("checked above");
        let actual = (r.width * r.height) / total_area;
        let expected = items[id].weight / largest / total_weight;
        let error = (actual / expected - 1.0).abs();
        if error.is_nan() || error > MAX_ERROR {
            return Some(format!(
                "leaf {id}: area share {actual:e} and weight share {expected:e} (error {:.6}%)",
                error * 100.0
            ));
        }
    }

    None
}

fn group(parent: Option<usize>) -> Item {
    Item {
        parent,
        weight: 0.0,
    }
}

fn leaf(parent: Option<usize>, weight: f64) -> Item {
    Item { parent, weight }
}

/// Lays out `items`, checks every invariant, and checks that the layout states
/// an error inside the bound.
fn fault(items: &[Item]) -> Option<String> {
    let result = nested::layout(items, &Options::PIXELS);
    check_invariants(items, &Options::PIXELS, &result.rects).or_else(|| {
        (result.error.is_nan() || result.error > MAX_ERROR)
            .then(|| format!("the layout states an error of {}", result.error))
    })
}

#[test]
fn empty_and_unweighted_inputs_place_nothing() {
    assert_eq!(nested::layout(&[], &Options::PIXELS).rects, []);

    let items = [
        Item {
            parent: None,
            weight: 0.0,
        },
        Item {
            parent: Some(0),
            weight: -5.0,
        },
        Item {
            parent: Some(0),
            weight: f64::NAN,
        },
        Item {
            parent: Some(0),
            weight: f64::INFINITY,
        },
    ];
    let result = nested::layout(&items, &Options::PIXELS);
    assert_eq!(result.rects, vec![None; items.len()]);
}

#[test]
fn single_leaf_fills_the_frame() {
    let items = [Item {
        parent: None,
        weight: 42.0,
    }];
    let result = nested::layout(&items, &Options::PIXELS);
    let rect = result.rects[0].expect("the leaf is placed");
    assert_eq!(
        rect,
        Rect {
            x: 0.0,
            y: 0.0,
            width: Options::PIXELS.width,
            height: Options::PIXELS.height,
        }
    );
}

#[test]
fn flat_items_match_proportions_and_fill_frame() {
    let items = [
        Item {
            parent: None,
            weight: 600.0,
        },
        Item {
            parent: None,
            weight: 600.0,
        },
        Item {
            parent: None,
            weight: 400.0,
        },
        Item {
            parent: None,
            weight: 300.0,
        },
        Item {
            parent: None,
            weight: 200.0,
        },
        Item {
            parent: None,
            weight: 200.0,
        },
        Item {
            parent: None,
            weight: 100.0,
        },
    ];
    let result = nested::layout(&items, &Options::PIXELS);
    assert_eq!(
        check_invariants(&items, &Options::PIXELS, &result.rects),
        None
    );

    let area: f64 = result
        .rects
        .iter()
        .flatten()
        .map(|r| r.width * r.height)
        .sum();
    let expected = Options::PIXELS.width * Options::PIXELS.height;
    assert!((area - expected).abs() < 1e-6);
}

#[test]
fn deeply_nested_groups_and_top_level_leaves_keep_their_proportions() {
    // 0: RootA (group)
    //   1: SubA (group)
    //     2: DeepA (group)
    //       3: Leaf1 (10)
    //       4: Leaf2 (30)
    //     5: Leaf3 (60)
    // 6: RootB (group)
    //   7: Leaf4 (400)
    //   8: Leaf5 (100)
    // 9: TopLeaf (400)
    let items = [
        Item {
            parent: None,
            weight: 0.0,
        },
        Item {
            parent: Some(0),
            weight: 0.0,
        },
        Item {
            parent: Some(1),
            weight: 0.0,
        },
        Item {
            parent: Some(2),
            weight: 10.0,
        },
        Item {
            parent: Some(2),
            weight: 30.0,
        },
        Item {
            parent: Some(1),
            weight: 60.0,
        },
        Item {
            parent: None,
            weight: 0.0,
        },
        Item {
            parent: Some(6),
            weight: 400.0,
        },
        Item {
            parent: Some(6),
            weight: 100.0,
        },
        Item {
            parent: None,
            weight: 400.0,
        },
    ];
    let result = nested::layout(&items, &Options::PIXELS);
    assert_eq!(
        check_invariants(&items, &Options::PIXELS, &result.rects),
        None
    );
}

#[test]
fn extreme_weight_ratio_inside_a_group_keeps_its_proportion() {
    // One huge top-level leaf (1000) beside a small group holding a tiny leaf (1).
    let items = [
        Item {
            parent: None,
            weight: 1000.0,
        },
        Item {
            parent: None,
            weight: 0.0,
        },
        Item {
            parent: Some(1),
            weight: 1.0,
        },
    ];
    let result = nested::layout(&items, &Options::PIXELS);
    assert_eq!(
        check_invariants(&items, &Options::PIXELS, &result.rects),
        None
    );
}

#[test]
fn empty_group_is_not_placed_alongside_weighted_groups() {
    let items = [
        Item {
            parent: None,
            weight: 0.0,
        }, // 0: empty group
        Item {
            parent: Some(0),
            weight: 0.0,
        }, // 1: unweighted child
        Item {
            parent: None,
            weight: 0.0,
        }, // 2: weighted group
        Item {
            parent: Some(2),
            weight: 50.0,
        }, // 3: leaf
        Item {
            parent: Some(2),
            weight: 50.0,
        }, // 4: leaf
    ];
    let result = nested::layout(&items, &Options::PIXELS);
    assert!(result.rects[0].is_none());
    assert!(result.rects[1].is_none());
    assert!(result.rects[2].is_some());
    assert_eq!(
        check_invariants(&items, &Options::PIXELS, &result.rects),
        None
    );
}

#[test]
fn five_hundred_generated_trees_hold_all_invariants_and_determinism() {
    let mut faults = Vec::new();
    for seed in 0..ROUNDS {
        let items = random_tree(seed);
        let first = nested::layout(&items, &Options::PIXELS);
        let second = nested::layout(&items, &Options::PIXELS);
        if first != second {
            faults.push(format!("seed {seed}: non-deterministic output"));
            continue;
        }
        if let Some(fault) = check_invariants(&items, &Options::PIXELS, &first.rects) {
            faults.push(format!("seed {seed}: {fault}"));
        }
    }
    assert_eq!(faults, Vec::<String>::new());
}

#[test]
fn thin_groups_beside_a_huge_leaf_keep_their_proportions() {
    let five = [
        group(None),
        group(None),
        leaf(Some(1), 1.0),
        leaf(Some(0), 60.0),
        leaf(None, 500_000.0),
    ];
    assert_eq!(fault(&five), None);
    // The strip of the group and the leaf of 2000 is only just wider than the
    // padding.
    let four = [
        group(None),
        leaf(Some(0), 1.0),
        leaf(None, 2000.0),
        leaf(None, 800_000.0),
    ];
    assert_eq!(fault(&four), None);
    let three_leaves = [
        group(None),
        group(None),
        leaf(Some(0), 1.0),
        leaf(Some(1), 10.0),
        leaf(None, 20_000.0),
    ];
    assert_eq!(fault(&three_leaves), None);
}

#[test]
fn generated_trees_that_once_missed_the_bound_hold_it() {
    for seed in [17160, 96546] {
        assert_eq!(fault(&random_tree(seed)), None, "seed {seed}");
    }
}

#[test]
fn many_groups_of_one_leaf_keep_their_proportions() {
    for count in [500_u32, 10_000] {
        let mut items = Vec::new();
        for index in 0..count {
            items.push(group(None));
            let parent = items.len() - 1;
            items.push(leaf(Some(parent), f64::from(1 + index * 7919 % 997)));
        }
        assert_eq!(fault(&items), None, "{count} groups");
    }
}

#[test]
fn a_deep_chain_with_a_leaf_at_each_level_keeps_its_proportions() {
    for depth in [100_u32, 1000] {
        let mut items = vec![group(None)];
        for level in 1..depth {
            items.push(group(Some(level as usize - 1)));
        }
        for level in 0..depth {
            items.push(leaf(Some(level as usize), f64::from(1 + level)));
        }
        assert_eq!(fault(&items), None, "depth {depth}");
    }
}

#[test]
fn weights_at_the_limits_of_the_number_format_get_boxes() {
    for weight in [5e-324, 1e-310, f64::MIN_POSITIVE, 1e300, f64::MAX] {
        assert_eq!(fault(&[leaf(None, weight)]), None, "one of {weight:e}");
        let flat = [leaf(None, weight), leaf(None, weight)];
        assert_eq!(fault(&flat), None, "two of {weight:e}");
        let grouped = [group(None), leaf(Some(0), weight), leaf(Some(0), weight)];
        assert_eq!(fault(&grouped), None, "a group of {weight:e}");
    }
}

#[test]
fn a_leaf_too_small_to_draw_to_scale_gets_a_box_and_a_stated_error() {
    for small in [1e-40, 5e-324] {
        let items = [leaf(None, 1.0), group(None), leaf(Some(1), small)];
        let result = nested::layout(&items, &Options::PIXELS);
        for rect in &result.rects {
            let r = rect.expect("every item has a box");
            assert!(r.width > 0.0 && r.height > 0.0 && (r.width * r.height).is_finite());
        }
        assert!(result.error > MAX_ERROR, "{small:e}: {}", result.error);
    }
    // At the ratio that the solver promises, the bound holds.
    let items = [leaf(None, 1.0), group(None), leaf(Some(1), 1e-30)];
    assert_eq!(fault(&items), None);
}

#[test]
fn large_trees_with_skewed_weights_hold_all_invariants() {
    let mut next = generated(12);
    for round in 0..20 {
        let mut items = vec![group(None)];
        for id in 1..500 {
            let parent = (next(5) > 0).then(|| next(id));
            items.push(group(parent));
        }
        for parent in 0..500 {
            let power = i32::try_from(next(12)).expect("small");
            items.push(leaf(Some(parent), 10_f64.powi(power)));
        }
        assert_eq!(fault(&items), None, "round {round}");
    }
}

#[test]
fn small_trees_with_skewed_weights_hold_all_invariants() {
    // The largest power of ten of a weight, and how many trees to try.
    for (powers, rounds) in [(6, 30_000), (15, 10_000), (30, 10_000)] {
        let mut next = generated(powers);
        for round in 0..rounds {
            let groups = 1 + next(4);
            let mut items = vec![group(None)];
            for id in 1..groups {
                let parent = (next(2) == 0).then(|| next(id));
                items.push(group(parent));
            }
            for _ in 0..2 + next(7) {
                let parent = Some(next(groups + 1)).filter(|&id| id < groups);
                let digit = u32::try_from(1 + next(9)).expect("small");
                let power = i32::try_from(next(powers as usize)).expect("small");
                items.push(leaf(parent, f64::from(digit) * 10_f64.powi(power)));
            }
            let found = fault(&items);
            assert_eq!(found, None, "powers {powers}, round {round}: {items:?}");
        }
    }
}

#[test]
fn scene_built_from_nested_layout_has_no_overlap() {
    let source = "\
Core {
  Parser { lines: 1200 }
  Lexer { lines: 400 }
  Model { lines: 800 }
}
Render {
  SVG { lines: 600 }
  Terminal { lines: 500 }
}
";
    let model = lower(&parse(source).tree);
    let items: Vec<Item> = model
        .things
        .iter()
        .map(|thing| {
            let weight = thing
                .facts
                .iter()
                .find(|f| f.key == "lines")
                .and_then(|f| f.value.parse::<f64>().ok())
                .unwrap_or(0.0);
            Item {
                parent: thing.parent,
                weight,
            }
        })
        .collect();
    let result = nested::layout(&items, &Options::PIXELS);
    assert_eq!(
        check_invariants(&items, &Options::PIXELS, &result.rects),
        None
    );

    let placement = Placement {
        things: result.rects,
        ..Placement::default()
    };
    let scene = scene::build(&model, &placement, STYLE);
    let found = overlaps(&scene);
    assert!(
        found.is_empty(),
        "unexpected overlaps: {:?}",
        found.iter().map(|o| o.describe(&scene)).collect::<Vec<_>>()
    );
}

#[test]
#[should_panic(expected = "an item names a parent that is not in the list")]
fn out_of_bounds_parent_panics() {
    let _ = nested::layout(
        &[Item {
            parent: Some(3),
            weight: 10.0,
        }],
        &Options::PIXELS,
    );
}

#[test]
#[should_panic(expected = "a group holds itself")]
fn cyclic_parents_panic() {
    let _ = nested::layout(
        &[
            Item {
                parent: Some(1),
                weight: 10.0,
            },
            Item {
                parent: Some(0),
                weight: 10.0,
            },
        ],
        &Options::PIXELS,
    );
}
