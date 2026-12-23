//! The scene: the shapes that a backend reads instead of the model.
//!
//! The placement comes from the stand-in for the layout in `support`. The
//! tests hold what the scene does with a placement, not the placement.
//!
//! To accept a change to `checkout.scene.json`, run:
//!
//! ```sh
//! HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test scene
//! ```

mod support;

use horsegirl_core::scene::{
    Activation, Band, Occurrence, Placement, Point, Rect, Role, Routed, Scene, StepOf, build,
};
use support::{STYLE, model, scene};

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const CHECKOUT_SCENE: &str = include_str!("checkout.scene.json");

/// A backend in miniature: it draws a scene as SVG and is given nothing else.
/// If the scene lacked a thing that a picture needs, this function could not
/// draw it.
fn draw(scene: &Scene) -> String {
    let mut lines = vec![format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\">\n",
        scene.width, scene.height
    )];
    for shape in &scene.shapes {
        let class: Vec<String> = std::iter::once(shape.role.as_str().to_owned())
            .chain(
                shape
                    .facts
                    .iter()
                    .map(|f| format!("{}-{}", f.key, f.value.to_lowercase())),
            )
            .collect();
        let class = class.join(" ");
        let r = shape.rect;
        lines.push(match shape.role {
            Role::Group | Role::Thing | Role::Lane | Role::Activation | Role::Mark | Role::Rule => format!(
                "<rect class=\"{class}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>\n",
                r.x, r.y, r.width, r.height
            ),
            Role::Link | Role::Lifeline | Role::Track | Role::Guide => {
                let points: Vec<String> = shape
                    .points
                    .iter()
                    .map(|p| format!("{},{}", p.x, p.y))
                    .collect();
                format!(
                    "<polyline class=\"{class}\" points=\"{}\" marker-end=\"url(#arrow)\"/>\n",
                    points.join(" ")
                )
            }
            Role::Label => format!(
                "<text class=\"{class}\" x=\"{}\" y=\"{}\" font-size=\"{}\" text-anchor=\"middle\" dominant-baseline=\"central\">{}</text>\n",
                r.x + r.width / 2.0,
                r.y + r.height / 2.0,
                scene.font_size,
                shape.text
            ),
        });
    }
    lines.push("</svg>\n".to_owned());
    lines.concat()
}

#[test]
fn the_reference_scene_serialises_to_its_json() {
    let json = scene(CHECKOUT).to_json();
    #[cfg(not(target_family = "wasm"))]
    if std::env::var_os("HORSEGIRL_BLESS").is_some() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/checkout.scene.json");
        std::fs::write(path, &json).unwrap();
        return;
    }
    assert_eq!(
        json, CHECKOUT_SCENE,
        "the scene changed; read the diff, then run HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test scene"
    );
}

#[test]
fn the_same_input_gives_the_same_json() {
    let first = scene(CHECKOUT).to_json();
    for _ in 0..3 {
        assert_eq!(scene(CHECKOUT).to_json(), first);
    }
}

#[test]
fn the_reference_scene_draws_with_no_access_to_the_model() {
    let scene = scene(CHECKOUT);
    let svg = draw(&scene);
    let count = |role: Role| scene.shapes.iter().filter(|s| s.role == role).count();
    assert_eq!(count(Role::Thing), 9);
    assert_eq!(count(Role::Group), 1);
    assert_eq!(count(Role::Link), 9);
    // A label for each thing, the group, and each of the seven links that the
    // story labels.
    assert_eq!(count(Role::Label), 17);
    assert_eq!(svg.matches("<rect ").count(), 10);
    assert_eq!(svg.matches("<polyline ").count(), 9);
    assert_eq!(svg.matches("<text ").count(), 17);

    let model = model(CHECKOUT);
    for thing in &model.things {
        assert!(
            svg.contains(&format!(">{}</text>", thing.name)),
            "{}",
            thing.name
        );
    }
    for label in model.links.iter().flat_map(|link| &link.labels) {
        assert!(svg.contains(&format!(">{label}</text>")), "{label}");
    }
    for owner in model.owners() {
        let class = format!("owner-{}", owner.to_lowercase());
        assert!(svg.contains(&class), "{class}");
    }
    let group = scene.shapes.iter().find(|s| s.role == Role::Group).unwrap();
    assert_eq!(group.of, ["Services"]);
    assert_eq!(
        svg.find("<rect class=\"group\""),
        svg.find("<rect "),
        "the group is drawn first"
    );
    for link in &model.links {
        let ends = [
            model.things[link.from].name.as_str(),
            model.things[link.to].name.as_str(),
        ];
        let drawn = scene
            .shapes
            .iter()
            .any(|s| s.role == Role::Link && s.of == ends && s.points.len() >= 2);
        assert!(drawn, "{ends:?}");
    }
}

#[test]
fn every_shape_lies_inside_the_scene() {
    let scene = scene(CHECKOUT);
    let inside =
        |x: f64, y: f64| (0.0..=scene.width).contains(&x) && (0.0..=scene.height).contains(&y);
    for shape in &scene.shapes {
        let r = shape.rect;
        assert!(
            inside(r.x, r.y) && inside(r.x + r.width, r.y + r.height),
            "{shape:?}"
        );
        assert!(shape.points.iter().all(|p| inside(p.x, p.y)), "{shape:?}");
    }
    let left = scene
        .shapes
        .iter()
        .map(|s| s.rect.x)
        .fold(f64::INFINITY, f64::min);
    let top = scene
        .shapes
        .iter()
        .map(|s| s.rect.y)
        .fold(f64::INFINITY, f64::min);
    assert_eq!((left, top), (0.0, 0.0));
}

#[test]
fn an_unplaced_thing_or_link_is_not_drawn() {
    let model = model("A -> B: go\nC\n");
    let placement = Placement {
        things: vec![
            Some(Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            }),
            None,
        ],
        links: vec![vec![Point { x: 10.0, y: 5.0 }]],
        labels: vec![Some(Point { x: 20.0, y: 5.0 })],
        ..Placement::default()
    };
    let scene = build(&model, &placement, STYLE);
    let roles: Vec<Role> = scene.shapes.iter().map(|s| s.role).collect();
    assert_eq!(roles, [Role::Thing, Role::Label]);
    assert_eq!(scene.shapes[1].text, "A");
}

#[test]
fn an_empty_placement_gives_an_empty_scene() {
    let scene = build(&model("A -> B\n"), &Placement::default(), STYLE);
    assert_eq!(
        scene.to_json(),
        "{\n  \"width\": 0,\n  \"height\": 0,\n  \"font_size\": 12,\n  \"shapes\": []\n}\n"
    );
}

#[test]
fn outer_groups_come_before_inner_groups() {
    let model = model("Inner { A }\nOuter { Inner }\n");
    let unit = Rect {
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    };
    let placement = Placement {
        things: vec![Some(unit); model.things.len()],
        ..Placement::default()
    };
    let scene = build(&model, &placement, STYLE);
    let groups: Vec<&str> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Group)
        .map(|s| s.of[0].as_str())
        .collect();
    assert_eq!(groups, ["Outer", "Inner"]);
}

#[test]
fn a_link_stated_with_two_labels_shows_both() {
    let model = model("A -> B: one\nA -> B: two\n");
    assert_eq!(model.links.len(), 1, "the two statements are one link");
    let unit = |x: f64| Rect {
        x,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    };
    let placement = Placement {
        things: vec![Some(unit(0.0)), Some(unit(40.0))],
        links: vec![vec![Point { x: 10.0, y: 5.0 }, Point { x: 40.0, y: 5.0 }]],
        labels: vec![Some(Point { x: 25.0, y: 5.0 })],
        ..Placement::default()
    };
    let scene = build(&model, &placement, STYLE);
    let label = scene
        .shapes
        .iter()
        .find(|s| s.role == Role::Label && s.of == ["A", "B"])
        .unwrap();
    assert_eq!(label.text, "one, two");
}

/// A story that states the link `A -> B` twice, then answers.
const TWICE: &str = "story s {\n  A -> B: one\n  A -> B: two\n  B -> A: back\n}\n";

fn at(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn step(y: f64, label: f64, reply: bool) -> Routed {
    let (from, to) = if reply { (100.0, 0.0) } else { (0.0, 100.0) };
    Routed {
        points: vec![at(from, y), at(to, y)],
        label: Some(at(50.0, label)),
        reply,
    }
}

/// A sequence of `TWICE`: two boxes, their lifelines, a bar on B from step 1
/// to the reply, and an arrow for each step.
fn sequence() -> Placement {
    Placement {
        things: vec![
            Some(rect(-20.0, 0.0, 40.0, 20.0)),
            Some(rect(80.0, 0.0, 40.0, 20.0)),
        ],
        story: Some(0),
        steps: vec![
            step(40.0, 30.0, false),
            step(60.0, 50.0, false),
            step(80.0, 70.0, true),
        ],
        lifelines: vec![
            Some([at(0.0, 20.0), at(0.0, 100.0)]),
            Some([at(100.0, 20.0), at(100.0, 100.0)]),
        ],
        activations: vec![Activation {
            thing: 1,
            call: 0,
            reply: 2,
            rect: rect(96.0, 40.0, 8.0, 40.0),
        }],
        ..Placement::default()
    }
}

fn kinds(scene: &Scene) -> Vec<(Role, Option<usize>)> {
    let kind = |s: &horsegirl_core::scene::Shape| (s.role, s.step.map(|step| step.number));
    scene.shapes.iter().map(kind).collect()
}

#[test]
fn each_step_of_a_link_is_its_own_link_and_its_label_has_its_step() {
    let model = model(TWICE);
    assert_eq!(model.links.len(), 2, "A -> B and B -> A");
    let scene = build(&model, &sequence(), STYLE);
    let of = |role: Role| -> Vec<(Vec<String>, Option<StepOf>, String)> {
        let shapes = scene.shapes.iter().filter(|s| s.role == role);
        shapes
            .map(|s| (s.of.clone(), s.step, s.text.clone()))
            .collect()
    };
    let ends = |a: &str, b: &str| vec![a.to_owned(), b.to_owned()];
    let mark = |number: usize, reply: bool| Some(StepOf { number, reply });
    assert_eq!(
        of(Role::Link),
        [
            (ends("A", "B"), mark(1, false), String::new()),
            (ends("A", "B"), mark(2, false), String::new()),
            (ends("B", "A"), mark(3, true), String::new()),
        ]
    );
    let labels: Vec<_> = of(Role::Label)
        .into_iter()
        .filter(|l| l.0.len() == 2)
        .collect();
    assert_eq!(
        labels,
        [
            (ends("A", "B"), mark(1, false), "one".to_owned()),
            (ends("A", "B"), mark(2, false), "two".to_owned()),
            (ends("B", "A"), mark(3, true), "back".to_owned()),
        ]
    );
}

#[test]
fn a_sequence_draws_lifelines_and_bars_behind_its_arrows() {
    let scene = build(&model(TWICE), &sequence(), STYLE);
    assert_eq!(
        kinds(&scene),
        [
            (Role::Lifeline, None),
            (Role::Lifeline, None),
            (Role::Activation, Some(1)),
            (Role::Link, Some(1)),
            (Role::Link, Some(2)),
            (Role::Link, Some(3)),
            (Role::Thing, None),
            (Role::Thing, None),
            (Role::Label, None),
            (Role::Label, None),
            (Role::Label, Some(1)),
            (Role::Label, Some(2)),
            (Role::Label, Some(3)),
        ]
    );
    let line = &scene.shapes[0];
    assert_eq!(line.of, ["A"]);
    // The scene starts at the left of the box of A.
    assert_eq!(line.points, [at(20.0, 20.0), at(20.0, 100.0)]);
    assert_eq!(scene.shapes[2].of, ["B"]);
}

#[test]
fn only_a_shape_with_a_step_writes_its_step_to_json() {
    let json = build(&model(TWICE), &sequence(), STYLE).to_json();
    let shapes: Vec<&str> = json.split("    {\n").skip(1).collect();
    assert_eq!(shapes.len(), 13);
    for shape in shapes {
        let stepped = shape.contains("\"role\": \"link\"")
            || shape.contains("\"role\": \"activation\"")
            || shape.contains("\"text\": \"one\"")
            || shape.contains("\"text\": \"back\"")
            || shape.contains("\"text\": \"two\"");
        assert_eq!(shape.contains("\"step\": "), stepped, "{shape}");
        assert_eq!(shape.contains("\"reply\": "), stepped, "{shape}");
    }
    assert!(
        json.contains("\"step\": 3,\n      \"reply\": true\n"),
        "{json}"
    );
    assert!(json.contains("\"role\": \"lifeline\",\n      \"of\": [\"A\"],\n      \"rect\": [20, 20, 0, 80],\n      \"points\": [[20, 20], [20, 100]]"), "{json}");
}

#[test]
fn lanes_draw_behind_every_shape_and_a_box_for_each_step() {
    let model = model("A { owner: X }\nB { owner: Y }\nstory s {\n  A -> B: go\n}\n");
    let placement = Placement {
        story: Some(0),
        steps: vec![Routed {
            points: vec![at(40.0, 20.0), at(100.0, 80.0)],
            label: Some(at(70.0, 50.0)),
            reply: false,
        }],
        lanes: vec![
            Band {
                owner: "X".to_owned(),
                rect: rect(0.0, 0.0, 200.0, 50.0),
            },
            Band {
                owner: "Y".to_owned(),
                rect: rect(0.0, 50.0, 200.0, 50.0),
            },
        ],
        occurrences: vec![
            Occurrence {
                thing: 0,
                step: None,
                rect: rect(10.0, 10.0, 30.0, 20.0),
            },
            Occurrence {
                thing: 1,
                step: Some(0),
                rect: rect(100.0, 70.0, 30.0, 20.0),
            },
        ],
        ..Placement::default()
    };
    let scene = build(&model, &placement, STYLE);
    assert_eq!(
        kinds(&scene),
        [
            (Role::Lane, None),
            (Role::Lane, None),
            (Role::Link, Some(1)),
            (Role::Thing, None),
            (Role::Thing, Some(1)),
            (Role::Label, None),
            (Role::Label, None),
            (Role::Label, None),
            (Role::Label, None),
            (Role::Label, Some(1)),
        ]
    );
    let lane = &scene.shapes[1];
    assert_eq!(lane.of, ["Y"]);
    assert_eq!(
        (lane.facts[0].key.as_str(), lane.facts[0].value.as_str()),
        ("owner", "Y")
    );
    let texts: Vec<&str> = scene.shapes[5..].iter().map(|s| s.text.as_str()).collect();
    assert_eq!(texts, ["X", "Y", "A", "B", "go"]);
    assert_eq!(scene.shapes[4].of, ["B"]);
}
