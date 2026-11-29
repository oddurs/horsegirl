//! Draws each story in `stories/` as a sequence and as lanes, writes
//! `pictures/<story>-<lens>.svg`, and prints what the crate's overlap
//! detector finds in each picture.

#[allow(dead_code, clippy::all, clippy::pedantic)]
mod layered {
    include!(concat!(env!("OUT_DIR"), "/layered.rs"));
}
mod lanes;
mod scene;
mod sequence;

use std::collections::BTreeMap;
use std::fs;

use horsegirl_core::model::lower;
use horsegirl_core::overlap;
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;

use scene::{Role, Scene};

const STYLE: Style = Style { size: 14.0 };

fn main() {
    let mut names: Vec<String> = fs::read_dir("stories")
        .expect("run from spikes/scene-for-stories")
        .map(|e| {
            e.expect("a readable entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|n| n.ends_with(".horse"))
        .collect();
    names.sort();
    for name in names {
        let source = fs::read_to_string(format!("stories/{name}")).expect("a readable story");
        let model = lower(&parse(&source).tree);
        let stem = name.trim_end_matches(".horse");
        let story = &model.stories[0];
        for lens in ["sequence", "lanes", "lanes-per-thing"] {
            let draw = || match lens {
                "sequence" => {
                    scene::build(&model, &sequence::place(&model, 0, STYLE), STYLE, false)
                }
                "lanes" => scene::build(
                    &model,
                    &lanes::place(&model, 0, STYLE, lanes::Boxes::PerStep),
                    STYLE,
                    true,
                ),
                _ => scene::build(
                    &model,
                    &lanes::place(&model, 0, STYLE, lanes::Boxes::PerThing),
                    STYLE,
                    true,
                ),
            };
            let picture = draw();
            let title = format!("{}, as {lens}", story.name);
            let svg = scene::svg(&picture, &title);
            assert_eq!(
                svg,
                scene::svg(&draw(), &title),
                "two runs give the same bytes"
            );
            fs::write(format!("pictures/{stem}-{lens}.svg"), &svg).expect("pictures/ is writable");
            report(&format!("{stem}-{lens}"), &picture, story.steps.len());
        }
    }
}

fn report(name: &str, picture: &Scene, steps: usize) {
    let mut roles: BTreeMap<&str, usize> = BTreeMap::new();
    for shape in &picture.shapes {
        *roles.entry(shape.role.as_str()).or_default() += 1;
    }
    let arrows = picture
        .shapes
        .iter()
        .filter(|s| s.role == Role::Link && s.step.is_some())
        .count();
    let replies = picture
        .shapes
        .iter()
        .filter(|s| s.role == Role::Link && s.step.is_some_and(|s| s.reply))
        .count();
    let core = scene::to_core(picture);
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for found in overlap::overlaps(&core) {
        *kinds.entry(format!("{:?}", found.kind)).or_default() += 1;
    }
    // A label that lies across a lifeline: the halo keeps it legible, so the
    // Answer allows it, but the count is worth knowing.
    let lifelines: Vec<&scene::Shape> = picture
        .shapes
        .iter()
        .filter(|s| s.role == Role::Lifeline)
        .collect();
    let across = picture
        .shapes
        .iter()
        .filter(|s| s.role == Role::Label && s.step.is_some())
        .filter(|label| {
            lifelines.iter().any(|line| {
                let x = line.points[0].x;
                label.rect.x < x && x < label.rect.x + label.rect.width
            })
        })
        .count();
    println!(
        "{name}: {} x {}, {steps} steps, {arrows} arrows ({replies} replies), shapes {roles:?}, \
         crate overlaps {kinds:?}, step labels across a lifeline {across}",
        scene::n(picture.width),
        scene::n(picture.height),
    );
}
