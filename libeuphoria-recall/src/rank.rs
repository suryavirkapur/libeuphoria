use std::collections::{HashMap, HashSet};

/// Reciprocal Rank Fusion: keeps a first place in one ranking from deciding everything.
const RRF_K: f32 = 60.0;
const BM25_K1: f32 = 1.2;
const BM25_B: f32 = 0.75;

/// A short note, wherever it is stored.
#[derive(Clone, Copy, Debug, Default)]
pub struct Note<'a> {
    /// Unique. Of notes that are otherwise equal the higher id is first.
    pub id: &'a str,
    pub text: &'a str,
    /// Must never be missed, so it comes before everything else whatever the query is.
    pub pinned: bool,
    /// How often it was confirmed or used after it was first written.
    pub repeats: i64,
    /// Days since its content was last known to be true.
    pub age_days: f32,
}

/// Bounded popularity (at most 1.5) times factual age, with a half-life of about 69 days.
pub fn liveliness(repeats: i64, age_days: f32) -> f32 {
    let boost = 1.0 + (0.1 * (1.0 + repeats.max(0) as f32).ln()).min(0.5);
    boost * (-0.01 * age_days.max(0.0)).exp()
}

/// The places of all notes, best first. Pinned notes lead, and notes that share nothing with the
/// query come last, the liveliest of them first. The order of the input changes nothing.
pub fn rank(notes: &[Note], query: &str) -> Vec<usize> {
    let lively: Vec<f32> = notes
        .iter()
        .map(|note| liveliness(note.repeats, note.age_days))
        .collect();
    let newer = |a: usize, b: usize| notes[b].id.cmp(notes[a].id);
    let query = fold(query);
    let texts: Vec<String> = notes.iter().map(|note| fold(note.text)).collect();
    let mut fused = vec![0.0f32; notes.len()];
    for scores in [bm25(&texts, &query), alike(&texts, &query)] {
        let mut places: Vec<(usize, f32)> = scores
            .into_iter()
            .enumerate()
            .filter(|(_, score)| *score > 0.0)
            .map(|(at, score)| (at, score * lively[at]))
            .collect();
        places.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| newer(a.0, b.0)));
        for (place, (at, _)) in places.into_iter().enumerate() {
            fused[at] += 1.0 / (RRF_K + place as f32 + 1.0);
        }
    }
    let mut order: Vec<usize> = (0..notes.len()).collect();
    order.sort_by(|&a, &b| {
        notes[b]
            .pinned
            .cmp(&notes[a].pinned)
            .then_with(|| fused[b].total_cmp(&fused[a]))
            .then_with(|| lively[b].total_cmp(&lively[a]))
            .then_with(|| newer(a, b))
    });
    order
}

/// Small letters, and one spelling for what Arabic writes in several ways.
fn fold(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{640}' | '\u{64b}'..='\u{65f}' | '\u{670}'))
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            '\u{660}'..='\u{669}' => (b'0' + (c as u32 - 0x660) as u8) as char,
            '\u{6f0}'..='\u{6f9}' => (b'0' + (c as u32 - 0x6f0) as u8) as char,
            c => c,
        })
        .collect()
}

/// Vowel signs belong to the word in Hindi and others, though they are no letters by themselves.
fn in_word(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '\u{900}'..='\u{dff}' if !matches!(c, '।' | '॥'))
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !in_word(c))
        .filter(|word| !word.is_empty())
        .map(|word| {
            // "flights" finds "flight", and "المطعم" finds "مطعم".
            let long = word.chars().count() > 3;
            if long && word.is_ascii() && word.ends_with('s') && !word.ends_with("ss") {
                &word[..word.len() - 1]
            } else {
                word.strip_prefix("ال")
                    .filter(|rest| rest.chars().count() > 2)
                    .unwrap_or(word)
            }
        })
}

/// A word counts for more when few notes have it, and in a short note.
fn bm25(texts: &[String], query: &str) -> Vec<f32> {
    let wanted: HashSet<&str> = words(query).filter(|w| w.chars().count() > 1).collect();
    let notes: Vec<Vec<&str>> = texts.iter().map(|text| words(text).collect()).collect();
    let all = notes.len() as f32;
    let average = (notes.iter().map(Vec::len).sum::<usize>() as f32 / all.max(1.0)).max(1.0);
    let mut found: HashMap<&str, Vec<(usize, f32)>> = HashMap::new();
    for (at, note) in notes.iter().enumerate() {
        for word in note.iter().filter(|word| wanted.contains(*word)) {
            let places = found.entry(word).or_default();
            match places.last_mut() {
                Some((last, times)) if *last == at => *times += 1.0,
                _ => places.push((at, 1.0)),
            }
        }
    }
    // In one order: adding floats in another can change the last digit, and with it a tie.
    let mut found: Vec<_> = found.into_iter().collect();
    found.sort_by_key(|(word, _)| *word);
    let mut scores = vec![0.0; notes.len()];
    for (_, places) in found {
        let with = places.len() as f32;
        let rare = (1.0 + (all - with + 0.5) / (with + 0.5)).ln();
        for (at, times) in places {
            let length = 1.0 - BM25_B + BM25_B * notes[at].len() as f32 / average;
            scores[at] += rare * times * (BM25_K1 + 1.0) / (times + BM25_K1 * length);
        }
    }
    scores
}

type Pieces = HashMap<[char; 3], u32>;

fn pieces(text: &str) -> Pieces {
    let letters: Vec<char> = text.chars().collect();
    let mut pieces = Pieces::new();
    for three in letters.windows(3) {
        if three.iter().all(|c| in_word(*c)) {
            *pieces.entry([three[0], three[1], three[2]]).or_default() += 1;
        }
    }
    pieces
}

/// Cosine of the letter triples, which "vegetarian" and "vegetables" share where words do not.
fn alike(texts: &[String], query: &str) -> Vec<f32> {
    // Whole numbers, so that the order of a map cannot change a sum.
    let size = |pieces: &Pieces| pieces.values().map(|n| u64::from(n * n)).sum::<u64>();
    let wanted = pieces(query);
    let wanted_size = size(&wanted);
    texts
        .iter()
        .map(|text| {
            let own = pieces(text);
            let common: u64 = own
                .iter()
                .filter_map(|(piece, n)| Some(u64::from(n * wanted.get(piece)?)))
                .sum();
            if common == 0 {
                return 0.0;
            }
            common as f32 / ((size(&own) * wanted_size) as f32).sqrt()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(text: &str) -> Note<'_> {
        Note {
            id: text,
            text,
            ..Note::default()
        }
    }

    fn first<'a>(notes: &[Note<'a>], query: &str) -> &'a str {
        notes[rank(notes, query)[0]].text
    }

    #[test]
    fn finds_words_pieces_and_rare_words() {
        let many: Vec<String> = (0..50)
            .map(|n| format!("Likes the food at place {n}"))
            .collect();
        let mut notes: Vec<Note> = many.iter().map(|text| note(text)).collect();
        notes.push(note("Is a vegetarian"));
        notes.push(note("Flies from Dubai and wants a window seat"));
        notes.push(note("Likes sushi"));
        assert_eq!(
            first(&notes, "book flights from Dubai"),
            "Flies from Dubai and wants a window seat"
        );
        assert_eq!(first(&notes, "dinner with vegetables"), "Is a vegetarian");
        assert_eq!(first(&notes, "food, maybe sushi"), "Likes sushi");
        notes[7].pinned = true;
        assert_eq!(first(&notes, "sushi"), many[7]);
    }

    #[test]
    fn reads_arabic_and_hindi_as_they_are_written() {
        let notes = [
            note("يعمل في بنك"),
            note("يحب المطعم الإيراني"),
            note("Works at a bank"),
        ];
        assert_eq!(first(&notes, "أريد مطعمًا"), "يحب المطعم الإيراني");
        assert_eq!(first(&notes, "ايراني"), "يحب المطعم الإيراني");
        let notes = [
            note("बैंक में काम करती है"),
            note("शाकाहारी है"),
            note("चाय पसंद है"),
        ];
        assert_eq!(first(&notes, "शाकाहारी खाना"), "शाकाहारी है");
        assert_eq!(words("शाकाहारी है।").collect::<Vec<_>>(), ["शाकाहारी", "है"]);
        assert_eq!(fold("٢٠٢٧ ۲۰۲۷"), "2027 2027");
    }

    #[test]
    fn age_and_repetition_only_settle_what_fits_alike() {
        let aged = |text, age_days, repeats| Note {
            age_days,
            repeats,
            ..note(text)
        };
        assert_eq!(
            first(&[aged("Tea A", 200.0, 0), aged("Tea B", 1.0, 0)], "tea"),
            "Tea B"
        );
        assert_eq!(
            first(&[aged("Tea B", 1.0, 0), aged("Tea A", 1.0, 8)], "tea"),
            "Tea A"
        );
        assert_eq!(
            first(&[aged("Has a cat", 0.0, 999), aged("Tea", 300.0, 0)], "tea"),
            "Tea"
        );
        assert_eq!(liveliness(i64::MAX, 0.0), 1.5);
        assert!((liveliness(0, 69.3) - 0.5).abs() < 0.01);
    }

    #[test]
    fn the_order_of_the_input_changes_nothing() {
        let texts: Vec<String> = (0..40)
            .map(|n| format!("Tea with friend {}", n % 7))
            .collect();
        let ids: Vec<String> = (0..40).map(|n| format!("{n:02}")).collect();
        let mut notes: Vec<Note> = texts
            .iter()
            .zip(&ids)
            .map(|(text, id)| Note {
                id,
                text,
                ..Note::default()
            })
            .collect();
        let ids = |notes: &[Note]| -> Vec<String> {
            let order = rank(notes, "tea with friend 3 and friend 5");
            order.iter().map(|at| notes[*at].id.to_string()).collect()
        };
        let expected = ids(&notes);
        for by in 1..40 {
            notes.rotate_left(by);
            assert_eq!(ids(&notes), expected);
        }
    }

    #[test]
    fn nothing_to_rank_is_no_trouble() {
        assert!(rank(&[], "tea").is_empty());
        assert_eq!(rank(&[note(""), note("Tea")], ""), [1, 0]);
    }
}
