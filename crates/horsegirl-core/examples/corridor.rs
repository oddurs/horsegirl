//! Times the layout of one wide corridor: two ranks of `n` boxes. Every box
//! of the first rank leaves a trunk into the corridor, so the route phase
//! orders `n` trunks at once. The shape `ring` links
//! `from i -> to i, to (i+1 mod n)`. The shape `pairs` links
//! `from i -> to i, to (i xor 1)`, which ties the trunks in `n / 2` loops.
//!
//! ```sh
//! cargo run --release -p horsegirl-core --example corridor -- 1600 pairs
//! ```

use std::fmt::Write as _;
use std::time::Instant;

use horsegirl_core::layout::{Options, layout};
use horsegirl_core::lens::{FLOW, bind};
use horsegirl_core::model::lower;
use horsegirl_core::syntax::parse;
use horsegirl_core::text::Style;

fn main() {
    let count: usize = std::env::args()
        .nth(1)
        .map_or(Ok(1600), |count| count.parse())
        .expect("the argument is the number of boxes in one rank");
    let shape = std::env::args().nth(2).unwrap_or_else(|| "ring".to_owned());
    let mut source = String::new();
    for i in 0..count {
        let next = match shape.as_str() {
            "ring" => (i + 1) % count,
            "pairs" => i ^ 1,
            _ => panic!("the shape is ring or pairs, not {shape}"),
        };
        writeln!(source, "from {i} -> to {i}, to {next}").expect("a String takes any write");
    }
    let model = lower(&parse(&source).tree);
    let bound = bind(&model, &FLOW, Style { size: 14.0 });
    let start = Instant::now();
    let picture = layout(&bound.graph, &Options::PIXELS, None);
    let took = start.elapsed();
    println!(
        "{shape} n = {count}: layout of {} nodes took {:.3} s",
        picture.nodes.len(),
        took.as_secs_f64()
    );
}
