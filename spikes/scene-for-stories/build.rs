//! Copies the layered layout of the crate into this package and applies the
//! patch that pins ranks and lanes. The patch is the list in `PATCH`: each
//! entry replaces one exact text, and the build fails when the text is not in
//! the source once. So the size of the change that lanes needs from the
//! layered layout is the size of `PATCH`.

use std::fs;
use std::path::Path;

const PARTS: [&str; 5] = ["order", "place", "rank", "route", "through"];

const PATCH: &[(&str, &str, &str)] = &[
    // The graph can carry pinned ranks. A pinned graph is a lanes graph: each
    // top-level group is a lane that spans every rank, in the order of the list.
    (
        "layout.rs",
        "    pub labels: Vec<Option<Size>>,\n}\n",
        "    pub labels: Vec<Option<Size>>,\n    pub pin: Option<Pin>,\n}\n\n\
         /// Ranks that the lens fixes. The groups are lanes: each spans every\n\
         /// rank, and they keep the order of the list from top to bottom.\n\
         #[derive(Clone, Debug, Default, PartialEq)]\n\
         pub struct Pin {\n    pub ranks: Vec<usize>,\n}\n",
    ),
    // The rank phase is skipped. A link turns round when it goes to a lower rank.
    (
        "layout.rs",
        "    let (reversed, apart) = orient(graph.nodes.len(), &sets);\n    let ranks = rank::rank(graph.nodes.len(), &apart);\n",
        "    let (reversed, ranks) = match &graph.pin {\n\
         \x20       Some(pin) => (\n\
         \x20           sets.iter().map(|(f, t)| pin.ranks[f[0]] > pin.ranks[t[0]]).collect::<Vec<bool>>(),\n\
         \x20           pin.ranks.clone(),\n\
         \x20       ),\n\
         \x20       None => {\n\
         \x20           let (reversed, apart) = orient(graph.nodes.len(), &sets);\n\
         \x20           (reversed, rank::rank(graph.nodes.len(), &apart))\n\
         \x20       }\n\
         \x20   };\n",
    ),
    // Every lane spans every rank, so its band is as wide as the picture.
    (
        "layout.rs",
        "    let mut steps = Vec::new();\n    let mut paths = Vec::new();\n",
        "    if graph.pin.is_some() {\n\
         \x20       let last = ranks.iter().copied().max().unwrap_or(0);\n\
         \x20       for span in &mut spans {\n\
         \x20           *span = Some((0, last));\n\
         \x20       }\n\
         \x20   }\n\
         \x20   let mut steps = Vec::new();\n    let mut paths = Vec::new();\n",
    ),
    (
        "layout.rs",
        "    /// The first and the last rank of each group that holds a node.\n    spans: Vec<Option<(usize, usize)>>,\n}\n",
        "    /// The first and the last rank of each group that holds a node.\n    spans: Vec<Option<(usize, usize)>>,\n    lanes: bool,\n}\n",
    ),
    (
        "layout.rs",
        "        first_steps,\n        spans,\n    }\n",
        "        first_steps,\n        spans,\n        lanes: graph.pin.is_some(),\n    }\n",
    ),
    // The order of the lanes is the order of the groups, in every round.
    (
        "order.rs",
        "fn group_keys(net: &Net, groups: usize) -> Vec<f64> {\n",
        "fn group_keys(net: &Net, groups: usize) -> Vec<f64> {\n\
         \x20   if net.lanes {\n\
         \x20       return (0..groups).map(real).collect();\n\
         \x20   }\n",
    ),
    // The exchange of neighbours moves a group past another, so lanes skip it.
    (
        "order.rs",
        "fn untangle(net: &mut Net, before: &[Vec<usize>], after: &[Vec<usize>]) {\n",
        "fn untangle(net: &mut Net, before: &[Vec<usize>], after: &[Vec<usize>]) {\n\
         \x20   if net.lanes {\n\
         \x20       return;\n\
         \x20   }\n",
    ),
    // A handoff passes through the lanes between its two owners, and that is
    // what a lanes picture shows. The search that keeps a link out of a
    // group would move the lanes, so lanes skip it.
    (
        "through.rs",
        "pub(super) fn keep_out(net: &mut Net, groups: &[Group], keys: &[f64]) -> usize {\n",
        "pub(super) fn keep_out(net: &mut Net, groups: &[Group], keys: &[f64]) -> usize {\n\
         \x20   if net.lanes {\n\
         \x20       return 0;\n\
         \x20   }\n",
    ),
];

fn main() {
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/horsegirl-core/src");
    println!("cargo::rerun-if-changed=build.rs");
    println!(
        "cargo::rerun-if-changed={}",
        core.join("layout.rs").display()
    );
    let read = |name: &str| {
        let path = if name == "layout" {
            core.join("layout.rs")
        } else {
            core.join("layout").join(format!("{name}.rs"))
        };
        println!("cargo::rerun-if-changed={}", path.display());
        let mut text = fs::read_to_string(&path).expect("the crate holds the layered layout");
        if let Some(at) = text.find("\n#[cfg(test)]\nmod tests {") {
            text.truncate(at + 1);
        }
        let mut text: String = text
            .lines()
            .filter(|line| !line.starts_with("//!"))
            .map(|line| format!("{line}\n"))
            .collect();
        text = text.replace("crate::", "horsegirl_core::");
        for (file, old, new) in PATCH {
            if *file == format!("{name}.rs") {
                assert_eq!(text.matches(old).count(), 1, "{file}: {old}");
                text = text.replace(old, new);
            }
        }
        text
    };
    let mut out = read("layout");
    for part in PARTS {
        let declaration = format!("mod {part};\n");
        assert_eq!(out.matches(&declaration).count(), 1, "{declaration}");
        out = out.replace(&declaration, &format!("mod {part} {{\n{}}}\n", read(part)));
    }
    let target =
        Path::new(&std::env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("layered.rs");
    fs::write(target, out).expect("OUT_DIR takes a file");
}
