//! `lens::NamedSeed`: a seed keyed by name so that it maps across versions of
//! a file, survives index changes, drops entries whose kind changed, and
//! rejects seeds from another lens or unit.

use std::collections::BTreeMap;

use horsegirl_core::layout::{self, Options};
use horsegirl_core::lens::{
    self, FLOW, LANES, LinkKey, NamedSeed, RINGS, SEAMS, SEQUENCE, SeedUnit,
};
use horsegirl_core::model::{Link, Model, lower};
use horsegirl_core::overlap::overlaps;
use horsegirl_core::scene::{Role, Unit};
use horsegirl_core::syntax::parse;
use horsegirl_core::terminal;
use horsegirl_core::text::Style;

const STYLE: Style = Style { size: 14.0 };
const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");

const UNITS: [(&str, Unit, Options); 2] = [
    ("px", Unit::Px(STYLE), Options::PIXELS),
    ("cells", Unit::Cell, Options::CELLS),
];

fn model(source: &str) -> Model {
    lower(&parse(source).tree)
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn every_corpus_horse_file_round_trips_its_named_seed() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus/horse");
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "horse"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "corpus/horse has files");

    for path in &paths {
        let name = path.file_name().unwrap().to_string_lossy();
        let source = std::fs::read_to_string(path).unwrap();
        let m = model(&source);
        for (unit_name, unit, options) in UNITS {
            let bound = lens::bind_in(&m, &FLOW, unit);
            let picture = layout::layout(&bound.graph, &options, None);
            let named = NamedSeed::from_seed(&m, &bound, &FLOW, unit, &picture.seed);
            let mapped = named
                .map(&m, &bound, &FLOW, unit)
                .expect("same lens and unit maps");
            assert_eq!(mapped, picture.seed, "{name} ({unit_name}) direct");

            let (scene, drawn_seed) = lens::draw_in(&m, &FLOW, None, None, unit, None);
            let drawn_seed = drawn_seed.expect("flow returns a NamedSeed");
            let folded = lens::fold(&m, &lens::folds(&m, &FLOW, None).all());
            let folded_bound = lens::bind_in(&folded, &FLOW, unit);
            let folded_picture = layout::layout(&folded_bound.graph, &options, None);
            let folded_mapped = drawn_seed
                .map(&folded, &folded_bound, &FLOW, unit)
                .expect("same lens and unit maps");
            assert_eq!(
                folded_mapped, folded_picture.seed,
                "{name} ({unit_name}) folded"
            );

            let (again_scene, again_seed) =
                lens::draw_in(&m, &FLOW, None, None, unit, Some(&drawn_seed));
            assert_eq!(again_scene, scene, "{name} ({unit_name}) re-drawn scene");
            assert_eq!(
                again_seed.as_ref(),
                Some(&drawn_seed),
                "{name} ({unit_name}) re-drawn seed"
            );
        }
    }
}

#[cfg(not(target_family = "wasm"))]
fn assert_mapped_matches(
    after: &Model,
    bound: &lens::Bound,
    named: &NamedSeed,
    mapped: &layout::Seed,
    label: &str,
) {
    for (i, &thing) in bound.nodes.iter().enumerate() {
        let name = &after.things[thing].name;
        assert_eq!(
            mapped.nodes[i],
            named.nodes.get(name).copied(),
            "{label} node {name}"
        );
    }
    for (g, &thing) in bound.groups.iter().enumerate() {
        let name = &after.things[thing].name;
        assert_eq!(
            mapped.groups[g],
            named.groups.get(name).copied(),
            "{label} group {name}"
        );
    }
    let mut seen: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for (l, &id) in bound.links.iter().enumerate() {
        let link = &after.links[id];
        let from = after.things[link.from].name.as_str();
        let to = after.things[link.to].name.as_str();
        let place = seen.entry((from, to)).or_insert(0);
        *place += 1;
        let key = LinkKey {
            from: from.to_owned(),
            to: to.to_owned(),
            place: *place,
        };
        if let Some(entry) = named.links.get(&key) {
            assert_eq!(
                mapped.bends[l].as_ref(),
                Some(&entry.bends),
                "{label} link {key:?}"
            );
            assert_eq!(mapped.ports[l], entry.ports);
        } else {
            assert_eq!(mapped.bends[l], None, "{label} new link {key:?}");
            assert_eq!(mapped.ports[l], [None, None]);
        }
    }
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn every_recorded_edit_maps_shared_things_and_leaves_new_things_none() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/edits");
    let chains = ["checkout", "compiler", "platform", "drizzle"];
    let mut edit_count = 0;

    for chain in chains {
        for step in 0..5 {
            edit_count += 1;
            let before_source =
                std::fs::read_to_string(format!("{root}/{chain}/v{step}.horse")).unwrap();
            let after_source =
                std::fs::read_to_string(format!("{root}/{chain}/v{}.horse", step + 1)).unwrap();
            let before = model(&before_source);
            let after = model(&after_source);

            for (unit_name, unit, _) in UNITS {
                let (_, named) = lens::draw_in(&before, &FLOW, None, None, unit, None);
                let named = named.expect("flow returns a NamedSeed");
                let after_folded = lens::fold(&after, &lens::folds(&after, &FLOW, None).all());
                let bound = lens::bind_in(&after_folded, &FLOW, unit);
                let mapped = named
                    .map(&after_folded, &bound, &FLOW, unit)
                    .expect("same lens and unit maps");
                let label = format!("{chain} v{step}->v{} ({unit_name})", step + 1);
                assert_mapped_matches(&after_folded, &bound, &named, &mapped, &label);

                let same_entries = bound.nodes.len() == named.nodes.len()
                    && mapped.nodes.iter().all(Option::is_some)
                    && bound.groups.len() == named.groups.len()
                    && mapped.groups.iter().all(Option::is_some)
                    && bound.links.len() == named.links.len()
                    && mapped.bends.iter().all(Option::is_some);
                assert_eq!(mapped.complete, same_entries, "{label} complete");
            }

            // Also verify unfolded mapping directly (without budget folding),
            // where only checkout v1 -> v2 (the label-only edit) is complete.
            for (unit_name, unit, options) in UNITS {
                let bound_before = lens::bind_in(&before, &FLOW, unit);
                let picture = layout::layout(&bound_before.graph, &options, None);
                let named =
                    NamedSeed::from_seed(&before, &bound_before, &FLOW, unit, &picture.seed);
                let bound_after = lens::bind_in(&after, &FLOW, unit);
                let mapped = named
                    .map(&after, &bound_after, &FLOW, unit)
                    .expect("same lens and unit maps");
                let label = format!("{chain} v{step}->v{} ({unit_name}) unfolded", step + 1);
                assert_mapped_matches(&after, &bound_after, &named, &mapped, &label);
                let expected_complete = chain == "checkout" && step == 1;
                assert_eq!(mapped.complete, expected_complete, "{label} complete");
            }
        }
    }
    assert_eq!(edit_count, 20);
}

#[test]
fn folding_a_group_at_depth_one_gives_it_no_node_seed_and_still_draws() {
    let checkout = model(CHECKOUT);
    let services_parts: Vec<String> = checkout
        .parts(checkout.find("Services").unwrap())
        .iter()
        .map(|&id| checkout.things[id].name.clone())
        .collect();
    assert!(!services_parts.is_empty(), "Services has parts");

    for (unit_name, unit, _) in UNITS {
        let (_, unfolded_seed) = lens::draw_in(&checkout, &FLOW, None, None, unit, None);
        let unfolded_seed = unfolded_seed.expect("flow returns a NamedSeed");
        assert!(unfolded_seed.groups.contains_key("Services"), "{unit_name}");
        assert!(!unfolded_seed.nodes.contains_key("Services"), "{unit_name}");

        let folded = lens::fold(&checkout, &lens::folds(&checkout, &FLOW, Some(1)).all());
        let bound_folded = lens::bind_in(&folded, &FLOW, unit);
        let mapped_folded = unfolded_seed
            .map(&folded, &bound_folded, &FLOW, unit)
            .expect("same lens and unit maps");
        let services_node = bound_folded
            .nodes
            .iter()
            .position(|&id| folded.things[id].name == "Services")
            .expect("Services is a node when folded at depth 1");
        assert_eq!(mapped_folded.nodes[services_node], None, "{unit_name}");
        assert!(!mapped_folded.complete, "{unit_name}");

        let (folded_scene, folded_seed) =
            lens::draw_in(&checkout, &FLOW, Some(1), None, unit, Some(&unfolded_seed));
        let folded_seed = folded_seed.expect("flow returns a NamedSeed");
        if matches!(unit, Unit::Px(_)) {
            assert!(
                overlaps(&folded_scene).is_empty(),
                "{unit_name}: {:?}",
                overlaps(&folded_scene)
            );
        } else {
            let text = terminal::draw(
                &folded_scene,
                terminal::Options {
                    charset: terminal::Charset::Ascii,
                    width: 300,
                },
            );
            assert!(text.is_ok(), "{unit_name}: {text:?}");
        }
        assert!(
            folded_scene
                .shapes
                .iter()
                .any(|s| s.role == Role::Thing && s.of == ["Services"]),
            "{unit_name}"
        );
        assert!(folded_seed.nodes.contains_key("Services"), "{unit_name}");

        // Opening the group again gives no group seed to Services and no node
        // seed to the things inside it.
        let bound_open = lens::bind_in(&checkout, &FLOW, unit);
        let mapped_open = folded_seed
            .map(&checkout, &bound_open, &FLOW, unit)
            .expect("same lens and unit maps");
        let services_group = bound_open
            .groups
            .iter()
            .position(|&id| checkout.things[id].name == "Services")
            .expect("Services is a group when open");
        assert_eq!(mapped_open.groups[services_group], None, "{unit_name}");
        for part in &services_parts {
            let idx = bound_open
                .nodes
                .iter()
                .position(|&id| checkout.things[id].name == *part)
                .expect("part is a node");
            assert_eq!(mapped_open.nodes[idx], None, "{unit_name}: {part}");
        }
        let (reopened_scene, _) =
            lens::draw_in(&checkout, &FLOW, None, None, unit, Some(&folded_seed));
        if matches!(unit, Unit::Px(_)) {
            assert!(overlaps(&reopened_scene).is_empty(), "{unit_name}");
        } else {
            assert!(!reopened_scene.shapes.is_empty(), "{unit_name}");
        }
    }
}

#[test]
fn two_links_between_the_same_things_map_to_their_own_earlier_bends() {
    // `lower` merges repeated `A -> B` lines into one link with two labels, so
    // push the second `A -> B` link onto the model directly.
    let mut before = model("A -> X\nX -> B\nA -> B: first\n");
    let (a, b) = (before.find("A").unwrap(), before.find("B").unwrap());
    before.links.push(Link {
        from: a,
        to: b,
        labels: vec!["second".to_owned()],
        span: 0..0,
        guess: false,
        evidence: Vec::new(),
        facts: Vec::new(),
    });

    let mut after = model("Z -> A\nA -> X\nX -> B\nA -> B: first\n");
    let (a2, b2) = (after.find("A").unwrap(), after.find("B").unwrap());
    after.links.push(Link {
        from: a2,
        to: b2,
        labels: vec!["second".to_owned()],
        span: 0..0,
        guess: false,
        evidence: Vec::new(),
        facts: Vec::new(),
    });

    let shorter = model("A -> X\nX -> B\nA -> B: first\n");

    let key1 = LinkKey {
        from: "A".to_owned(),
        to: "B".to_owned(),
        place: 1,
    };
    let key2 = LinkKey {
        from: "A".to_owned(),
        to: "B".to_owned(),
        place: 2,
    };

    for (unit_name, unit, _) in UNITS {
        let (_, named) = lens::draw_in(&before, &FLOW, None, None, unit, None);
        let named = named.expect("flow returns a NamedSeed");
        let bends1 = &named.links[&key1].bends;
        let bends2 = &named.links[&key2].bends;
        assert!(!bends1.is_empty(), "{unit_name}: first A -> B has a bend");
        assert!(!bends2.is_empty(), "{unit_name}: second A -> B has a bend");
        assert_ne!(
            bends1, bends2,
            "{unit_name}: the two A -> B links have distinct bends"
        );

        let bound_after = lens::bind_in(&after, &FLOW, unit);
        let mapped = named
            .map(&after, &bound_after, &FLOW, unit)
            .expect("same lens and unit maps");
        let ab_links: Vec<usize> = bound_after
            .links
            .iter()
            .enumerate()
            .filter(|&(_, &id)| {
                let l = &after.links[id];
                after.things[l.from].name == "A" && after.things[l.to].name == "B"
            })
            .map(|(i, _)| i)
            .collect();
        assert_eq!(ab_links.len(), 2, "{unit_name}");
        assert_eq!(
            mapped.bends[ab_links[0]].as_ref(),
            Some(bends1),
            "{unit_name}"
        );
        assert_eq!(
            mapped.bends[ab_links[1]].as_ref(),
            Some(bends2),
            "{unit_name}"
        );
        assert_eq!(mapped.bends[0], None, "{unit_name}: new Z -> A has no seed");
        assert!(!mapped.complete, "{unit_name}");

        let bound_shorter = lens::bind_in(&shorter, &FLOW, unit);
        let mapped_shorter = named
            .map(&shorter, &bound_shorter, &FLOW, unit)
            .expect("same lens and unit maps");
        let ab = bound_shorter
            .links
            .iter()
            .position(|&id| {
                let l = &shorter.links[id];
                shorter.things[l.from].name == "A" && shorter.things[l.to].name == "B"
            })
            .unwrap();
        assert_eq!(
            mapped_shorter.bends[ab].as_ref(),
            Some(bends1),
            "{unit_name}"
        );
        assert!(
            !mapped_shorter.complete,
            "{unit_name}: removing the second A -> B clears complete"
        );
    }
}

#[test]
fn a_seed_of_another_lens_or_unit_is_ignored() {
    let checkout = model(CHECKOUT);
    let px = Unit::Px(STYLE);
    let (px_scene, px_seed) = lens::draw_in(&checkout, &FLOW, None, None, px, None);
    let px_seed = px_seed.expect("flow returns a NamedSeed");
    assert_eq!(px_seed.lens, "flow");
    assert_eq!(px_seed.unit, SeedUnit::Px);

    let (cell_scene, cell_seed) = lens::draw_in(&checkout, &FLOW, None, None, Unit::Cell, None);
    let cell_seed = cell_seed.expect("flow returns a NamedSeed");
    assert_eq!(cell_seed.unit, SeedUnit::Cells);

    let bound_cells = lens::bind_in(&checkout, &FLOW, Unit::Cell);
    assert_eq!(
        px_seed.map(&checkout, &bound_cells, &FLOW, Unit::Cell),
        None
    );

    let bound_px = lens::bind_in(&checkout, &FLOW, px);
    assert_eq!(cell_seed.map(&checkout, &bound_px, &FLOW, px), None);

    let mut wrong_lens = px_seed.clone();
    wrong_lens.lens = "other".to_owned();
    assert_eq!(wrong_lens.map(&checkout, &bound_px, &FLOW, px), None);

    // Passing a mismatched seed to draw_in gives the unseeded picture.
    let (cells_with_px_seed, _) =
        lens::draw_in(&checkout, &FLOW, None, None, Unit::Cell, Some(&px_seed));
    assert_eq!(cells_with_px_seed, cell_scene);
    let (px_with_cell_seed, _) = lens::draw_in(&checkout, &FLOW, None, None, px, Some(&cell_seed));
    assert_eq!(px_with_cell_seed, px_scene);

    // Lenses that do not use the unpinned layered solver return no NamedSeed.
    for lens in [&SEQUENCE, &LANES, &RINGS, &SEAMS] {
        let (_, seed) = lens::draw_in(&checkout, lens, None, Some("Payments"), px, None);
        assert_eq!(seed, None, "{}", lens.name);
    }
}

#[test]
fn a_renamed_thing_gets_no_seed_entry() {
    let before = model("A -> B\nB -> C\n");
    let after = model("A -> B2\nB2 -> C\n");
    let px = Unit::Px(STYLE);
    let (_, named) = lens::draw_in(&before, &FLOW, None, None, px, None);
    let named = named.unwrap();
    let bound = lens::bind_in(&after, &FLOW, px);
    let mapped = named.map(&after, &bound, &FLOW, px).unwrap();
    assert_eq!(mapped.nodes[0], named.nodes.get("A").copied());
    assert_eq!(mapped.nodes[1], None);
    assert_eq!(mapped.nodes[2], named.nodes.get("C").copied());
    assert!(!mapped.complete);
}
