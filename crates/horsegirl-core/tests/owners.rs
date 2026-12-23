//! A part with no `owner` of its own takes the one of the nearest group
//! around it that states one, in every lens and every read of a file
//! (ADR-288).

#[cfg(feature = "tables")]
use horsegirl_core::data::{Files, Found};
use horsegirl_core::model::Model;
use horsegirl_core::picture::pictures;
#[cfg(feature = "tables")]
use horsegirl_core::picture::pictures_with;
use horsegirl_core::scene::Scene;
use horsegirl_core::theme::Theme;
use horsegirl_core::{model, query, syntax};

/// `Ward` passes its owner to `Room`, which passes none on to `Nurse station`
/// because it states none. `Desk` is nearer to `Phone` than `Ward`, and
/// `Monitor` states its own.
const WARD: &str = "\
Ward { owner: Nursing, critical: yes, size: 9 }
Ward { Room, Monitor, Desk }
Room { Nurse station }
Desk { owner: Front }
Desk { Phone }
Monitor { owner: IT }
Records { owner: IT }
Nurse station { size: 2 }
Phone { size: 1 }
Monitor { size: 1 }
Records { size: 1 }
story alarm {
  Monitor -> Nurse station: alarm
  Nurse station -> Records: note
  Records -> Phone: call
}
";

/// The owners that each shape of `scene` for `name` carries, with repeats
/// between shapes removed.
fn owners(scene: &Scene, name: &str) -> Vec<String> {
    let mut found: Vec<String> = (scene.shapes.iter())
        .filter(|shape| shape.of == [name])
        .flat_map(|shape| &shape.facts)
        .filter(|fact| fact.key == "owner")
        .map(|fact| fact.value.clone())
        .collect();
    found.sort();
    found.dedup();
    found
}

fn draw(source: &str) -> Scene {
    let mut drawn = pictures(source, "t", &Theme::plain()).expect("the file draws");
    drawn.remove(0).scene
}

#[test]
fn every_lens_gives_a_part_the_owner_of_the_nearest_group() {
    for show in [
        "show flow",
        "show sequence of alarm",
        "show lanes of alarm",
        "show storyline of alarm",
        "show matrix",
        "show rings from Monitor",
        "show weight",
    ] {
        let scene = draw(&format!("{WARD}{show}\n"));
        for (part, owner) in [
            ("Nurse station", "Nursing"),
            ("Phone", "Front"),
            ("Monitor", "IT"),
        ] {
            assert_eq!(owners(&scene, part), [owner], "{show}: {part}");
        }
    }
}

// Seams draws one box for each owner, so it names no thing of the file.
#[test]
fn seams_counts_a_part_in_the_box_of_its_group() {
    let scene = draw(&format!("{WARD}show seams\n"));
    let boxes: Vec<&[String]> = (scene.shapes.iter())
        .filter(|shape| shape.role == horsegirl_core::scene::Role::Thing)
        .map(|shape| shape.of.as_slice())
        .collect();
    for owner in ["Nursing", "Front", "IT"] {
        assert!(boxes.contains(&[owner.to_owned()].as_slice()), "{boxes:?}");
    }
    assert!(!boxes.iter().any(|of| of[0] == "no owner"), "{boxes:?}");
}

fn read(source: &str) -> Model {
    let mut model = model::lower(&syntax::parse(source).tree);
    model.inherit_owners();
    model
}

#[test]
fn where_and_query_give_the_owners_of_the_pictures() {
    let scene = draw(&format!("{WARD}show flow where owner is Nursing\n"));
    assert_eq!(owners(&scene, "Nurse station"), ["Nursing"]);
    assert!(
        scene
            .shapes
            .iter()
            .all(|s| s.of != ["Phone"] && s.of != ["Monitor"])
    );

    let question = query::parse("owners of alarm").unwrap();
    let answer = query::answer(&read(WARD), &question).unwrap();
    for line in [
        "IT: Monitor, Records",
        "Nursing: Nurse station",
        "Front: Phone",
    ] {
        assert!(answer.contains(line), "{answer}");
    }
}

#[test]
fn no_other_fact_passes_to_a_part() {
    let model = read(WARD);
    for part in ["Room", "Nurse station", "Phone"] {
        let thing = &model.things[model.find(part).unwrap()];
        assert!(
            thing
                .facts
                .iter()
                .all(|f| f.key == "owner" || f.key == "size"),
            "{thing:?}"
        );
    }
    let scene = draw(&format!("{WARD}show flow\n"));
    let facts = scene
        .shapes
        .iter()
        .filter(|s| s.of == ["Phone"])
        .flat_map(|s| &s.facts);
    assert!(facts.into_iter().all(|fact| fact.key != "critical"));
}

#[cfg(feature = "tables")]
#[test]
fn an_owner_from_a_table_is_the_own_owner_of_a_part() {
    let source = "load parts.csv\nWard { owner: Nursing }\nWard { Monitor, Bed }\nMonitor -> Bed\n";
    let table = "name,owner\nMonitor,IT\n";
    let files = Files::from([("parts.csv".to_owned(), Found::Text(table.to_owned()))]);
    let drawn = pictures_with(source, "t", &Theme::plain(), &files).unwrap();
    assert_eq!(owners(&drawn[0].scene, "Monitor"), ["IT"]);
    assert_eq!(owners(&drawn[0].scene, "Bed"), ["Nursing"]);
}
