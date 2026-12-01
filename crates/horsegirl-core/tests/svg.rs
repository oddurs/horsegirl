//! The SVG backend, held by a snapshot of the reference flow.
//!
//! The placement comes from the layered layout, through the flow lens. To
//! accept a change to `checkout.svg`, run:
//!
//! ```sh
//! HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test svg
//! ```
//!
//! Then open the file in a browser and look at it before you commit it.

use horsegirl_core::describe::describe;
use horsegirl_core::lens::{self, FLOW};
use horsegirl_core::model::{Model, lower};
use horsegirl_core::picture;
use horsegirl_core::scene::{
    Activation, Band, HEAD_LENGTH, Occurrence, Placement, Point, Rect, Role, Routed, Scene, build,
};
use horsegirl_core::svg::{draw, draw_with};
use horsegirl_core::syntax::parse;
use horsegirl_core::text::{Style, measure};
use horsegirl_core::theme::Theme;

const STYLE: Style = Style { size: 12.0 };

fn model(source: &str) -> Model {
    lower(&parse(source).tree)
}

fn scene(source: &str) -> Scene {
    lens::draw(&model(source), &FLOW, None, STYLE)
}

const CHECKOUT: &str = include_str!("../../../examples/checkout.horse");
const CHECKOUT_SVG: &str = include_str!("checkout.svg");

fn checkout() -> String {
    draw(&scene(CHECKOUT), "checkout")
}

#[test]
fn the_reference_flow_draws_to_its_svg() {
    let svg = checkout();
    #[cfg(not(target_family = "wasm"))]
    if std::env::var_os("HORSEGIRL_BLESS").is_some() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/checkout.svg");
        std::fs::write(path, &svg).unwrap();
        return;
    }
    assert_eq!(
        svg, CHECKOUT_SVG,
        "the SVG changed; read the diff, then run HORSEGIRL_BLESS=1 cargo test -p horsegirl-core --test svg"
    );
}

#[test]
fn the_svg_is_well_formed_xml() {
    well_formed(&checkout()).unwrap();
    let source = "<a> & 'b\" -> C: x < y\nC { owner: \"Platform team\" }\n";
    let svg = draw(&scene(source), "a & b");
    well_formed(&svg).unwrap_or_else(|e| panic!("{e}\n{svg}"));
    assert!(
        svg.contains(">&lt;a&gt; &amp; &apos;b&quot;</text>"),
        "{svg}"
    );
    assert!(svg.contains(">x &lt; y</text>"), "{svg}");
    assert!(
        svg.contains("class=\"thing slot-1 owner-platform-team\""),
        "{svg}"
    );
    assert!(svg.contains("<title>a &amp; b</title>"), "{svg}");
}

#[test]
fn a_character_xml_cannot_hold_is_drawn_as_a_replacement() {
    let svg = draw(&scene("\"a\u{1}\u{fffe}\u{ffff}b\" -> B\n"), "a\u{ffff}");
    well_formed(&svg).unwrap_or_else(|e| panic!("{e}\n{svg}"));
    assert!(svg.contains(">a\u{fffd}\u{fffd}\u{fffd}b</text>"), "{svg}");
    assert!(svg.contains("<title>a\u{fffd}</title>"), "{svg}");
}

#[test]
fn the_svg_has_no_script_and_loads_nothing() {
    let svg = checkout().to_lowercase();
    for banned in [
        "<script",
        "javascript:",
        "href",
        "@import",
        "<image",
        "<foreignobject",
    ] {
        assert!(!svg.contains(banned), "{banned}");
    }
    // An attribute such as onload runs script.
    for (at, _) in svg.match_indices(" on") {
        let name: String = svg[at + 1..]
            .chars()
            .take_while(char::is_ascii_alphabetic)
            .collect();
        assert!(!svg[at + 1 + name.len()..].starts_with('='), "{name}");
    }
    // The namespace is a name, not a resource. Every url() points into the
    // document itself.
    assert_eq!(svg.matches("http").count(), 1);
    assert_eq!(svg.matches("url(").count(), svg.matches("url(#").count());
}

#[test]
fn every_colour_and_the_font_is_a_css_variable_with_a_fallback() {
    let svg = checkout();
    let style = &svg[svg.find("<style>").unwrap()..svg.find("</style>").unwrap()];
    for declaration in style.split(['{', ';', '}']).filter(|d| d.contains(':')) {
        let (property, value) = declaration.split_once(':').unwrap();
        if value == "none" || value == "pre" {
            continue;
        }
        assert!(
            value.starts_with("var(--hg-") && value.contains(','),
            "{property}: {value}"
        );
    }
    assert!(style.contains("--hg-accent"));
    assert!(style.contains("var(--hg-font,Arial,\"Liberation Sans\",Helvetica,sans-serif)"));
}

#[test]
fn each_shape_has_a_class_for_its_role_and_for_its_facts() {
    let svg = checkout();
    let model = model(CHECKOUT);
    for owner in model.owners() {
        let class = format!(" owner-{}", owner.to_lowercase());
        assert!(svg.contains(&format!("{class}\" x=")), "{class}");
        assert!(svg.contains(&format!("class=\"label{class}\"")), "{class}");
    }
    assert_eq!(svg.matches("class=\"group").count(), 1);
    assert_eq!(svg.matches("class=\"link").count(), 9);
    for thing in &model.things {
        assert!(
            svg.contains(&format!(">{}</text>", thing.name)),
            "{}",
            thing.name
        );
    }
}

#[test]
fn each_label_is_held_to_its_measured_width() {
    let svg = checkout();
    let labels: Vec<&str> = svg.lines().filter(|l| l.starts_with("<text ")).collect();
    let shapes = scene(CHECKOUT).shapes;
    let texts: Vec<&str> = shapes
        .iter()
        .filter(|s| s.role == Role::Label)
        .map(|s| s.text.as_str())
        .collect();
    assert_eq!(labels.len(), texts.len());
    for (line, text) in labels.iter().zip(texts) {
        let (_, rest) = line.split_once(" textLength=\"").expect(line);
        let (length, rest) = rest.split_once('"').unwrap();
        assert!(
            rest.starts_with(" lengthAdjust=\"spacingAndGlyphs\""),
            "{line}"
        );
        let length: f64 = length.parse().unwrap();
        // The SVG writes two decimals.
        let width = measure(text, STYLE).width;
        assert!((length - width).abs() <= 0.005, "{line}: {width}");
    }
}

// The table measures an unknown character as one em. Held to that width, an
// Arabic label draws at more than twice its natural width.
#[test]
fn a_label_outside_the_metrics_table_keeps_its_natural_width() {
    let svg = draw(&scene("\"مرحبا بالعالم\" -> B\n"), "arabic");
    let arabic = svg
        .lines()
        .find(|l| l.ends_with(">مرحبا بالعالم</text>"))
        .expect(&svg);
    assert!(!arabic.contains("textLength"), "{arabic}");
    assert!(!arabic.contains("lengthAdjust"), "{arabic}");
    let latin = svg.lines().find(|l| l.ends_with(">B</text>")).expect(&svg);
    assert!(latin.contains(" textLength=\""), "{latin}");
}

// SVG collapses leading, trailing and repeated spaces unless the label says
// to keep them, and `textLength` would then stretch the text (BUG-158).
#[test]
fn a_label_keeps_the_white_space_that_its_width_counts() {
    let svg = draw(
        &scene("\"  Wide name  \" -> E\n\"Wide  name\" -> F\n"),
        "spaces",
    );
    assert!(svg.contains(".horsegirl .label{fill:"), "{svg}");
    let rule = svg
        .lines()
        .find(|l| l.contains(".horsegirl .label{"))
        .expect(&svg);
    assert!(rule.contains(";white-space:pre}"), "{rule}");
    for text in ["  Wide name  ", "Wide  name"] {
        let line = svg
            .lines()
            .find(|l| l.ends_with(&format!(">{text}</text>")))
            .expect(&svg);
        let (_, rest) = line.split_once(" textLength=\"").expect(line);
        let length: f64 = rest.split_once('"').unwrap().0.parse().unwrap();
        assert!((length - measure(text, STYLE).width).abs() < 0.01, "{line}");
    }
}

// Zero is not a width a renderer can stretch text to.
#[test]
fn an_empty_label_has_no_text_length() {
    let svg = draw(&scene("\"\" -> B\n"), "empty");
    let empty = svg.lines().find(|l| l.ends_with("></text>")).expect(&svg);
    assert!(!empty.contains("textLength"), "{empty}");
}

// The layout puts a link label on its own line. Drawn through the text, the
// line reads as a strike-through (BUG-152). A line of another link must not
// pass through a label either: `API gateway -> Payments` arrives on the line
// that holds `charge`, and it stops at the label too (BUG-170).
#[test]
fn no_link_line_is_drawn_across_the_text_of_a_link_label() {
    assert_eq!(drawn_across_labels(&scene(CHECKOUT), 7), []);
}

// Each of these links shares a line with the link of a label, and the shared
// line ends close to the label. The backend once drew the rest of the line
// through the text, and the overlap detector saw no collision: the two used
// different rules for a line that two links share (BUG-170). The pictures
// are at the font size of `horsegirl draw`, where the fault showed.
#[test]
fn a_shared_line_that_ends_near_a_label_is_not_drawn_across_it() {
    let scene = |source: &str| lens::draw(&model(source), &FLOW, None, Style { size: 14.0 });
    let turns_near = "G0 {\n  n3, n2\n}\nG1 {\n  n0, n5\n}\n\
        n5 -> n3: send it\nn1 -> n3: x\nn3 -> n0: x\nn2 -> n3: go\n\
        n0 -> n1: a much longer label here\nn0 -> n2: go\n";
    assert_eq!(drawn_across_labels(&scene(turns_near), 6), []);
    let back = "G0 {\n}\nG1 {\n  ftrgjbz\n}\nwnpkzxr -> wnpkzxr: x\n\
        ftrgjbz -> qzwdqkv: retry later\nqzwdqkv -> xbrnkcj: ok then\n\
        ftrgjbz -> xbrnkcj: ok then\nxbrnkcj -> ftrgjbz: retry later\n";
    assert_eq!(drawn_across_labels(&scene(back), 5), []);
}

/// A fan of `n` links out of one thing and `n` links into another, each with
/// a label when `labelled`.
fn fan(n: usize, labelled: bool) -> String {
    let label = |tag: &str, i: usize| {
        if labelled {
            format!(": {tag}{i}")
        } else {
            String::new()
        }
    };
    let out = (0..n).map(|i| format!("hub -> t{i}{}", label("go", i)));
    let into = (0..n).map(|i| format!("t{i} -> sink{}", label("in", i)));
    out.chain(into).collect::<Vec<_>>().join("\n")
}

// Each link path is drawn whole, so a label on a line that many links share
// would cut the line of every one of them. The labels of a wide fan once made
// its SVG grow with the square of the fan (BUG-177). The layout now gives
// each label a part of the line that only its own link uses (BUG-180), and
// the size is held here at the size of the product (picture::STYLE): at most
// twice the same fan with no label, and at most 400,000 bytes. At 12 px the
// layout gives each label a part of its own line too (BUG-218): the fan of
// 400 links each way drew 2,048,427 bytes at 12 px before that.
#[test]
fn the_svg_of_a_wide_labelled_fan_stays_small() {
    let size = |labelled, style| {
        let model = model(&fan(400, labelled));
        draw(&lens::draw(&model, &FLOW, None, style), "fan").len()
    };
    let (labelled, bare) = (size(true, picture::STYLE), size(false, picture::STYLE));
    assert!(labelled <= 2 * bare, "{labelled} bytes against {bare}");
    assert!(labelled <= 400_000, "{labelled} bytes");
    let small = Style { size: 12.0 };
    let (labelled, bare) = (size(true, small), size(false, small));
    assert!(
        labelled <= 2 * bare,
        "{labelled} bytes against {bare} at 12 px"
    );
}

// The same fan, smaller, at 12 px: no link line crosses the text of a label.
#[test]
fn a_fan_at_12_px_draws_no_line_across_a_label() {
    let model = model(&fan(40, true));
    let scene = lens::draw(&model, &FLOW, None, Style { size: 12.0 });
    assert_eq!(drawn_across_labels(&scene, 80), []);
}

/// Each link and the text of each label of two names that the drawn line of
/// the link crosses, in a scene with `count` such labels. Every drawn path
/// also starts and ends where its link does: a cut keeps both ends, so the
/// arrow head stays on the box.
fn drawn_across_labels(scene: &Scene, count: usize) -> Vec<(Vec<String>, String)> {
    let svg = draw(scene, "across");
    let paths: Vec<Vec<Vec<(f64, f64)>>> = svg
        .lines()
        .filter(|l| l.starts_with("<path class=\"link"))
        .map(runs)
        .collect();
    let links: Vec<_> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Link)
        .collect();
    assert_eq!(paths.len(), links.len());
    let labels: Vec<_> = scene
        .shapes
        .iter()
        .filter(|s| s.role == Role::Label && s.of.len() == 2)
        .collect();
    assert_eq!(labels.len(), count);
    let mut found = Vec::new();
    for (link, path) in links.iter().zip(&paths) {
        let first = link.points[0];
        let last = link.points[link.points.len() - 1];
        assert_eq!(
            path[0][0],
            (round(first.x), round(first.y)),
            "{:?}",
            link.of
        );
        assert_eq!(
            *path.last().unwrap().last().unwrap(),
            (round(last.x), round(last.y)),
            "{:?}",
            link.of
        );
        for label in &labels {
            let r = label.rect;
            let across = path.iter().flat_map(|run| run.windows(2)).any(|pair| {
                let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
                ax.min(bx) < r.x + r.width
                    && ax.max(bx) > r.x
                    && ay.min(by) < r.y + r.height
                    && ay.max(by) > r.y
            });
            if across {
                found.push((link.of.clone(), label.text.clone()));
            }
        }
    }
    found
}

/// The runs of points of a link path as the backend writes it: `M` starts a
/// run and `L` goes on with it.
fn runs(line: &str) -> Vec<Vec<(f64, f64)>> {
    let (_, rest) = line.split_once(" d=\"").expect(line);
    let d = rest.split_once('"').unwrap().0;
    let mut runs: Vec<Vec<(f64, f64)>> = Vec::new();
    for step in d.split(' ') {
        let (x, y) = step[1..].split_once(',').expect(step);
        let p = (x.parse().unwrap(), y.parse().unwrap());
        match &step[..1] {
            "M" => runs.push(vec![p]),
            "L" => runs.last_mut().expect(d).push(p),
            other => panic!("{other} in {d}"),
        }
    }
    runs
}

/// A coordinate as the SVG writes it: two decimals.
fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[test]
fn the_svg_has_a_title_and_a_desc() {
    let svg = checkout();
    assert!(svg.contains("<title>checkout</title>"));
    let desc = describe(&scene(CHECKOUT)).text();
    let escaped = desc.replace('>', "&gt;");
    assert!(svg.contains(&format!("<desc>{escaped}</desc>")), "{desc}");
    assert!(
        desc.starts_with("9 things, 1 group and 9 links.\n"),
        "{desc}"
    );
}

#[test]
fn the_same_scene_gives_the_same_bytes() {
    let first = checkout();
    for _ in 0..3 {
        assert_eq!(checkout(), first);
    }
}

#[test]
fn the_check_for_well_formed_xml_rejects_what_xml_does_not_allow() {
    assert!(well_formed("<a><b/></a>").is_ok());
    for bad in [
        "<a><b></a>",
        "<a>",
        "<a/><a/>",
        "<a>x & y</a>",
        "<a b=\"1\" b=\"2\"/>",
        "<a b=1/>",
        "x<a/>",
        "<a>\u{ffff}</a>",
        "<a b=\"\u{fffe}\"/>",
        "<a>\u{1}</a>",
    ] {
        assert!(well_formed(bad).is_err(), "{bad}");
    }
}

/// Checks that `xml` is one element with balanced tags, quoted attributes and
/// only the five predefined entities, and that every character is one the
/// XML `Char` production allows. It reads the subset of XML that the backend
/// writes: no comments, no CDATA and no declarations.
fn well_formed(xml: &str) -> Result<(), String> {
    // A Rust char is never a surrogate, so these are the only gaps in `Char`.
    if let Some(c) = xml.chars().find(|&c| {
        matches!(c, '\u{fffe}' | '\u{ffff}')
            || (u32::from(c) < 0x20 && !matches!(c, '\t' | '\n' | '\r'))
    }) {
        return Err(format!("{c:?} is not an XML character"));
    }
    let mut open: Vec<&str> = Vec::new();
    let mut roots = 0;
    let mut rest = xml;
    while !rest.is_empty() {
        let Some(start) = rest.find('<') else {
            text(rest)?;
            break;
        };
        text(&rest[..start])?;
        if open.is_empty() && !rest[..start].trim().is_empty() {
            return Err("text outside the root".to_owned());
        }
        let end = rest[start..].find('>').ok_or("a tag is not closed")? + start;
        let tag = &rest[start + 1..end];
        rest = &rest[end + 1..];
        if let Some(name) = tag.strip_prefix('/') {
            match open.pop() {
                Some(top) if top == name => {}
                top => return Err(format!("</{name}> closes {top:?}")),
            }
            continue;
        }
        let (body, empty) = match tag.strip_suffix('/') {
            Some(body) => (body, true),
            None => (tag, false),
        };
        let name = body.split_whitespace().next().ok_or("a tag has no name")?;
        attributes(&body[name.len()..])?;
        if open.is_empty() {
            roots += 1;
        }
        if !empty {
            open.push(name);
        }
    }
    match (open.as_slice(), roots) {
        ([], 1) => Ok(()),
        ([], n) => Err(format!("{n} root elements")),
        (open, _) => Err(format!("{open:?} not closed")),
    }
}

fn attributes(mut rest: &str) -> Result<(), String> {
    let mut names = Vec::new();
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            return Ok(());
        }
        let (name, after) = rest
            .split_once("=\"")
            .ok_or(format!("bad attribute in {rest}"))?;
        if name.is_empty() || name.contains(char::is_whitespace) || names.contains(&name) {
            return Err(format!("bad attribute name {name:?}"));
        }
        names.push(name);
        let (value, after) = after.split_once('"').ok_or("an attribute is not closed")?;
        if value.contains('<') {
            return Err(format!("< in the value of {name}"));
        }
        text(value)?;
        rest = after;
    }
}

fn text(text: &str) -> Result<(), String> {
    let mut parts = text.split('&');
    parts.next();
    for part in parts {
        let known = ["amp;", "lt;", "gt;", "quot;", "apos;"];
        if !known.iter().any(|k| part.starts_with(k)) {
            return Err(format!("a bare & before {part:?}"));
        }
    }
    Ok(())
}

#[test]
fn the_picture_draws_its_own_paper_before_any_shape() {
    let svg = checkout();
    let page = svg
        .find("<rect class=\"page\" x=\"-16\" y=\"-16\"")
        .expect("a page rect");
    assert!(page < svg.find("class=\"thing").expect("a thing"));
    assert!(svg.contains(".horsegirl .page{fill:var(--hg-paper,"));
}

#[test]
fn only_a_thing_takes_a_palette_slot_for_its_owner() {
    let source = "Team { owner: Ghost }\nTeam { A, B }\nA -> B\nA { owner: X }\nB { owner: Y }\n";
    let svg = draw(&scene(source), "owners");
    assert!(svg.contains("class=\"thing slot-1 owner-x\""), "{svg}");
    assert!(svg.contains("class=\"thing slot-2 owner-y\""), "{svg}");
}

/// The box that the arrow head of a link covers: `HEAD_LENGTH` back from the
/// last point along the last segment, as wide as the head is long.
fn head_box(points: &[Point]) -> Rect {
    let (a, b) = (points[points.len() - 2], points[points.len() - 1]);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let half = HEAD_LENGTH / 2.0;
    let (x0, x1) = if dx.abs() > dy.abs() {
        let tail = b.x - HEAD_LENGTH * dx.signum();
        (tail.min(b.x), tail.max(b.x))
    } else {
        (b.x - half, b.x + half)
    };
    let (y0, y1) = if dx.abs() > dy.abs() {
        (b.y - half, b.y + half)
    } else {
        let tail = b.y - HEAD_LENGTH * dy.signum();
        (tail.min(b.y), tail.max(b.y))
    };
    Rect {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    }
}

fn touches(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}

/// The arrow heads in `scene` that cover a label, as a message for each.
fn heads_over_labels(scene: &Scene) -> Vec<String> {
    let mut found = Vec::new();
    for link in scene.shapes.iter().filter(|s| s.role == Role::Link) {
        if link.points.len() < 2 {
            continue;
        }
        let head = head_box(&link.points);
        for label in scene.shapes.iter().filter(|s| s.role == Role::Label) {
            if touches(head, label.rect) {
                found.push(format!(
                    "the head of {:?} covers the label {:?}",
                    link.of, label.text
                ));
            }
        }
    }
    found
}

#[test]
fn no_arrow_head_covers_a_label_in_the_reference_flow() {
    assert_eq!(heads_over_labels(&scene(CHECKOUT)), Vec::<String>::new());
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn no_arrow_head_covers_a_label_in_any_golden_picture() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden");
    let mut seen = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "horse") || !path.with_extension("svg").exists() {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let found = heads_over_labels(&scene(&source));
        assert!(found.is_empty(), "{}: {found:?}", path.display());
        seen += 1;
    }
    assert!(seen > 0, "no golden picture found");
}

/// The ids of the markers that a picture defines, and the ids that its links
/// refer to.
fn head_ids(svg: &str) -> (Vec<String>, Vec<String>) {
    let between = |open: &str, close: &str| {
        svg.split(open)
            .skip(1)
            .map(|rest| rest.split(close).next().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    (
        between("<marker id=\"", "\""),
        between("marker-end=\"url(#", ")\""),
    )
}

#[test]
fn two_pictures_on_one_page_draw_their_own_arrow_heads() {
    let flow = scene(CHECKOUT);
    let plain = draw_with(&flow, "checkout", &Theme::plain(), 12.0);
    let ink = draw_with(&flow, "checkout", &Theme::named("ink").unwrap(), 12.0);
    let other = draw(&scene("A -> B\n"), "checkout");
    let mut defined = Vec::new();
    for svg in [&plain, &ink, &other] {
        let (marks, uses) = head_ids(svg);
        assert_eq!(marks.len(), 1, "one marker for each picture");
        assert_ne!(uses.len(), 0, "the picture has links");
        assert!(
            uses.iter().all(|u| *u == marks[0]),
            "a link uses its own marker"
        );
        defined.push(marks[0].clone());
    }
    defined.sort();
    defined.dedup();
    assert_eq!(defined.len(), 3, "a theme or a scene changes the marker id");
}

#[test]
fn the_marker_id_is_the_same_for_the_same_input() {
    assert_eq!(head_ids(&checkout()), head_ids(&checkout()));
}

/// The id hashes the drawn picture, not the scene: a field of the scene that
/// the backend does not draw must not move the id of every picture again.
#[test]
fn a_change_the_backend_does_not_draw_keeps_the_marker_id() {
    let flow = scene(CHECKOUT);
    let mut moved = flow.clone();
    let link = moved
        .shapes
        .iter_mut()
        .find(|shape| shape.role == Role::Link)
        .unwrap();
    link.rect.x += 1.0;
    assert_ne!(format!("{flow:?}"), format!("{moved:?}"));
    let (first, second) = (draw(&flow, "checkout"), draw(&moved, "checkout"));
    assert_eq!(first, second, "the backend draws the points of a link");
    assert_eq!(head_ids(&first).0.len(), 1);
}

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

/// A sequence of a call and its reply: two boxes, their lifelines, a bar on
/// B, and two arrows.
fn sequence() -> String {
    let model = model("A { owner: X }\nstory s {\n  A -> B: ask\n  B -> A: answer\n}\n");
    let arrow = |y: f64, from: f64, to: f64, reply: bool| Routed {
        points: vec![at(from, y), at(to, y)],
        label: Some(at(50.0, y - 10.0)),
        reply,
    };
    let placement = Placement {
        things: vec![
            Some(rect(-20.0, 0.0, 40.0, 20.0)),
            Some(rect(80.0, 0.0, 40.0, 20.0)),
        ],
        story: Some(0),
        steps: vec![arrow(40.0, 0.0, 96.0, false), arrow(60.0, 96.0, 0.0, true)],
        lifelines: vec![
            Some([at(0.0, 20.0), at(0.0, 80.0)]),
            Some([at(100.0, 20.0), at(100.0, 80.0)]),
        ],
        activations: vec![Activation {
            thing: 1,
            call: 0,
            reply: 1,
            rect: rect(96.0, 40.0, 8.0, 20.0),
        }],
        ..Placement::default()
    };
    draw(&build(&model, &placement, STYLE), "sequence")
}

/// Two lanes, a box in each, and one step between them.
fn lanes() -> String {
    let model = model("A { owner: X }\nB { owner: Y }\nstory s {\n  A -> B: go\n}\n");
    let band = |owner: &str, y: f64| Band {
        owner: owner.to_owned(),
        rect: rect(0.0, y, 200.0, 50.0),
    };
    let placement = Placement {
        story: Some(0),
        steps: vec![Routed {
            points: vec![
                at(40.0, 20.0),
                at(70.0, 20.0),
                at(70.0, 80.0),
                at(100.0, 80.0),
            ],
            label: Some(at(70.0, 50.0)),
            reply: false,
        }],
        lanes: vec![band("X", 0.0), band("Y", 50.0)],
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
    let mut scene = build(&model, &placement, STYLE);
    scene.colour = Some("owner".to_owned());
    draw(&scene, "lanes")
}

/// The elements of the picture after the page, one for each shape.
fn shapes(svg: &str) -> Vec<&str> {
    svg.lines()
        .skip_while(|line| !line.starts_with("<rect class=\"page\""))
        .skip(1)
        .filter(|line| line.starts_with('<') && !line.starts_with("</"))
        .collect()
}

#[test]
fn a_lifeline_is_a_dashed_line() {
    let svg = sequence();
    well_formed(&svg).unwrap_or_else(|e| panic!("{e}\n{svg}"));
    assert!(
        svg.contains("<path class=\"lifeline owner-x\" d=\"M20,20 L20,80\"/>\n"),
        "{svg}"
    );
    assert!(
        svg.contains("<path class=\"lifeline\" d=\"M120,20 L120,80\"/>\n"),
        "{svg}"
    );
    assert!(
        svg.contains(".horsegirl .lifeline{fill:none;stroke:var(--hg-muted,"),
        "{svg}"
    );
    assert!(svg.contains("stroke-dasharray:4 4}"), "{svg}");
}

#[test]
fn an_activation_is_a_box_with_the_step_of_its_call() {
    let svg = sequence();
    assert!(
        svg.contains("<rect class=\"activation\" data-step=\"1\" x=\"116\" y=\"40\" width=\"8\" height=\"20\"/>\n"),
        "{svg}"
    );
    assert!(
        svg.contains(".horsegirl .activation{fill:var(--hg-paper,"),
        "{svg}"
    );
}

#[test]
fn a_reply_has_the_classes_link_reply() {
    let svg = sequence();
    let links: Vec<&str> = shapes(&svg)
        .into_iter()
        .filter(|e| e.starts_with("<path class=\"link"))
        .collect();
    assert_eq!(links.len(), 2, "{svg}");
    assert!(
        links[0].starts_with("<path class=\"link\" data-step=\"1\" d="),
        "{svg}"
    );
    assert!(
        links[1].starts_with("<path class=\"link reply\" data-step=\"2\" d="),
        "{svg}"
    );
    assert!(
        svg.contains(".horsegirl .link.reply{stroke-dasharray:6 4}\n"),
        "{svg}"
    );
}

#[test]
fn each_shape_of_a_step_has_its_number() {
    let svg = sequence();
    let stepped: Vec<&str> = shapes(&svg)
        .into_iter()
        .filter(|e| e.contains(" data-step="))
        .collect();
    // The bar, the two arrows and their two labels.
    assert_eq!(stepped.len(), 5, "{svg}");
    assert!(
        svg.contains("<text class=\"label\" data-step=\"2\" x="),
        "{svg}"
    );
    let lanes = lanes();
    assert!(
        lanes.contains("<rect class=\"thing slot-2 owner-y\" data-step=\"1\" x="),
        "{lanes}"
    );
    assert!(
        lanes.contains("<rect class=\"thing slot-1 owner-x\" x="),
        "{lanes}"
    );
}

#[test]
fn a_lane_is_a_band_behind_every_other_shape() {
    let svg = lanes();
    well_formed(&svg).unwrap_or_else(|e| panic!("{e}\n{svg}"));
    let shapes = shapes(&svg);
    assert_eq!(
        shapes[..2],
        [
            "<rect class=\"lane slot-1 owner-x\" x=\"0\" y=\"0\" width=\"200\" height=\"50\"/>",
            "<rect class=\"lane slot-2 owner-y\" x=\"0\" y=\"50\" width=\"200\" height=\"50\"/>",
        ],
        "{svg}"
    );
    assert!(
        shapes[2..].iter().all(|e| !e.contains("class=\"lane")),
        "{svg}"
    );
    assert!(svg.contains(".horsegirl .lane{fill:var(--hg-c0,"), "{svg}");
    assert!(
        svg.contains(".horsegirl .lane.slot-2{fill:var(--hg-c2,"),
        "{svg}"
    );
}

#[test]
fn a_flow_has_no_rule_or_mark_of_a_story() {
    let svg = checkout();
    for absent in [".lane", ".lifeline", ".activation", ".reply", "data-step"] {
        assert!(!svg.contains(absent), "{absent}");
    }
}

#[test]
fn a_guess_draws_dashed_and_a_cited_link_solid_in_every_lens() {
    let source = "\
Web app { owner: Apps }
Orders { owner: Commerce }
Postgres { owner: Platform }
story checkout {
  Web app -> Orders: POST  @ src/web.rs:3
  Orders -> Postgres: save ?
}
show flow
show sequence of checkout
show lanes of checkout
";
    let found = picture::pictures(source, "t", &Theme::plain()).expect("the file draws");
    let lenses: Vec<&str> = found.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(lenses, ["flow", "sequence", "lanes"]);
    for picture in &found {
        let links: Vec<_> = picture
            .scene
            .shapes
            .iter()
            .filter(|s| s.role == Role::Link)
            .collect();
        let guessed = |from: &str| links.iter().find(|s| s.of[0] == from).map(|s| s.guess);
        assert_eq!(guessed("Web app"), Some(false), "{}", picture.label);
        assert_eq!(guessed("Orders"), Some(true), "{}", picture.label);
        let svg = &picture.svg;
        assert_eq!(svg.matches("class=\"link guess\"").count(), 1, "{svg}");
        assert_eq!(svg.matches("class=\"link\"").count(), 1, "{svg}");
        assert!(
            svg.contains(".horsegirl .link.guess{stroke-dasharray:3 3}"),
            "{svg}"
        );
    }
    // A picture with no guess keeps the style it had.
    assert!(!checkout().contains(".guess"));
}
