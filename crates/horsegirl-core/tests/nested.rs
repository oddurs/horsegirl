//! The nested solver on fixed and generated trees: area accuracy, containment,
//! no overlap and determinism.

use horsegirl_core::layout::nested::{self, Item, Options};
use horsegirl_core::model::lower;
use horsegirl_core::overlap::overlaps;
use horsegirl_core::scene::{self, Placement, Rect};
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;

const SLACK: f64 = 1e-6;
/// The acceptance bound: every leaf area stays within 2 percent of its share
/// of the total weight.
const MAX_ERROR: f64 = 0.02;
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

fn is_leaf(items: &[Item], id: usize) -> bool {
    items.iter().all(|item| item.parent != Some(id))
}

fn share(a: Rect, b: Rect) -> bool {
    let wide = (a.x + a.width).min(b.x + b.width) - a.x.max(b.x);
    let high = (a.y + a.height).min(b.y + b.height) - a.y.max(b.y);
    wide > 0.01 && high > 0.01
}

fn within_chain(items: &[Item], mut inner: usize, outer: usize) -> bool {
    while let Some(parent) = items[inner].parent {
        if parent == outer {
            return true;
        }
        inner = parent;
    }
    false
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

    // No two non-nested boxes overlap.
    for (i, a) in rects.iter().enumerate() {
        let Some(a) = *a else { continue };
        for (j, b) in rects.iter().enumerate().skip(i + 1) {
            let Some(b) = *b else { continue };
            let nested = within_chain(items, i, j) || within_chain(items, j, i);
            if !nested && share(a, b) {
                return Some(format!("items {i} ({a:?}) and {j} ({b:?}) overlap"));
            }
        }
    }

    // Leaf area proportions are within MAX_ERROR (2%) of weight proportions.
    let mut total_weight = 0.0;
    let mut total_area = 0.0;
    for (id, item) in items.iter().enumerate() {
        if is_leaf(items, id) && item.weight.is_finite() && item.weight > 0.0 {
            let Some(r) = rects[id] else {
                return Some(format!("weighted leaf {id} was not placed"));
            };
            total_weight += item.weight;
            total_area += r.width * r.height;
        }
    }
    if total_weight > 0.0 {
        for (id, item) in items.iter().enumerate() {
            if is_leaf(items, id) && item.weight.is_finite() && item.weight > 0.0 {
                let r = rects[id].expect("checked above");
                let actual = (r.width * r.height) / total_area;
                let expected = item.weight / total_weight;
                let rel = (actual / expected - 1.0).abs();
                if rel > MAX_ERROR {
                    return Some(format!(
                        "leaf {id}: area share {actual:.6} vs weight share {expected:.6} (rel error {:.4}%)",
                        rel * 100.0
                    ));
                }
            }
        }
    }

    None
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
fn deeply_nested_groups_and_top_level_leaves_hold_two_percent_accuracy() {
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
fn extreme_weight_ratio_inside_a_group_stays_within_two_percent() {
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
