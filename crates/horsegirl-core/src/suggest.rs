//! The lenses that a file supports: for each lens on the language card, whether
//! its facts are there, which are missing, or that this version cannot draw it.

use crate::check::LENSES;
use crate::diagnostic::json_string;
use crate::lens::{self, Need};
use crate::model::Model;

/// What a file can do with one lens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// `show <lens>` draws a picture.
    Drawn,
    /// The lens needs facts that the file does not state.
    Missing(Vec<Need>),
    /// This version has no solver for the lens, whatever the facts.
    NotDrawn,
}

/// The state of one lens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub lens: &'static str,
    pub question: &'static str,
    pub state: State,
}

/// The question and the needs of each lens on the card that this version does
/// not draw. A drawn lens states its own, in [`lens::Lens`].
const PLANNED: &[(&str, &str, &[Need])] = &[];

/// Whether the lens `name` of the card draws a story, so that the name after
/// its `of` is the name of a story. A lens that this version does not draw
/// counts too, because its line names the story already.
pub(crate) fn draws_story(name: &str) -> bool {
    lens::find(name).map_or_else(
        || {
            PLANNED
                .iter()
                .any(|(planned, _, needs)| *planned == name && needs.contains(&Need::Story))
        },
        |lens| lens.needs.contains(&Need::Story),
    )
}

/// One suggestion for each lens on the card, in the order of the card.
///
/// # Panics
///
/// When a lens on the card is neither drawn nor in [`PLANNED`]. A test lists
/// the card, so a new lens fails there first.
#[must_use]
pub fn suggest(model: &Model) -> Vec<Suggestion> {
    LENSES
        .iter()
        .map(|&name| {
            if let Some(lens) = lens::find(name) {
                let missing = lens.missing(model, None);
                let state = if missing.is_empty() {
                    State::Drawn
                } else {
                    State::Missing(missing)
                };
                return Suggestion {
                    lens: lens.name,
                    question: lens.question,
                    state,
                };
            }
            let (lens, question, needs) = PLANNED
                .iter()
                .find(|(planned, ..)| *planned == name)
                .expect("each lens of the card is drawn or planned");
            // A lens that waits on a solver is still not drawn when its facts
            // are there; only a missing fact is worth an agent's next edit.
            let missing = lens::missing_of(needs, model, None);
            let state = if missing.is_empty() {
                State::NotDrawn
            } else {
                State::Missing(missing)
            };
            Suggestion {
                lens,
                question,
                state,
            }
        })
        .collect()
}

impl Need {
    /// What to add to the file, as a sentence.
    #[must_use]
    pub fn advice(self) -> &'static str {
        match self {
            Need::Links => "a link. Add one with `->`, as in `Web app -> API gateway`",
            Need::Story => "a story. Add one with `story <name> { ... }`",
            Need::Focus => {
                "a thing at the centre. Add a link, as in `Web app -> Payments`, and write `show rings from Payments`"
            }
            Need::Size => {
                "a number on a thing. Add it in braces, as in `Orders { size: 120 }`, or name another fact: `show weight { area: lines }`"
            }
            Need::Owner => {
                "two values of `owner`. Add each in braces, as in `Orders { owner: Commerce }` and `Postgres { owner: Platform }`"
            }
        }
    }
}

impl Suggestion {
    /// One line: the lens, its state and the question it answers.
    #[must_use]
    pub fn text(&self) -> String {
        let state = match &self.state {
            State::Drawn => "drawn".to_owned(),
            State::NotDrawn => "not drawn by this version".to_owned(),
            State::Missing(needs) => {
                let advice: Vec<_> = needs.iter().map(|need| need.advice()).collect();
                format!("needs {}", advice.join(" and "))
            }
        };
        format!("{}: {state}. {}", self.lens, self.question)
    }

    /// The suggestion as one JSON object on one line.
    #[must_use]
    pub fn to_json(&self) -> String {
        let (state, missing) = match &self.state {
            State::Drawn => ("drawn", Vec::<String>::new()),
            State::NotDrawn => ("not-drawn", Vec::<String>::new()),
            State::Missing(needs) => ("missing", needs.iter().map(ToString::to_string).collect()),
        };
        let missing: Vec<_> = missing.iter().map(|need| json_string(need)).collect();
        format!(
            "{{\"lens\":{},\"state\":{},\"missing\":[{}],\"question\":{}}}",
            json_string(self.lens),
            json_string(state),
            missing.join(","),
            json_string(self.question)
        )
    }
}
