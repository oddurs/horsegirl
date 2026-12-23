//! The SVG backend: a scene drawn as one self-contained SVG document.
//!
//! Every colour and the font are CSS custom properties with a fallback, so a
//! page that holds the SVG inline restyles it with no rebuild: setting
//! `--hg-accent` on the page changes the arrow heads. The fallbacks draw a
//! plain picture where no property is set, such as in an image viewer.
//!
//! Each shape has a class for its role (`thing`, `group`, `link`, `label`,
//! `lifeline`, `activation`, `lane`, `track`, `guide`) and one for each of its facts, such as
//! `owner-commerce`, so a theme can colour by meaning. A reply has the classes
//! `link reply`, a guess has `link guess` and draws dashed, and each shape that draws a step of a story has
//! `data-step="<n>"`. In a picture of what changed, a shape that only one
//! version states has the class `added` or `removed`. The document holds no script and loads nothing: the
//! style is inline and the arrow head is a marker in the same document.

use crate::sort;
use std::fmt::Write as _;

use crate::describe;
use crate::overlap::{self, ByEnds, Meet};
use crate::scene::{HEAD_LENGTH, LABEL_CUT, Point, Rect, Role, Scene, Shape, number};
use crate::text::{self, Style};
use crate::theme::{self, Theme};

/// The style of every picture. Each rule is scoped to the `horsegirl` class,
/// so a page that holds the SVG inline keeps its own `.label` and `.link`.
///
/// A label draws every space that `text::measure` counts: SVG would otherwise
/// collapse leading, trailing and repeated spaces, and `textLength` would
/// stretch the text to a width that it does not have.
///
/// The first three values of the colour fact take the palette slots 1 to 3,
/// and a fourth value takes slot 1 again. `color-scheme` lets `light-dark()` follow the reader's
/// mode; a page sets `--hg-scheme` to `light` or `dark` to force one.
///
/// The rules for a lane, a lifeline, an activation, a track, a guide, a reply
/// and a guess come only with a shape that needs them, so a flow keeps the style it had before
/// stories drew.
fn style(theme: &Theme, scene: &Scene) -> String {
    let v = |name: &str| theme.var(name);
    let mut css = format!(
        ".horsegirl{{color-scheme:var(--hg-scheme,light dark);font-family:var(--hg-font,{})}}\n\
         .horsegirl .page{{fill:{}}}\n\
         .horsegirl .group{{fill:{};stroke:{}}}\n\
         .horsegirl .thing{{fill:{};stroke:{}}}\n\
         .horsegirl .link{{fill:none;stroke:{}}}\n\
         .horsegirl .head{{fill:{}}}\n\
         .horsegirl .label{{fill:{};white-space:pre}}\n",
        theme.font(),
        v("paper"),
        v("c0"),
        v("line"),
        v("paper"),
        v("muted"),
        v("ink"),
        v("accent"),
        v("ink"),
    );
    for (slot, stroke) in [(1, "accent"), (2, "s2"), (3, "s3")] {
        writeln!(
            css,
            ".horsegirl .thing.slot-{slot}{{fill:{};stroke:{}}}",
            v(&format!("c{slot}")),
            v(stroke)
        )
        .expect("a String takes any write");
    }
    let has = |role: Role| scene.shapes.iter().any(|s| s.role == role);
    if has(Role::Lane) {
        // A lane is half as strong as the boxes in it, so a thing stays
        // apart from its band.
        writeln!(
            css,
            ".horsegirl .lane{{fill:{};fill-opacity:0.5;stroke:{}}}",
            v("c0"),
            v("line")
        )
        .expect("a String takes any write");
        for slot in 1..=3 {
            writeln!(
                css,
                ".horsegirl .lane.slot-{slot}{{fill:{}}}",
                v(&format!("c{slot}"))
            )
            .expect("a String takes any write");
        }
    }
    if has(Role::Lifeline) {
        writeln!(
            css,
            ".horsegirl .lifeline{{fill:none;stroke:{};stroke-dasharray:4 4}}",
            v("muted")
        )
        .expect("a String takes any write");
    }
    if has(Role::Activation) {
        writeln!(
            css,
            ".horsegirl .activation{{fill:{};stroke:{}}}",
            v("paper"),
            v("muted")
        )
        .expect("a String takes any write");
    }
    if has(Role::Guide) {
        // The stroke of a group, the faintest line of a theme: a guide leads
        // the eye and states nothing.
        writeln!(css, ".horsegirl .guide{{fill:none;stroke:{}}}", v("line"))
            .expect("a String takes any write");
    }
    css.push_str(&cells(scene, v));
    if has(Role::Track) {
        writeln!(
            css,
            ".horsegirl .track{{fill:none;stroke:{};stroke-width:2;stroke-linejoin:round}}",
            v("muted")
        )
        .expect("a String takes any write");
    }
    if scene.shapes.iter().any(is_reply) {
        css.push_str(".horsegirl .link.reply{stroke-dasharray:6 4}\n");
    }
    // A shorter dash than a reply, so a guessed reply reads as a guess.
    if scene.shapes.iter().any(|s| s.role == Role::Link && s.guess) {
        css.push_str(".horsegirl .link.guess{stroke-dasharray:3 3}\n");
    }
    change_style(&mut css, theme, scene);
    css
}

/// The rules for the cells of a grid that `scene` draws: a filled square for a
/// link and a cross for a rule. A guess is open: a square with no fill, or a
/// cross with no centre. The dash leaves out the middle of each stroke, which
/// is 17 px long.
fn cells(scene: &Scene, v: impl Fn(&str) -> String) -> String {
    let (ink, muted) = (v("ink"), v("muted"));
    let looks = [
        (Role::Mark, false, format!(".mark{{fill:{ink}}}")),
        (
            Role::Mark,
            true,
            format!(".mark.guess{{fill:none;stroke:{ink}}}"),
        ),
        (
            Role::Rule,
            false,
            format!(".rule{{fill:none;stroke:{muted};stroke-width:2}}"),
        ),
        (
            Role::Rule,
            true,
            ".rule.guess{stroke-dasharray:6 5}".to_owned(),
        ),
    ];
    let mut css = String::new();
    for (role, guess, look) in looks {
        if (scene.shapes.iter()).any(|s| s.role == role && (s.guess || !guess)) {
            writeln!(css, ".horsegirl {look}").expect("a String takes any write");
        }
    }
    css
}

/// The rules for a picture of what changed. Each is stronger than every other
/// rule of a shape, so that a removed guess is dotted, and so that a second
/// picture on the same page, with its own rules, does not undo them. A dot is
/// shorter than the dash of a guess.
fn change_style(css: &mut String, theme: &Theme, scene: &Scene) {
    if scene.changes.is_none() {
        return;
    }
    let v = |name: &str| theme.var(name);
    let mut rule = |selectors: &[&str], change: &str, style: String| {
        let each: Vec<String> = (selectors.iter())
            .map(|role| format!(".horsegirl.diff .{role}.{change}"))
            .collect();
        writeln!(css, "{}{{{style}}}", each.join(",")).expect("a String takes any write");
    };
    let boxes = ["group", "thing", "lifeline", "activation", "track", "rule"];
    let lines = [&boxes[..], &["link"]].concat();
    let (accent, muted) = (v("accent"), v("muted"));
    rule(&lines, "added", format!("stroke:{accent}"));
    // The width of a link can show a number.
    let wide = if scene.thickness.is_some() {
        &boxes[..]
    } else {
        &lines[..]
    };
    rule(wide, "added", "stroke-width:2".to_owned());
    rule(
        &lines,
        "removed",
        format!("stroke:{muted};stroke-dasharray:1 4;stroke-linecap:round"),
    );
    rule(
        &["label", "mark", "head"],
        "added",
        format!("fill:{accent}"),
    );
    rule(&["label", "head"], "removed", format!("fill:{muted}"));
    // A mark is a filled square, so a removed one is a dotted outline.
    rule(
        &["mark"],
        "removed",
        format!("fill:none;stroke:{muted};stroke-dasharray:1 2"),
    );
    // The accent marks a change alone.
    rule(&["head"], "same", format!("fill:{}", v("ink")));
}

fn is_reply(shape: &Shape) -> bool {
    shape.role == Role::Link && shape.step.is_some_and(|step| step.reply)
}

/// Draws `scene` as an SVG document.
///
/// `title` names the picture: the document's `title` holds it, and a screen
/// reader reads it as the name of the image. The `desc` holds the text of
/// [`describe::describe`]. The picture keeps `theme::MARGIN` clear on each side.
#[must_use]
pub fn draw(scene: &Scene, title: &str) -> String {
    draw_with(scene, title, &Theme::plain(), theme::MARGIN)
}

/// Draws `scene` as `draw` does, with `margin` pixels clear on each side. A
/// host that shows the SVG with no padding of its own sets the room here.
#[must_use]
pub fn draw_with_margin(scene: &Scene, title: &str, margin: f64) -> String {
    draw_with(scene, title, &Theme::plain(), margin)
}

/// Draws `scene` in the colours and the font of `theme`, with `margin` pixels
/// clear on each side. The theme changes the `style` element and nothing
/// else, so every shape keeps its place.
#[must_use]
pub fn draw_with(scene: &Scene, title: &str, theme: &Theme, margin: f64) -> String {
    let width = number(scene.width + 2.0 * margin);
    let height = number(scene.height + 2.0 * margin);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"horsegirl{}\" role=\"img\" \
         width=\"{width}\" height=\"{height}\" viewBox=\"{} {} {width} {height}\" font-size=\"{}\">\n",
        if scene.changes.is_some() { " diff" } else { "" },
        number(-margin),
        number(-margin),
        number(scene.font_size),
    );
    writeln!(out, "<title>{}</title>", escape(title)).expect("a String takes any write");
    let desc = escape(&describe::describe(scene).text());
    writeln!(out, "<desc>{desc}</desc>").expect("a String takes any write");
    let css = style(theme, scene);
    writeln!(out, "<style>\n{css}</style>").expect("a String takes any write");
    // The marker id is written as a placeholder and replaced once the picture
    // is complete, so the id is a hash of the drawn bytes and of nothing else.
    let head = HEAD_PLACEHOLDER;
    let (n, half) = (number(HEAD_LENGTH), number(HEAD_LENGTH / 2.0));
    let marker = |id: &str, class: &str| {
        format!(
            "<marker id=\"{head}{id}\" viewBox=\"0 0 {n} {n}\" refX=\"{n}\" refY=\"{half}\" \
             markerWidth=\"{n}\" markerHeight=\"{n}\" markerUnits=\"userSpaceOnUse\" orient=\"auto\">\
             <path class=\"head{class}\" d=\"M0,0 L{n},{half} L0,{n} z\"/></marker>\n"
        )
    };
    let markers = if scene.changes.is_some() {
        ["", "-added", "-removed"]
            .into_iter()
            .zip([" same", " added", " removed"])
            .map(|(id, class)| marker(id, class))
            .collect()
    } else {
        marker("", "")
    };
    writeln!(out, "<defs>\n{markers}</defs>").expect("a String takes any write");
    // The page colour is drawn, not assumed: link strokes and labels sit
    // outside every box, and on a host page of the other mode they would
    // vanish.
    writeln!(
        out,
        "<rect class=\"page\" x=\"{}\" y=\"{}\" width=\"{width}\" height=\"{height}\"/>",
        number(-margin),
        number(-margin),
    )
    .expect("a String takes any write");
    let style = Style {
        size: scene.font_size,
    };
    let owners = owners(scene);
    let colour = scene.colour.as_deref();
    let by_ends = overlap::parts_by_ends(scene.shapes.iter().filter(|s| s.role == Role::Link));
    for shape in &scene.shapes {
        out.push_str(&element(
            scene,
            shape,
            style,
            (colour, &owners),
            &by_ends,
            head,
        ));
    }
    out.push_str("</svg>\n");
    let id = head_id(&out);
    out.replace(HEAD_PLACEHOLDER, &id)
}

/// Stands for the marker id until the picture is drawn. It holds a character
/// that `escape` never lets through, so no title or label can contain it.
const HEAD_PLACEHOLDER: &str = "hg-head-\u{0}";

/// The id of the arrow head marker of one picture. An id is unique to an HTML
/// document, not to an SVG, so two pictures inline on one page need two ids or
/// the second draws the marker of the first. The id is a hash of what makes the
/// picture (FNV-1a, 64 bits), so the same input gives the same bytes and two
/// different pictures, such as one scene in two themes, give two ids.
fn head_id(content: &str) -> String {
    let hash = content.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("hg-head-{hash:016x}")
}

fn element(
    scene: &Scene,
    shape: &Shape,
    style: Style,
    (colour, owners): (Option<&str>, &[&str]),
    by_ends: &ByEnds,
    head: &str,
) -> String {
    let class = class(shape, colour, owners);
    // The step mark follows the class on every element that draws a step.
    let attrs = match shape.step {
        Some(step) => format!("class=\"{class}\" data-step=\"{}\"", step.number),
        None => format!("class=\"{class}\""),
    };
    let r = shape.rect;
    match shape.role {
        Role::Group | Role::Thing => format!("<rect {attrs} {} rx=\"4\"/>\n", place(r)),
        // A lane, a bar and a mark have square corners: a lane meets the next
        // lane, and a bar and a mark are too small for a round corner.
        Role::Lane | Role::Activation | Role::Mark => format!("<rect {attrs} {}/>\n", place(r)),
        // Two strokes from corner to corner.
        Role::Rule => {
            let (left, right) = (number(r.x), number(r.x + r.width));
            let (top, bottom) = (number(r.y), number(r.y + r.height));
            format!(
                "<path {attrs} d=\"M{left},{top} L{right},{bottom} M{left},{bottom} L{right},{top}\"/>\n"
            )
        }
        Role::Lifeline | Role::Track | Role::Guide => {
            let path: Vec<String> = shape
                .points
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let pen = if i == 0 { 'M' } else { 'L' };
                    format!("{pen}{},{}", number(p.x), number(p.y))
                })
                .collect();
            format!("<path {attrs} d=\"{}\"/>\n", path.join(" "))
        }
        // The layout puts a link label on its own line, and the text has no
        // background: a colour behind it would have to match the page or the
        // group that it sits on. So the line stops at the label instead, and
        // the label stays where the layout put it. A label of another link
        // between the same two things cuts the line too: both name the pair.
        // So does a label on a line that this link shares with the link of
        // the label, such as the line that two links from one thing leave
        // on: that line stops at the label in both links, or it would pass
        // through the text. The overlap detector decides with the same
        // function, so any other line through a label is a collision.
        Role::Link => {
            let along = |label: &Shape| overlap::meet(shape, label, by_ends) == Meet::Along;
            let holes: Vec<Rect> = scene
                .shapes
                .iter()
                .filter(|s| s.role == Role::Label && (overlap::names(shape, s) || along(s)))
                .map(|s| pad(s.rect))
                .collect();
            let mut d = String::new();
            for run in cut(&shape.points, &holes) {
                for (i, p) in run.iter().enumerate() {
                    let pen = if i == 0 { 'M' } else { 'L' };
                    write!(
                        d,
                        "{}{pen}{},{}",
                        if d.is_empty() { "" } else { " " },
                        number(p.x),
                        number(p.y)
                    )
                    .expect("a String takes any write");
                }
            }
            let width = scene.thickness(shape).map_or_else(String::new, |width| {
                format!(" stroke-width=\"{}\"", number(width))
            });
            let of = (shape.change).map_or_else(String::new, |c| format!("-{}", c.as_str()));
            format!("<path {attrs} d=\"{d}\"{width} marker-end=\"url(#{head}{of})\"/>\n")
        }
        // The baseline comes from the measured face, not from
        // `dominant-baseline`, which renderers treat differently.
        //
        // The width of a label box is its measured width. `textLength` holds
        // the drawn text to that width, so a viewer that falls back to a
        // wider or narrower face squeezes or spreads the label to fit its box
        // instead of overflowing it. In a face with Arial metrics the change
        // is too small to see (SPIKE-19).
        //
        // A character outside the metrics table measures as one em, an
        // over-estimate. Held to that width, an Arabic label draws at twice
        // its natural width, so such a label keeps its natural width.
        Role::Label => {
            let length = if text::holds(&shape.text) && r.width > 0.0 {
                format!(
                    " textLength=\"{}\" lengthAdjust=\"spacingAndGlyphs\"",
                    number(r.width)
                )
            } else {
                String::new()
            };
            format!(
                "<text {attrs} x=\"{}\" y=\"{}\" text-anchor=\"middle\"{length}>{}</text>\n",
                number(r.x + r.width / 2.0),
                number(r.y + text::ascent(style)),
                escape(&shape.text)
            )
        }
    }
}

/// The position and the size of a box as the attributes of a `rect`.
fn place(r: Rect) -> String {
    format!(
        "x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"",
        number(r.x),
        number(r.y),
        number(r.width),
        number(r.height)
    )
}

fn pad(r: Rect) -> Rect {
    Rect {
        x: r.x - LABEL_CUT,
        y: r.y - LABEL_CUT,
        width: r.width + 2.0 * LABEL_CUT,
        height: r.height + 2.0 * LABEL_CUT,
    }
}

/// The parts of the line through `points` that lie outside every hole, each
/// as a run of points from its start to its end.
fn cut(points: &[Point], holes: &[Rect]) -> Vec<Vec<Point>> {
    let mut runs: Vec<Vec<Point>> = Vec::new();
    let mut down = false;
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let at = |t: f64| Point {
            x: a.x + (b.x - a.x) * t,
            y: a.y + (b.y - a.y) * t,
        };
        let mut hidden: Vec<(f64, f64)> = holes.iter().filter_map(|h| inside(a, b, *h)).collect();
        sort::by(&mut hidden, |x, y| x.0.total_cmp(&y.0));
        let mut shown = Vec::new();
        let mut t = 0.0;
        for (t0, t1) in hidden {
            if t0 > t {
                shown.push((t, t0));
            }
            t = f64::max(t, t1);
        }
        if t < 1.0 {
            shown.push((t, 1.0));
        }
        let mut next = false;
        for (start, end) in shown {
            match runs.last_mut() {
                Some(run) if down && start <= 0.0 => run.push(at(end)),
                _ => runs.push(vec![at(start), at(end)]),
            }
            next = end >= 1.0;
        }
        down = next;
    }
    runs
}

/// The part of the segment from `a` to `b` inside `r`, as the range of `t`
/// in `a + (b - a) * t`. `None` when the segment misses `r` or runs along
/// its border: the layout keeps a line of another link that far from a
/// label, and that line stays whole.
fn inside(a: Point, b: Point, r: Rect) -> Option<(f64, f64)> {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    for (p, q) in [
        (-dx, a.x - r.x),
        (dx, r.x + r.width - a.x),
        (-dy, a.y - r.y),
        (dy, r.y + r.height - a.y),
    ] {
        if p.abs() < f64::EPSILON {
            if q <= 0.0 {
                return None;
            }
        } else if p < 0.0 {
            t0 = t0.max(q / p);
        } else {
            t1 = t1.min(q / p);
        }
    }
    (t0 < t1).then_some((t0, t1))
}

/// The role of a shape, the palette slot of its colour fact, then
/// `key-value` for each of its facts.
fn class(shape: &Shape, colour: Option<&str>, owners: &[&str]) -> String {
    let mut class = shape.role.as_str().to_owned();
    if is_reply(shape) {
        class.push_str(" reply");
    }
    if shape.guess {
        class.push_str(" guess");
    }
    if let Some(change) = shape.change {
        class.push(' ');
        class.push_str(change.as_str());
    }
    if matches!(shape.role, Role::Thing | Role::Lane) {
        let owner = shape
            .facts
            .iter()
            .find(|fact| Some(fact.key.as_str()) == colour);
        if let Some(at) = owner.and_then(|fact| owners.iter().position(|o| *o == fact.value)) {
            write!(class, " slot-{}", at % 3 + 1).expect("a String takes any write");
        }
    }
    for fact in &shape.facts {
        write!(class, " {}-{}", token(&fact.key), token(&fact.value))
            .expect("a String takes any write");
    }
    class
}

/// A fact key or value as part of a class name: lower case, with each
/// character that a CSS selector would need to escape replaced by `-`. A quoted
/// value such as `"Platform team"` gives `platform-team`. A letter outside
/// ASCII stays, since a selector takes it as it is.
fn token(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            let c = if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            };
            c.to_lowercase()
        })
        .collect()
}

/// Each distinct value of the colour fact of the scene, in the order of the
/// shapes, so the same file gets the same colours on every run.
fn owners(scene: &Scene) -> Vec<&str> {
    let mut owners: Vec<&str> = Vec::new();
    let Some(key) = &scene.colour else {
        return owners;
    };
    // Lanes come first in a scene, so the slots follow the lanes from top
    // to bottom.
    let things = scene
        .shapes
        .iter()
        .filter(|shape| matches!(shape.role, Role::Thing | Role::Lane));
    let facts = things.flat_map(|shape| &shape.facts);
    for fact in facts.filter(|fact| &fact.key == key) {
        if !owners.contains(&fact.value.as_str()) {
            owners.push(&fact.value);
        }
    }
    owners
}

/// Text as XML character data or as the value of a quoted attribute.
pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // XML 1.0 has no form for these, not even as a reference.
            '\u{fffe}' | '\u{ffff}' => out.push('\u{fffd}'),
            c if u32::from(c) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => out.push('\u{fffd}'),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{escape, token};

    #[test]
    fn escape_replaces_markup_and_drops_characters_xml_cannot_hold() {
        assert_eq!(
            escape("a<b & \"c\" 'd'>\u{1}\u{fffe}\u{ffff}"),
            "a&lt;b &amp; &quot;c&quot; &apos;d&apos;&gt;\u{fffd}\u{fffd}\u{fffd}"
        );
    }

    #[test]
    fn a_token_is_lower_case_with_no_character_a_selector_must_escape() {
        assert_eq!(token("Commerce"), "commerce");
        assert_eq!(token("Platform team"), "platform-team");
        assert_eq!(token("a.b:c/d"), "a-b-c-d");
        assert_eq!(token("Ünï"), "ünï");
    }
}
