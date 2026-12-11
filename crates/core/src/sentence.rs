//! Sentence quizzes (Phase 15), built from the Tatoeba example sentences:
//! "Fill the blank" hides the word in a sentence and asks which of your
//! words fits; "Build the sentence" shuffles a sentence's pieces and asks
//! for them in order, with the English as the clue.

use crate::dict::{Dictionary, Word, search_key};
use crate::examples::Example;
use crate::model::DailyEntry;
use crate::quiz::CHOICES;

/// The dictionary word a saved word stands for: written the same (or, for a
/// kana word, read the same) and, if the saved word has a reading, sharing
/// it. A word whose first spelling matches is preferred.
pub fn dictionary_word<'a>(entry: &DailyEntry, dict: &'a Dictionary) -> Option<&'a Word> {
    let japanese = entry.japanese.trim();
    if japanese.is_empty() {
        return None;
    }
    let readings: Vec<String> = entry
        .reading
        .split(['、', ',', '，', ';', '；', '/', '／'])
        .map(search_key)
        .filter(|r| !r.is_empty())
        .collect();
    let key = search_key(japanese);
    dict.search(japanese, 20)
        .into_iter()
        .filter(|w| w.written.iter().any(|s| s == japanese) || ((w.written.is_empty() || w.usually_kana) && w.readings.iter().any(|r| search_key(r) == key)))
        .filter(|w| readings.is_empty() || w.readings.iter().any(|r| readings.contains(&search_key(r))))
        .min_by_key(|w| w.written.first().map(String::as_str) != Some(japanese))
}

fn is_kanji(c: char) -> bool {
    matches!(c, '\u{4e00}'..='\u{9fff}' | '\u{3400}'..='\u{4dbf}' | '々' | '〆' | 'ヶ')
}

fn is_hiragana(c: char) -> bool {
    matches!(c, '\u{3041}'..='\u{309f}')
}

/// Where the word is in the sentence, as a byte range: the word as saved,
/// then its readings, then (for a word ending in kana after a kanji, like
/// 食べる) shorter stems down to the kanji, since the sentence may use
/// another form (食べよう).
pub fn find_word(sentence: &str, entry: &DailyEntry) -> Option<std::ops::Range<usize>> {
    let japanese = entry.japanese.trim();
    let mut forms: Vec<String> = vec![japanese.to_owned()];
    forms.extend(entry.reading.split(['、', ',', '，', ';', '；', '/', '／']).map(|r| r.trim().to_owned()));
    let chars: Vec<char> = japanese.chars().collect();
    if chars.iter().any(|&c| is_kanji(c)) {
        let mut end = chars.len();
        while end > 1 && is_hiragana(chars[end - 1]) {
            end -= 1;
            if chars[..end].iter().any(|&c| is_kanji(c)) {
                forms.push(chars[..end].iter().collect());
            }
        }
    }
    forms
        .iter()
        .filter(|f| !f.is_empty())
        .find_map(|f| sentence.find(f.as_str()).map(|start| start..start + f.len()))
}

/// A "Fill the blank" question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FillBlank {
    pub before: String,
    pub after: String,
    /// What was hidden, as written in the sentence.
    pub hidden: String,
    pub english: String,
    pub example_url: String,
    /// Words to pick from (as saved), and which is right.
    pub options: Vec<String>,
    pub answer: usize,
}

/// Builds a "Fill the blank" question for `card` from its sentences: one
/// that contains the word, with the card and up to `CHOICES - 1` other
/// saved words as options. `None` if no sentence has the word or there is
/// no other word to choose from. `rand_below(n)` returns a number in `0..n`.
pub fn fill_blank(card: &DailyEntry, sentences: &[&Example], pool: &[DailyEntry], mut rand_below: impl FnMut(usize) -> usize) -> Option<FillBlank> {
    let usable: Vec<(&Example, std::ops::Range<usize>)> =
        sentences.iter().filter_map(|s| find_word(&s.japanese, card).map(|r| (*s, r))).collect();
    if usable.is_empty() {
        return None;
    }
    let correct = card.japanese.trim();
    let mut others: Vec<&str> = Vec::new();
    for e in pool {
        let w = e.japanese.trim();
        if e.id != card.id && !w.is_empty() && w != correct && !others.contains(&w) {
            others.push(w);
        }
    }
    if others.is_empty() {
        return None;
    }
    let (example, range) = &usable[rand_below(usable.len())];
    let take = (CHOICES - 1).min(others.len());
    for i in 0..take {
        let j = i + rand_below(others.len() - i);
        others.swap(i, j);
    }
    let mut options: Vec<String> = others[..take].iter().map(|s| (*s).to_owned()).collect();
    let answer = rand_below(options.len() + 1);
    options.insert(answer, correct.to_owned());
    let s = &example.japanese;
    Some(FillBlank {
        before: s[..range.start].to_owned(),
        after: s[range.end..].to_owned(),
        hidden: s[range.clone()].to_owned(),
        english: example.english.clone(),
        example_url: example.url(),
        options,
        answer,
    })
}

/// Splits a Japanese sentence into pieces to put in order: each piece is
/// a run of kanji, katakana or other text followed by the kana and
/// punctuation after it (果物を, 食べるべきです), roughly a phrase.
/// Opening brackets start a piece; final punctuation stays on the last one.
pub fn pieces(sentence: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut in_tail = false;
    for c in sentence.trim().chars() {
        let tail = is_hiragana(c) || matches!(c, '、' | '。' | '！' | '？' | '!' | '?' | '」' | '』' | '）' | ')' | '…' | '〜' | '～' | '・');
        if !tail && in_tail && !current.is_empty() {
            out.push(std::mem::take(&mut current));
            in_tail = false;
        }
        if c.is_whitespace() {
            continue;
        }
        current.push(c);
        in_tail |= tail;
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// The fewest and most pieces a "Build the sentence" question has.
pub const MIN_PIECES: usize = 3;
pub const MAX_PIECES: usize = 6;

/// A "Build the sentence" question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildSentence {
    /// The pieces in shuffled order.
    pub pieces: Vec<String>,
    /// The sentence as written.
    pub japanese: String,
    pub english: String,
    pub example_url: String,
}

impl BuildSentence {
    /// Whether the pieces, taken in this order, make the sentence. Pieces
    /// that are the same text are interchangeable.
    pub fn is_right(&self, order: &[usize]) -> bool {
        order.len() == self.pieces.len() && order.iter().map(|&i| self.pieces[i].as_str()).collect::<String>() == self.japanese
    }
}

/// Builds a "Build the sentence" question from one of `sentences` with
/// `MIN_PIECES` to `MAX_PIECES` pieces; longer ones have neighbouring
/// pieces joined. `None` if no sentence fits.
pub fn build_sentence(sentences: &[&Example], mut rand_below: impl FnMut(usize) -> usize) -> Option<BuildSentence> {
    let usable: Vec<(&Example, Vec<String>)> = sentences
        .iter()
        .filter(|s| s.japanese.chars().count() <= 40)
        .map(|s| (*s, join_to(pieces(&s.japanese), MAX_PIECES)))
        .filter(|(_, p)| p.len() >= MIN_PIECES && p.iter().collect::<std::collections::HashSet<_>>().len() > 1)
        .collect();
    if usable.is_empty() {
        return None;
    }
    let (example, mut parts) = usable[rand_below(usable.len())].clone();
    let japanese: String = parts.concat();
    // Shuffle until the order differs from the sentence.
    for _ in 0..8 {
        for i in (1..parts.len()).rev() {
            parts.swap(i, rand_below(i + 1));
        }
        if parts.concat() != japanese {
            break;
        }
    }
    Some(BuildSentence { pieces: parts, japanese, english: example.english.clone(), example_url: example.url() })
}

/// Joins the shortest neighbouring pieces until at most `max` remain.
fn join_to(mut parts: Vec<String>, max: usize) -> Vec<String> {
    while parts.len() > max {
        let i = (0..parts.len() - 1).min_by_key(|&i| parts[i].chars().count() + parts[i + 1].chars().count()).unwrap_or(0);
        let next = parts.remove(i + 1);
        parts[i].push_str(&next);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EntryDraft;
    use crate::dict::Dictionary;

    fn card(id: &str, japanese: &str, reading: &str) -> DailyEntry {
        let draft = EntryDraft { japanese: japanese.into(), reading: reading.into(), translation: "x".into(), ..Default::default() };
        draft.build(None, || id.into(), "2026-12-01".parse().unwrap(), 0).unwrap()
    }

    fn ex(japanese: &str, english: &str) -> Example {
        Example { id: 1, japanese: japanese.into(), english: english.into() }
    }

    /// Always the first choice: deterministic shuffles for tests.
    fn first(_: usize) -> usize {
        0
    }

    #[test]
    fn finds_the_word_or_its_stem() {
        let taberu = card("a", "食べる", "たべる");
        let s = "もっと果物を食べるべきです。";
        assert_eq!(&s[find_word(s, &taberu).unwrap()], "食べる");
        let s = "昼食を食べよう。";
        assert_eq!(&s[find_word(s, &taberu).unwrap()], "食べ", "another form: the stem");
        let neko = card("b", "猫", "ねこ");
        let s = "ねこが好きです。";
        assert_eq!(&s[find_word(s, &neko).unwrap()], "ねこ", "written in kana");
        assert_eq!(find_word("犬が好きです。", &neko), None);
    }

    #[test]
    fn fill_blank_hides_the_word() {
        let taberu = card("a", "食べる", "たべる");
        let pool = vec![taberu.clone(), card("b", "猫", "ねこ"), card("c", "飲む", "のむ"), card("d", "猫", "ねこ")];
        let e = ex("昼食を食べよう。", "Let's eat lunch.");
        let q = fill_blank(&taberu, &[&e], &pool, first).unwrap();
        assert_eq!((q.before.as_str(), q.hidden.as_str(), q.after.as_str()), ("昼食を", "食べ", "よう。"));
        assert_eq!(q.options.len(), 3, "the right word plus the other two, no repeats");
        assert_eq!(q.options[q.answer], "食べる");
        assert!(fill_blank(&taberu, &[&ex("犬です。", "")], &pool, first).is_none(), "the word must be in the sentence");
        assert!(fill_blank(&taberu, &[&e], std::slice::from_ref(&taberu), first).is_none(), "needs another word to choose from");
    }

    #[test]
    fn splits_into_phrases() {
        assert_eq!(pieces("もっと果物を食べるべきです。"), ["もっと", "果物を", "食べるべきです。"]);
        assert_eq!(pieces("私はコーヒーが好きです。"), ["私は", "コーヒーが", "好きです。"]);
        assert_eq!(pieces("彼は「はい」と言った。"), ["彼は", "「はい」と", "言った。"]);
    }

    #[test]
    fn builds_and_checks_a_sentence() {
        let e = ex("毎朝、私はコーヒーを飲みます。", "I drink coffee every morning.");
        let q = build_sentence(&[&e], first).unwrap();
        assert_eq!(q.japanese, "毎朝、私はコーヒーを飲みます。");
        assert_eq!(q.pieces.len(), 4);
        assert_ne!(q.pieces.concat(), q.japanese, "shuffled");
        let mut order: Vec<usize> = Vec::new();
        for want in ["毎朝、", "私は", "コーヒーを", "飲みます。"] {
            order.push(q.pieces.iter().position(|p| p == want).unwrap());
        }
        assert!(q.is_right(&order));
        order.swap(0, 1);
        assert!(!q.is_right(&order));
        assert!(build_sentence(&[&ex("はい。", "Yes.")], first).is_none(), "too few pieces");
    }

    #[test]
    fn long_sentences_are_joined() {
        let parts = join_to(vec!["a".into(), "bb".into(), "c".into(), "dddd".into()], 3);
        assert_eq!(parts, ["abb", "c", "dddd"]);
    }

    fn shipped(prefix: &str) -> String {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../public/dict");
        let file = std::fs::read_dir(&dir)
            .expect("public/dict exists")
            .filter_map(Result::ok)
            .find(|f| f.file_name().to_string_lossy().starts_with(prefix))
            .expect("the list is shipped");
        std::fs::read_to_string(file.path()).unwrap()
    }

    #[test]
    fn shipped_lists_make_questions() {
        let dict = Dictionary::parse(&shipped("jmdict-")).unwrap();
        let examples = crate::examples::ExampleList::parse(&shipped("examples-")).unwrap();
        let pool: Vec<DailyEntry> = [("食べる", "たべる"), ("猫", "ねこ"), ("学校", "がっこう"), ("飲む", "のむ"), ("コーヒー", "")]
            .iter()
            .enumerate()
            .map(|(i, (j, r))| card(&i.to_string(), j, r))
            .collect();
        let (mut fills, mut builds) = (0, 0);
        for c in &pool {
            let word = dictionary_word(c, &dict).unwrap_or_else(|| panic!("{} is in the dictionary", c.japanese));
            let found = examples.for_word(word);
            if let Some(q) = fill_blank(c, &found, &pool, first) {
                assert_eq!(q.options[q.answer], c.japanese);
                fills += 1;
            }
            if let Some(q) = build_sentence(&found, first) {
                assert!((MIN_PIECES..=MAX_PIECES).contains(&q.pieces.len()), "{:?}", q.pieces);
                builds += 1;
            }
        }
        assert_eq!((fills, builds), (5, 5), "every common word gets both questions");
    }
}
