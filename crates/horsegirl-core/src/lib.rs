//! horsegirl: an agent-first diagram language.
//!
//! The crate is at the start of its roadmap. Today it carries the one-page
//! language card that an agent reads before it writes a file, the parser that
//! reads a file into a lossless tree, the diagnostics it gives with their
//! codes, the model that the tree lowers into, the checks that read the
//! model, the formatter that prints the tree in one canonical form, the text
//! measurement that sizes each node to its label, the layered layout that
//! places the nodes of a flow and routes its links, the lenses that bind the
//! facts to the channels of a picture, the scene of positioned
//! shapes that every backend draws, the overlap detector that reads a scene,
//! the read-back that states a scene as text, the SVG backend that draws
//! it, the text backend that draws a scene in cells for a terminal, the pictures of a file, one for each `show` line, the questions
//! about paths and owners that a file answers, the reader that converts a
//! Mermaid flowchart, verify, which finds a citation that no longer holds, and
//! the tables that `load` joins to a file as facts.

pub mod add;
pub mod check;
pub mod codes;
pub mod data;
pub mod describe;
pub mod diagnostic;
pub mod diff;
pub mod format;
pub mod import;
pub mod layout;
pub mod lens;
pub mod mermaid;
pub mod model;
pub mod overlap;
pub mod picture;
pub mod query;
pub mod scene;
mod sort;
pub mod suggest;
pub mod svg;
pub mod syntax;
pub mod terminal;
pub mod text;
pub mod theme;
pub mod verify;

/// The whole language on one page.
///
/// An agent has never seen horsegirl, so the specification must fit in a
/// prompt. This text is that specification, and `horsegirl spec` prints it.
pub const SPEC: &str = include_str!("spec.txt");

/// The number of rules in the language card.
///
/// The count is part of the promise ("five rules"), so a test holds it.
#[must_use]
pub fn rule_count() -> usize {
    SPEC.lines()
        .filter(|line| line.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_has_five_rules() {
        assert_eq!(rule_count(), 5);
    }

    #[test]
    fn the_card_fits_in_a_prompt() {
        // One page: a model reads it once. Growth past this needs a decision.
        assert!(SPEC.split_whitespace().count() < 200);
    }
}
