//! The frozen questions about this project, which `scripts/eval-project.py` asks the vault, asked of
//! `rank` alone. Small, English and written by the maintainers: a guard against getting worse and no
//! proof of quality elsewhere.

use std::fs;
use std::path::Path;

use libeuphoria_recall::{rank, Note};
use serde_json::Value;

/// Questions whose first right note is first, and among the first three.
fn score(questions: &str) -> (usize, usize, usize) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/evals/real-project");
    let notes: Vec<(String, String)> = fs::read_dir(root.join("after"))
        .unwrap()
        .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
        .map(|raw| {
            let (head, body) = raw[4..].split_once("\n---\n").unwrap();
            let id = head.lines().find_map(|line| line.strip_prefix("id: "));
            (id.unwrap().trim_matches(['\'', '"']).into(), body.into())
        })
        .collect();
    let notes: Vec<Note> = notes
        .iter()
        .map(|(id, text)| Note {
            id,
            text,
            ..Note::default()
        })
        .collect();
    let asked: Value =
        serde_json::from_str(&fs::read_to_string(root.join(questions)).unwrap()).unwrap();
    let asked = asked["queries"].as_array().unwrap();
    let mut score = (0, 0, asked.len());
    for case in asked {
        let right = case["relevant_ids"].as_array().unwrap();
        let order = rank(&notes, case["query"].as_str().unwrap());
        let at = order[..3]
            .iter()
            .position(|at| right.iter().any(|id| id == notes[*at].id));
        score.0 += usize::from(at == Some(0));
        score.1 += usize::from(at.is_some());
    }
    score
}

#[test]
fn finds_the_projects_own_notes() {
    let (main, shadow) = (score("questions.json"), score("shadow-questions.json"));
    println!("first, among three, asked: main {main:?}, shadow {shadow:?}");
    assert!(main >= (16, 18, 20) && main.1 >= 18, "{main:?}");
    assert!(shadow >= (7, 10, 10) && shadow.1 >= 10, "{shadow:?}");
}
