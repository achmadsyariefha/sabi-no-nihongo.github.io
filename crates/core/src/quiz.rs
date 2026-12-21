//! Review modes beyond flashcards: type the reading, or pick the meaning
//! from a few choices. Both are graded by the app instead of by the learner.

use serde::{Deserialize, Serialize};

use crate::dict::search_key;
use crate::model::DailyEntry;
use crate::romaji::{from_romaji, to_romaji};

/// How cards are asked on the Review page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QuizMode {
    /// Flip the card and say whether you remembered it.
    #[default]
    Flashcards,
    /// See the word, type its reading in kana or romaji.
    TypeReading,
    /// See the word, pick its meaning from a few choices.
    Choice,
    /// See a sentence with the word hidden, pick which of your words fits
    /// (Phase 15).
    FillBlank,
    /// Put a sentence's shuffled pieces in order, with the English as the
    /// clue (Phase 15).
    BuildSentence,
    /// Hear the word, pick its meaning from a few choices (Phase 16).
    Listen,
}

impl QuizMode {
    pub const ALL: [QuizMode; 6] = [
        QuizMode::Flashcards,
        QuizMode::TypeReading,
        QuizMode::Choice,
        QuizMode::Listen,
        QuizMode::FillBlank,
        QuizMode::BuildSentence,
    ];

    pub fn label(self) -> &'static str {
        match self {
            QuizMode::Flashcards => "Flashcards",
            QuizMode::TypeReading => "Type the reading",
            QuizMode::Choice => "Pick the meaning",
            QuizMode::FillBlank => "Fill the blank",
            QuizMode::BuildSentence => "Build the sentence",
            QuizMode::Listen => "Listen",
        }
    }

    /// Whether questions come from the example sentences, which have to be
    /// loaded first.
    /// Whether the question is the meaning to pick ("Pick the meaning",
    /// "Listen").
    pub fn picks_meaning(self) -> bool {
        matches!(self, QuizMode::Choice | QuizMode::Listen)
    }

    /// Whether saying the word aloud would give the answer away: the modes
    /// that ask for the reading or hide the word.
    pub fn hides_sound(self) -> bool {
        matches!(self, QuizMode::TypeReading | QuizMode::FillBlank)
    }

    pub fn uses_sentences(self) -> bool {
        matches!(self, QuizMode::FillBlank | QuizMode::BuildSentence)
    }
}

/// How many options a multiple-choice question has, at most.
pub const CHOICES: usize = 4;

fn is_kana(c: char) -> bool {
    matches!(c, '\u{3041}'..='\u{309F}' | '\u{30A0}'..='\u{30FF}')
}

/// Text as compared: no spaces or middle dots, then [`search_key`], with
/// long o and e written one way (`おう` and `おお` both as `おお`, `えい` and
/// `ええ` as `ええ`), since romaji `ō` and `ē` can mean either.
fn key(text: &str) -> String {
    let cleaned: String = text.chars().filter(|c| !c.is_whitespace() && !matches!(c, '・' | '･' | '.' | '．')).collect();
    let mut out = String::new();
    let mut prev_vowel = None;
    for c in search_key(&cleaned).chars() {
        let c = match (prev_vowel, c) {
            (Some('o'), 'う') => 'お',
            (Some('e'), 'い') => 'え',
            _ => c,
        };
        prev_vowel = to_romaji(&c.to_string()).chars().last();
        out.push(c);
    }
    out
}

/// Accepted readings of a card, as comparison keys. The saved reading may
/// list several (`きれい、キレイ`); a card with no reading whose word is
/// written in kana is read as itself. Empty when there is nothing to ask.
pub fn reading_answers(entry: &DailyEntry) -> Vec<String> {
    let source = if entry.reading.trim().is_empty() {
        let word = entry.japanese.trim();
        if word.is_empty() || !word.chars().all(|c| is_kana(c) || c.is_whitespace()) {
            return Vec::new();
        }
        word
    } else {
        entry.reading.as_str()
    };
    let mut answers: Vec<String> = source
        .split(['、', ',', '，', ';', '；', '/', '／'])
        .map(key)
        .filter(|k| !k.is_empty())
        .collect();
    answers.dedup();
    answers
}

/// Hints a typed answer can give before you give up (Phase 23).
pub const MAX_HINTS: u8 = 2;

/// What a hint spells out for `entry`: its first saved reading as written,
/// or the word itself when it has no reading. With `word_fallback` off, a
/// card with no reading and kanji in its word has nothing to hint.
pub fn hint_answer(entry: &DailyEntry, word_fallback: bool) -> Option<String> {
    let reading = entry
        .reading
        .split(['、', ',', '，', ';', '；', '/', '／'])
        .map(str::trim)
        .find(|r| !r.is_empty());
    if let Some(r) = reading {
        return Some(r.to_owned());
    }
    let word = entry.japanese.trim();
    let kana = !word.is_empty() && word.chars().all(|c| is_kana(c) || c.is_whitespace());
    (kana || (word_fallback && !word.is_empty())).then(|| word.to_owned())
}

/// The hint after `level` presses: 1 shows the first character, 2 also
/// shows how long the answer is (た…, then た○○). A one-character answer
/// shows its length first. `None` before any press.
pub fn hint(answer: &str, level: u8) -> Option<String> {
    let chars: Vec<char> = answer.chars().filter(|c| !c.is_whitespace()).collect();
    let first = *chars.first()?;
    let rest = "○".repeat(chars.len() - 1);
    match (level, chars.len()) {
        (0, _) => None,
        (1, 1) => Some("○".to_owned()),
        (_, 1) => Some(first.to_string()),
        (1, _) => Some(format!("{first}…")),
        _ => Some(format!("{first}{rest}")),
    }
}

/// Whether `typed` (kana or romaji) is one of the card's readings. `None`
/// when the card has no reading to check or nothing was typed.
pub fn check_reading(entry: &DailyEntry, typed: &str) -> Option<bool> {
    let answers = reading_answers(entry);
    let typed = typed.trim();
    if answers.is_empty() || typed.is_empty() {
        return None;
    }
    Some(typed_key(typed).is_some_and(|k| answers.contains(&k)))
}

/// What was typed (kana, or romaji such as `taberu`) as a comparison key.
/// `None` for romaji that doesn't spell kana.
pub(crate) fn typed_key(typed: &str) -> Option<String> {
    let typed = typed.trim();
    let as_kana = if typed.chars().all(|c| (c as u32) < 0x3000) {
        let joined: String = typed.chars().filter(|c| !c.is_whitespace()).collect();
        from_romaji(&joined)?
    } else {
        typed.to_owned()
    };
    Some(key(&as_kana))
}

/// `text` (kana) as a comparison key.
pub(crate) fn kana_key(text: &str) -> String {
    key(text)
}

/// A multiple-choice question: meanings to show and which one is right.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub options: Vec<String>,
    pub answer: usize,
}

fn same_meaning(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// Builds a question for `card`: its meaning plus up to `CHOICES - 1`
/// other meanings from `pool` (the learner's own words). `None` if the card
/// has no meaning or no other meaning exists. `rand_below(n)` must return a
/// number in `0..n`.
pub fn meaning_choices(card: &DailyEntry, pool: &[DailyEntry], rand_below: impl FnMut(usize) -> usize) -> Option<Choice> {
    meaning_choices_near(card, &[], pool, rand_below)
}

/// The same, taking other meanings from `near` (words easily mixed up with
/// `card`) before the rest of `pool` (Phase 50).
pub fn meaning_choices_near(card: &DailyEntry, near: &[DailyEntry], pool: &[DailyEntry], mut rand_below: impl FnMut(usize) -> usize) -> Option<Choice> {
    let correct = card.translation.trim();
    if correct.is_empty() {
        return None;
    }
    let mut others: Vec<&str> = Vec::new();
    let mut near_count = 0;
    for words in [near, pool] {
        near_count = others.len();
        for e in words {
            let t = e.translation.trim();
            if e.id != card.id && !t.is_empty() && !same_meaning(t, correct) && !others.iter().any(|o| same_meaning(o, t)) {
                others.push(t);
            }
        }
    }
    if others.is_empty() {
        return None;
    }
    // Partial Fisher–Yates: the first picks are a random sample, of the near
    // ones while there are any.
    let take = (CHOICES - 1).min(others.len());
    for i in 0..take {
        let end = if i < near_count { near_count } else { others.len() };
        let j = i + rand_below(end - i);
        others.swap(i, j);
    }
    let mut options: Vec<String> = others[..take].iter().map(|s| (*s).to_owned()).collect();
    let answer = rand_below(options.len() + 1);
    options.insert(answer, correct.to_owned());
    Some(Choice { options, answer })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_show_first_kana_then_length() {
        assert_eq!(hint("たべる", 0), None);
        assert_eq!(hint("たべる", 1).as_deref(), Some("た…"));
        assert_eq!(hint("たべる", 2).as_deref(), Some("た○○"));
        assert_eq!(hint("たべる", 5).as_deref(), Some("た○○"));
        assert_eq!(hint("め", 1).as_deref(), Some("○"));
        assert_eq!(hint("め", 2).as_deref(), Some("め"));
        assert_eq!(hint("", 1), None);
    }

    #[test]
    fn hint_answer_uses_the_first_reading() {
        let e = |jp: &str, rd: &str| card("x", jp, rd, "t");
        assert_eq!(hint_answer(&e("綺麗", " きれい、キレイ"), false).as_deref(), Some("きれい"));
        assert_eq!(hint_answer(&e("コーヒー", ""), false).as_deref(), Some("コーヒー"));
        assert_eq!(hint_answer(&e("猫", ""), false), None);
        assert_eq!(hint_answer(&e("猫", ""), true).as_deref(), Some("猫"));
    }
    use crate::model::EntryDraft;

    fn card(id: &str, japanese: &str, reading: &str, translation: &str) -> DailyEntry {
        let draft = EntryDraft { japanese: japanese.into(), reading: reading.into(), translation: translation.into(), ..Default::default() };
        draft.build(None, || id.into(), "2026-12-01".parse().unwrap(), 0).unwrap()
    }

    #[test]
    fn listen_picks_a_meaning_and_sound_is_held_back_where_it_tells() {
        assert!(QuizMode::Listen.picks_meaning() && QuizMode::Choice.picks_meaning());
        assert!(!QuizMode::Flashcards.picks_meaning());
        assert!(QuizMode::TypeReading.hides_sound() && QuizMode::FillBlank.hides_sound());
        assert!(!QuizMode::Listen.hides_sound());
        assert_eq!(serde_json::to_string(&QuizMode::Listen).unwrap(), r#""listen""#);
    }

    #[test]
    fn readings_accept_kana_and_romaji() {
        let c = card("a", "食べ物", "たべもの", "food");
        assert_eq!(check_reading(&c, "たべもの"), Some(true));
        assert_eq!(check_reading(&c, "タベモノ"), Some(true));
        assert_eq!(check_reading(&c, " tabemono "), Some(true));
        assert_eq!(check_reading(&c, "tabe mono"), Some(true));
        assert_eq!(check_reading(&c, "たべる"), Some(false));
        assert_eq!(check_reading(&c, "food"), Some(false));
        assert_eq!(check_reading(&c, "  "), None);
    }

    #[test]
    fn long_vowels_and_lists() {
        let coffee = card("a", "コーヒー", "", "coffee");
        assert_eq!(reading_answers(&coffee), ["こおひい"]);
        assert_eq!(check_reading(&coffee, "kouhii"), Some(true));
        assert_eq!(check_reading(&coffee, "koohii"), Some(true));
        assert_eq!(check_reading(&coffee, "kōhī"), Some(true));
        let tokyo = card("b", "東京", "とうきょう", "Tokyo");
        assert_eq!(check_reading(&tokyo, "toukyou"), Some(true));
        assert_eq!(check_reading(&tokyo, "tōkyō"), Some(true));
        assert_eq!(check_reading(&card("e", "先生", "せんせい", "teacher"), "sensē"), Some(true));
        assert_eq!(check_reading(&tokyo, "tokyo"), Some(false), "short vowels are a different word");
        let pretty = card("c", "綺麗", "きれい、キレイ", "pretty");
        assert_eq!(reading_answers(&pretty).len(), 1, "kana and katakana are one reading");
        assert_eq!(check_reading(&pretty, "kirei"), Some(true));
        let two = card("d", "今日", "きょう / こんにち", "today");
        assert_eq!(check_reading(&two, "konnichi"), Some(true));
        assert_eq!(check_reading(&two, "kyou"), Some(true));
    }

    #[test]
    fn kanji_without_reading_cannot_be_asked() {
        assert!(reading_answers(&card("a", "猫", "", "cat")).is_empty());
        assert_eq!(check_reading(&card("a", "猫", "", "cat"), "neko"), None);
        assert_eq!(check_reading(&card("b", "ねこ", "", "cat"), "neko"), Some(true));
    }

    #[test]
    fn choices_include_the_answer_once() {
        let pool = vec![
            card("a", "猫", "ねこ", "cat"),
            card("b", "犬", "いぬ", "dog"),
            card("c", "鳥", "とり", "bird"),
            card("d", "魚", "さかな", "fish"),
            card("e", "ねこ", "ねこ", "Cat"),
            card("f", "馬", "うま", "horse"),
        ];
        let mut seed = 7usize;
        let q = meaning_choices(&pool[0], &pool, |n| {
            seed = seed.wrapping_mul(31).wrapping_add(11);
            seed % n
        })
        .unwrap();
        assert_eq!(q.options.len(), CHOICES);
        assert_eq!(q.options[q.answer], "cat");
        assert_eq!(q.options.iter().filter(|o| o.eq_ignore_ascii_case("cat")).count(), 1, "{:?}", q.options);
        let mut sorted = q.options.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), CHOICES);
    }

    #[test]
    fn few_words_give_fewer_or_no_choices() {
        let pool = vec![card("a", "猫", "ねこ", "cat"), card("b", "犬", "いぬ", "dog")];
        let q = meaning_choices(&pool[0], &pool, |n| n - 1).unwrap();
        assert_eq!(q.options, ["dog", "cat"]);
        assert_eq!(q.answer, 1);
        assert_eq!(meaning_choices(&pool[0], &pool[..1], |_| 0), None);
    }

    #[test]
    fn mode_serde_is_camel_case() {
        assert_eq!(serde_json::to_string(&QuizMode::TypeReading).unwrap(), "\"typeReading\"");
        assert_eq!(serde_json::from_str::<QuizMode>("\"choice\"").unwrap(), QuizMode::Choice);
    }
}
