//! Sentence building (Phase 45): the app's own example sentences, from the
//! grammar notes, particles and verb pairs, cut into word pieces to tap
//! back into order, with the English as the clue.
//!
//! The readings of those sentences are written words apart
//! (`わたし は がくせい です。`), so each piece is a word, with its own
//! furigana. A kanji run read across two words stays one piece.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::furigana::{self, Part};
use crate::history::ReviewEvent;
use crate::score::{self, Score};
use crate::{grammar, particles, verb_pairs};

/// The fewest and most pieces a sentence is cut into.
pub const MIN_PIECES: usize = 3;
pub const MAX_PIECES: usize = 7;

/// A piece of a sentence: its text, with furigana where it has kanji.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub parts: Vec<Part>,
}

impl Piece {
    pub fn text(&self) -> String {
        self.parts.iter().map(|p| p.text.as_str()).collect()
    }
}

/// A sentence to build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Stable id, kept in the review history: `g-` and the grammar point's
    /// id and the example's number, `p-` and a particle sentence's id, or
    /// `v-` and a verb pair's id and the example's number.
    pub id: String,
    pub japanese: String,
    pub reading: String,
    pub english: String,
    /// Where it comes from, such as "Grammar: 〜て".
    pub about: String,
    /// The pieces, in order.
    pub pieces: Vec<Piece>,
}

/// Every sentence that cuts into [`MIN_PIECES`] or more pieces.
pub fn lines() -> &'static [Line] {
    static LINES: OnceLock<Vec<Line>> = OnceLock::new();
    LINES.get_or_init(|| {
        let mut out = Vec::new();
        let mut add = |id: String, japanese: String, reading: &str, english: &str, about: String| {
            let Some(pieces) = pieces(&japanese, reading) else { return };
            let texts: std::collections::HashSet<String> = pieces.iter().map(Piece::text).collect();
            if pieces.len() >= MIN_PIECES && texts.len() > 1 {
                out.push(Line { id, japanese, reading: reading.to_owned(), english: english.to_owned(), about, pieces });
            }
        };
        for point in grammar::POINTS {
            for (i, e) in point.examples.iter().enumerate() {
                add(format!("g-{}-{}", point.id, i + 1), e.japanese.to_owned(), e.reading, e.english, format!("Grammar: {}", point.title));
            }
        }
        for s in particles::SENTENCES {
            let kana = s.particle().map(|p| p.kana).unwrap_or_default();
            add(format!("p-{}", s.id), s.text(), s.reading, s.english, format!("Particle: {kana}"));
        }
        for pair in verb_pairs::PAIRS {
            for (i, e) in pair.examples.iter().enumerate() {
                let about = format!("Verb pair: {}・{}", pair.intransitive.written, pair.transitive.written);
                add(format!("v-{}-{}", pair.id, i + 1), e.text(), e.reading, e.english, about);
            }
        }
        out
    })
}

pub fn line_by_id(id: &str) -> Option<&'static Line> {
    lines().iter().find(|l| l.id == id)
}

fn is_kana(c: char) -> bool {
    matches!(c, 'ぁ'..='ゖ' | 'ゝ' | 'ゞ' | 'ァ'..='ヺ' | 'ー' | 'ヽ' | 'ヾ')
}

/// `japanese` cut where its reading has spaces, each piece with its
/// furigana; neighbouring pieces are joined down to [`MAX_PIECES`]. `None`
/// if the reading doesn't fit the text.
pub fn pieces(japanese: &str, reading: &str) -> Option<Vec<Piece>> {
    let japanese = japanese.trim();
    let parts = match furigana::align(japanese, reading) {
        Some(parts) => parts,
        // All kana: nothing to place above it.
        None if japanese.chars().all(|c| !crate::kanji::is_kanji(c)) => vec![Part { text: japanese.to_owned(), ruby: None }],
        None => return None,
    };
    // The word each kana of the reading is in; a comma ends a word too.
    let words: Vec<usize> = reading
        .split(|c: char| c.is_whitespace() || matches!(c, '、' | ',' | '，'))
        .filter(|w| !w.is_empty())
        .enumerate()
        .flat_map(|(w, word)| word.chars().filter(|c| c.is_alphanumeric() || is_kana(*c)).map(move |_| w))
        .collect();
    // Each stretch of text, and the words it is read in.
    let mut units: Vec<(Part, usize, usize)> = Vec::new();
    let mut at = 0;
    for part in parts {
        if let Some(ruby) = &part.ruby {
            let n = ruby.chars().filter(|c| c.is_alphanumeric() || is_kana(*c)).count();
            let (first, last) = (*words.get(at)?, *words.get(at + n.checked_sub(1)?)?);
            at += n;
            units.push((part, first, last));
            continue;
        }
        for c in part.text.chars() {
            let word = if c.is_alphanumeric() || is_kana(c) {
                let w = *words.get(at)?;
                at += 1;
                w
            } else {
                // Punctuation goes with the word before it.
                units.last().map_or(0, |u| u.2)
            };
            units.push((Part { text: c.into(), ruby: None }, word, word));
        }
    }
    if at != words.len() {
        return None;
    }
    let mut out: Vec<(Vec<Part>, usize)> = Vec::new();
    for (part, first, last) in units {
        match out.last_mut() {
            Some((parts, end)) if first <= *end => {
                push(parts, part);
                *end = (*end).max(last);
            }
            _ => out.push((vec![part], last)),
        }
    }
    let mut pieces: Vec<Piece> = out.into_iter().map(|(parts, _)| Piece { parts }).collect();
    while pieces.len() > MAX_PIECES {
        let len = |p: &Piece| p.text().chars().count();
        let i = (0..pieces.len() - 1).min_by_key(|&i| len(&pieces[i]) + len(&pieces[i + 1])).unwrap_or(0);
        let next = pieces.remove(i + 1);
        for part in next.parts {
            push(&mut pieces[i].parts, part);
        }
    }
    Some(pieces)
}

/// Adds `part`, joining plain text to the plain text before it.
fn push(parts: &mut Vec<Part>, part: Part) {
    match parts.last_mut() {
        Some(last) if last.ruby.is_none() && part.ruby.is_none() => last.text.push_str(&part.text),
        _ => parts.push(part),
    }
}

/// One question: a sentence's pieces, shuffled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub line: &'static Line,
    pub shuffled: Vec<Piece>,
}

impl Question {
    /// Whether the pieces, taken in this order (indexes into `shuffled`),
    /// make the sentence. Pieces with the same text are interchangeable.
    pub fn is_right(&self, order: &[usize]) -> bool {
        order.len() == self.shuffled.len()
            && order.iter().filter_map(|&i| self.shuffled.get(i)).map(Piece::text).collect::<String>() == self.line.japanese
    }
}

/// The question about `line`, its pieces in an order other than the right one.
pub fn ask(line: &'static Line, mut rand_below: impl FnMut(usize) -> usize) -> Question {
    let mut shuffled = line.pieces.clone();
    for _ in 0..8 {
        for i in (1..shuffled.len()).rev() {
            shuffled.swap(i, rand_below(i + 1));
        }
        if shuffled.iter().map(Piece::text).collect::<String>() != line.japanese {
            break;
        }
    }
    Question { line, shuffled }
}

/// The next question: sentences missed lately or not tried yet more often,
/// and none in `recent` (ids, newest last) if that leaves any.
pub fn question(scores: &Scores, recent: &[&str], mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let mut pool: Vec<&'static Line> = lines().iter().filter(|l| !recent.contains(&l.id.as_str())).collect();
    if pool.is_empty() {
        pool = lines().iter().filter(|l| recent.last() != Some(&l.id.as_str())).collect();
    }
    let weights: Vec<usize> = pool.iter().map(|l| scores.get(l.id.as_str()).copied().unwrap_or_default().weight()).collect();
    let line = pool.get(score::pick_weighted(&weights, rand_below(weights.iter().sum::<usize>().max(1)))?)?;
    Some(ask(line, rand_below))
}

pub type Scores = BTreeMap<&'static str, Score>;

/// The score of each sentence built so far. `history` is oldest first.
pub fn scores(history: &[ReviewEvent]) -> Scores {
    score::scores(history, |e| e.built().map(|l| l.id.as_str()))
}

/// How many sentences are weak, going well, and not tried yet.
pub fn tally(scores: &Scores) -> (usize, usize, usize) {
    let weak = scores.values().filter(|s| s.is_weak()).count();
    (weak, scores.len() - weak, lines().len() - scores.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::build_event_id;
    use crate::quiz::QuizMode;

    fn texts(pieces: &[Piece]) -> Vec<String> {
        pieces.iter().map(Piece::text).collect()
    }

    #[test]
    fn cuts_at_the_words_of_the_reading() {
        let p = pieces("私は学生です。", "わたし は がくせい です。").unwrap();
        assert_eq!(texts(&p), ["私", "は", "学生", "です。"]);
        assert_eq!(p[0].parts[0].ruby.as_deref(), Some("わたし"));
        assert_eq!(p[2].parts[0].ruby.as_deref(), Some("がくせい"));
        let p = pieces("魚は食べますが、肉は食べません。", "さかな は たべます が、にく は たべません。").unwrap();
        assert_eq!(texts(&p), ["魚", "は", "食べます", "が、", "肉", "は", "食べません。"]);
        // A kanji run read as two words stays whole.
        let p = pieces("毎朝新聞を読みます。", "まいあさ しんぶん を よみます。").unwrap();
        assert_eq!(texts(&p), ["毎朝新聞", "を", "読みます。"]);
        assert_eq!(pieces("ここは静かだ。", "そこ は しずか だ。"), None, "the reading doesn't fit");
    }

    #[test]
    fn long_sentences_are_joined_down() {
        let p = pieces("机の上に本があります。", "つくえ の うえ に ほん が あります。").unwrap();
        assert_eq!(texts(&p).concat(), "机の上に本があります。");
        assert!(p.len() <= MAX_PIECES);
    }

    #[test]
    fn every_kind_of_sentence_is_here() {
        let all = lines();
        let mut ids = std::collections::HashSet::new();
        for l in all {
            assert!(ids.insert(l.id.as_str()), "{} twice", l.id);
            assert_eq!(texts(&l.pieces).concat(), l.japanese, "{}", l.id);
            assert!((MIN_PIECES..=MAX_PIECES).contains(&l.pieces.len()), "{}", l.id);
        }
        for prefix in ["g-", "p-", "v-"] {
            assert!(all.iter().filter(|l| l.id.starts_with(prefix)).count() > 30, "{prefix}");
        }
        assert_eq!(line_by_id("p-wa-1").map(|l| l.about.as_str()), Some("Particle: は"));
    }

    #[test]
    fn asks_and_checks() {
        let line = line_by_id("p-wa-1").unwrap();
        let mut n = 0;
        let q = ask(line, |below| {
            n += 1;
            n % below
        });
        assert_ne!(texts(&q.shuffled).concat(), line.japanese, "shuffled");
        let mut order = Vec::new();
        for want in texts(&line.pieces) {
            let i = (0..q.shuffled.len()).find(|i| q.shuffled[*i].text() == want && !order.contains(i)).unwrap();
            order.push(i);
        }
        assert!(q.is_right(&order));
        order.swap(0, 1);
        assert!(!q.is_right(&order));
        assert!(!q.is_right(&order[1..]));
    }

    #[test]
    fn missed_sentences_come_first_and_recent_ones_wait() {
        let line = line_by_id("p-wa-1").unwrap();
        let event = |id: String, correct| ReviewEvent { id, at: 1, correct, mode: QuizMode::Choice };
        let history = vec![event(build_event_id(line), false)];
        let s = scores(&history);
        assert!(s[line.id.as_str()].is_weak());
        assert_eq!(tally(&s), (1, 0, lines().len() - 1));
        let recent: Vec<&str> = lines().iter().map(|l| l.id.as_str()).filter(|id| *id != "p-wa-2").collect();
        assert_eq!(question(&s, &recent, |_| 0).unwrap().line.id, "p-wa-2");
    }
}
