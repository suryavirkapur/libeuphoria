//! Jev, TypeSafe's decision model: yes-or-no questions in, probabilities out.
//!
//! It gives an opinion on what to read or skip. Never let it alone allow, send or delete anything, and
//! always have a way to go on without an answer.

use serde_json::{json, Map, Value};

use crate::Note;

/// One version and not "latest": the probability of the same thing differs between versions, and with
/// it where to cut. This one is kept until at least December 2028.
pub const MODEL: &str = "jev-1.16.0";
/// OpenRouter answers the same requests at `https://openrouter.ai/api/v1`, under its own model names.
pub const BASE_URL: &str = "https://api.typesafe.ai/v1";

/// Does knowing a note help with the message?
pub const HELPS: &str =
    "Would knowing `note` about the person help to do what they ask for in `message`?";
/// For taking notes: which old ones may be repeated or outdated by the message?
pub const SAME_THING: &str =
    "Is `note` about the same thing as something the person says in `message`?";
/// For a vault of knowledge rather than facts about a person.
pub const ANSWERS: &str = "Does `note` help to answer or carry out `message`?";
/// Is it worth asking an expensive model for facts in this message?
pub const NOTEWORTHY: &str = "Does `message` say something lasting about the person who wrote it, \
    such as who they are, where they live, their family, pets, work, health, tastes, needs or habits, \
    or say that something like that has changed?";

/// Where a yes begins for a note. A starting point, not a calibrated result.
pub const FITS_FROM: f32 = 0.3;
/// Lower, since a fact that is missed is gone and one call too many costs little.
pub const NOTEWORTHY_FROM: f32 = 0.2;

/// Jev takes 64,000 tokens in a request and 32,000 for the state and one question. Counted in bytes
/// of JSON this leaves room for text with many tokens to a byte.
const ALL_BYTES: usize = 120_000;
const TEXT_CHARS: usize = 4_000;

fn short(text: &str) -> &str {
    text.char_indices()
        .nth(TEXT_CHARS)
        .map_or(text, |(at, _)| &text[..at])
}

/// What to send to `{BASE_URL}/systemone`, with the key as a bearer token.
pub fn request(model: &str, message: &str, questions: &[Value]) -> Value {
    // Jev does not see the ids.
    let questions: Map<String, Value> = questions
        .iter()
        .enumerate()
        .map(|(n, asked)| {
            (
                n.to_string(),
                json!({ "type": "noul", "instructions": asked }),
            )
        })
        .collect();
    json!({ "model": model, "state": { "message": short(message) }, "questions": questions })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    /// How likely a yes is, from 0 to 1, in the order of the questions.
    pub odds: Vec<f32>,
    /// Input tokens, which are what Jev charges for.
    pub tokens: usize,
}

/// Reads the answer to `questions` questions. All of them or `None`.
pub fn read(answer: &Value, questions: usize) -> Option<Answer> {
    let odds = (0..questions).map(|n| {
        let odds = answer["answers"][n.to_string()]["noul"].as_f64()?;
        (0.0..=1.0).contains(&odds).then_some(odds as f32)
    });
    Some(Answer {
        odds: odds.collect::<Option<_>>()?,
        tokens: answer["usage"]["input_tokens"].as_u64()? as usize,
    })
}

/// One question about each note, and what to make of the answers.
#[derive(Clone, Debug)]
pub struct Picking {
    questions: Vec<Value>,
    /// The place of the note each question is about.
    places: Vec<usize>,
    pinned: Vec<usize>,
}

impl Picking {
    /// Asks `question` about the notes in `order`, which comes from [`crate::rank`]. Pinned notes need no
    /// asking. When there are more than one request takes, the last in the order are left out.
    pub fn new(notes: &[Note], order: &[usize], question: &str) -> Self {
        let (pinned, rest): (Vec<usize>, Vec<usize>) =
            order.iter().partition(|at| notes[**at].pinned);
        let mut size = 0;
        let (questions, places) = rest
            .into_iter()
            .map(|at| {
                (
                    json!({ "question": question, "note": short(notes[at].text) }),
                    at,
                )
            })
            .take_while(|(asked, _)| {
                size += asked.to_string().len();
                size <= ALL_BYTES
            })
            .unzip();
        Self {
            questions,
            places,
            pinned,
        }
    }

    /// Empty when there is nothing to ask.
    pub fn questions(&self) -> &[Value] {
        &self.questions
    }

    /// The pinned notes, and then those with a yes `from` that likely on, the likeliest first. Equals
    /// stay in the order they were asked in. The second number is `None` for pinned ones.
    pub fn picked(&self, odds: &[f32], from: f32) -> Vec<(usize, Option<f32>)> {
        let mut yes: Vec<(usize, Option<f32>)> = self
            .places
            .iter()
            .zip(odds)
            .filter(|(_, odds)| **odds >= from)
            .map(|(at, odds)| (*at, Some(*odds)))
            .collect();
        yes.sort_by(|a, b| b.1.unwrap_or(0.0).total_cmp(&a.1.unwrap_or(0.0)));
        let pinned = self.pinned.iter().map(|at| (*at, None));
        pinned.chain(yes).collect()
    }
}

#[cfg(feature = "client")]
pub use client::Client;

#[cfg(feature = "client")]
mod client {
    use std::time::Duration;

    use serde_json::Value;

    use super::{read, request, Answer, BASE_URL, MODEL};

    /// A blocking client, for command lines. It has no `Debug`, since it holds the key.
    pub struct Client {
        agent: ureq::Agent,
        key: String,
        base_url: String,
        model: String,
    }

    impl Client {
        pub fn new(key: &str, base_url: Option<&str>, model: Option<&str>) -> Self {
            let agent = ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(5))
                // The key goes nowhere else.
                .redirects(0)
                .build();
            Self {
                agent,
                key: key.into(),
                base_url: base_url.unwrap_or(BASE_URL).trim_end_matches('/').into(),
                model: model.unwrap_or(MODEL).into(),
            }
        }

        /// Asked once. The error says what went wrong and never repeats what was asked.
        pub fn ask(&self, message: &str, questions: &[Value]) -> Result<Answer, String> {
            let sent = self
                .agent
                .post(&format!("{}/systemone", self.base_url))
                .set("Authorization", &format!("Bearer {}", self.key))
                .send_json(request(&self.model, message, questions));
            let answer = match sent {
                Ok(answer) if answer.status() == 200 => answer,
                Ok(answer) | Err(ureq::Error::Status(_, answer)) => {
                    return Err(format!("Jev answered with status {}", answer.status()))
                }
                Err(ureq::Error::Transport(err)) => {
                    return Err(format!("Jev is out of reach: {}", err.kind()))
                }
            };
            let answer = answer.into_json::<Value>().ok();
            answer
                .and_then(|answer| read(&answer, questions.len()))
                .ok_or_else(|| "Jev's answer could not be read".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rank;

    #[test]
    fn an_answer_counts_only_when_it_is_whole() {
        let whole = json!({ "usage": { "input_tokens": 12 }, "answers": {
            "1": { "type": "noul", "noul": 0.25 }, "0": { "type": "noul", "noul": 1 } } });
        let answer = Answer {
            odds: vec![1.0, 0.25],
            tokens: 12,
        };
        assert_eq!(read(&whole, 2), Some(answer));
        assert_eq!(read(&whole, 3), None);
        let odd = json!({ "usage": { "input_tokens": 1 }, "answers": { "0": { "noul": 1.5 } } });
        assert_eq!(read(&odd, 1), None);
        assert_eq!(
            read(&json!({ "answers": { "0": { "noul": 0.5 } } }), 1),
            None
        );
    }

    #[test]
    fn picks_by_probability_and_always_keeps_what_is_pinned() {
        let texts = ["Is a vegetarian", "Allergic to nuts", "Works at a bank"];
        let mut notes = texts.map(|text| Note {
            id: text,
            text,
            ..Note::default()
        });
        notes[1].pinned = true;
        let order = rank(&notes, "ماذا آكل");
        let picking = Picking::new(&notes, &order, HELPS);
        let asked: Vec<&str> = picking
            .questions()
            .iter()
            .map(|asked| asked["note"].as_str().unwrap())
            .collect();
        assert_eq!(asked, ["Works at a bank", "Is a vegetarian"]);
        assert_eq!(
            picking.picked(&[0.1, 0.8], FITS_FROM),
            [(1, None), (0, Some(0.8))]
        );
        assert_eq!(picking.picked(&[0.1, 0.2], FITS_FROM), [(1, None)]);
        let sent = request(MODEL, "ماذا آكل", picking.questions());
        assert_eq!(sent["questions"]["1"]["instructions"]["question"], HELPS);
        assert_eq!(sent["questions"]["1"]["type"], "noul");
    }

    #[test]
    fn a_request_stays_within_what_jev_takes() {
        let long = "م".repeat(9_000);
        let notes = vec![
            Note {
                text: &long,
                ..Note::default()
            };
            100
        ];
        let order: Vec<usize> = (0..100).collect();
        let picking = Picking::new(&notes, &order, ANSWERS);
        assert!(!picking.questions().is_empty() && picking.questions().len() < 100);
        let sent = request(MODEL, &long, picking.questions());
        assert!(sent.to_string().len() < ALL_BYTES + 20_000);
    }
}
