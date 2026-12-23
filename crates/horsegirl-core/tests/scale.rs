//! A large file costs time in line with its size.
//!
//! Native only: the bound is far from the time of a linear check, so it holds
//! on a busy machine and in a debug build, and not in the WebAssembly runner.
#![cfg(not(target_family = "wasm"))]

use std::fmt::Write;
use std::time::{Duration, Instant};

use horsegirl_core::check::check;

/// Far above what the file takes, and far below what a step that reads every
/// thing for each thing takes.
const MOST: Duration = Duration::from_secs(60);

#[test]
fn a_weight_file_of_twenty_thousand_things_is_checked_in_time() {
    let mut text = String::from("show weight where team is x\n");
    for group in 0..1000 {
        let parts: Vec<String> = (0..19).map(|part| format!("T{group}-{part}")).collect();
        writeln!(text, "G{group} {{ {} }}", parts.join(", ")).unwrap();
        writeln!(text, "G{group} {{ team: x }}").unwrap();
        for (size, part) in parts.iter().enumerate() {
            writeln!(text, "{part} {{ size: {}, team: x }}", size + 1).unwrap();
        }
    }
    let start = Instant::now();
    let found = check(&text);
    let took = start.elapsed();
    assert!(found.iter().all(|d| !d.code.starts_with('E')), "{found:?}");
    assert!(took < MOST, "check took {took:?}");
}
