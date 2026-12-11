//! Kanji details (KANJIDIC2): strokes, school grade, readings, meanings.
//!
//! The web app ships a compact list built by `crates/dict-build`, one kanji
//! per line, tab-separated:
//!
//! ```text
//! kanji  strokes  grade  frequency  on readings  kun readings  meanings
//! 食     9        2      328        ショク;ジキ   く.う;た.べる  eat;food
//! ```
//!
//! Empty columns mean "not known". Lines starting with `#` are comments; the
//! first one names the format version.

/// First line of every kanji list this module can read.
pub const HEADER: &str = "# sabi-kanji 1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kanji {
    pub literal: char,
    pub strokes: u8,
    /// KANJIDIC grade: 1–6 elementary school, 8 the rest of the jōyō list,
    /// 9–10 jinmeiyō (used in names).
    pub grade: Option<u8>,
    /// Rank among the 2,500 most used kanji in newspapers (1 = most used).
    pub frequency: Option<u16>,
    /// On'yomi (Chinese-derived) readings, in katakana.
    pub on: Vec<String>,
    /// Kun'yomi (native) readings, in hiragana; `.` marks where okurigana start.
    pub kun: Vec<String>,
    pub meanings: Vec<String>,
}

impl Kanji {
    /// Who learns it: `"grade 2"`, `"secondary school"`, `"names"`.
    pub fn grade_label(&self) -> Option<String> {
        match self.grade? {
            g @ 1..=6 => Some(format!("grade {g}")),
            8 => Some("secondary school".to_owned()),
            9 | 10 => Some("names".to_owned()),
            _ => None,
        }
    }

    /// One line in the format above.
    pub fn to_line(&self) -> String {
        let opt = |n: Option<String>| n.unwrap_or_default();
        [
            self.literal.to_string(),
            self.strokes.to_string(),
            opt(self.grade.map(|g| g.to_string())),
            opt(self.frequency.map(|f| f.to_string())),
            self.on.join(";"),
            self.kun.join(";"),
            self.meanings.join(";"),
        ]
        .join("\t")
    }

    fn from_line(line: &str) -> Option<Kanji> {
        let cols: Vec<&str> = line.split('\t').collect();
        let [literal, strokes, grade, frequency, on, kun, meanings] = cols.as_slice() else { return None };
        let mut chars = literal.chars();
        let literal = chars.next().filter(|_| chars.next().is_none())?;
        let list = |s: &str| s.split(';').filter(|x| !x.is_empty()).map(str::to_owned).collect::<Vec<_>>();
        Some(Kanji {
            literal,
            strokes: strokes.parse().ok()?,
            grade: grade.parse().ok(),
            frequency: frequency.parse().ok(),
            on: list(on),
            kun: list(kun),
            meanings: list(meanings),
        })
    }
}

/// Whether `c` is a kanji (CJK unified ideograph).
pub fn is_kanji(c: char) -> bool {
    matches!(c, '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{2FFFF}')
}

#[derive(Debug, Default)]
pub struct KanjiList {
    /// Sorted by literal.
    kanji: Vec<Kanji>,
}

impl KanjiList {
    /// Reads a kanji list. Fails if the header is missing or nothing is found.
    pub fn parse(text: &str) -> Result<KanjiList, String> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.lines().next().map(str::trim_end) != Some(HEADER) {
            return Err("This is not a Sabi no Nihongo kanji list.".to_owned());
        }
        let kanji: Vec<Kanji> =
            text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(Kanji::from_line).collect();
        if kanji.is_empty() {
            return Err("The kanji list is empty.".to_owned());
        }
        Ok(KanjiList::from_kanji(kanji))
    }

    pub fn from_kanji(mut kanji: Vec<Kanji>) -> KanjiList {
        kanji.sort_by_key(|k| k.literal);
        kanji.dedup_by_key(|k| k.literal);
        KanjiList { kanji }
    }

    pub fn len(&self) -> usize {
        self.kanji.len()
    }

    pub fn is_empty(&self) -> bool {
        self.kanji.is_empty()
    }

    /// Every kanji, by literal.
    pub fn all(&self) -> &[Kanji] {
        &self.kanji
    }

    pub fn get(&self, c: char) -> Option<&Kanji> {
        self.kanji.binary_search_by_key(&c, |k| k.literal).ok().map(|i| &self.kanji[i])
    }

    /// The kanji in `text` that the list knows, each once, in order.
    pub fn in_text(&self, text: &str) -> Vec<&Kanji> {
        let mut out: Vec<&Kanji> = Vec::new();
        for c in text.chars().filter(|&c| is_kanji(c)) {
            if let Some(k) = self.get(c)
                && !out.iter().any(|o| o.literal == c)
            {
                out.push(k);
            }
        }
        out
    }
}

/// A kanji from the learner's saved words (Phase 17).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YourKanji {
    pub kanji: Kanji,
    /// Ids of the saved words that use it, newest first.
    pub words: Vec<String>,
}

/// The kanji in the saved words that the list knows, with the words using
/// each: most used in your words first, then most common in general.
/// `entries` should be newest first.
pub fn your_kanji(entries: &[crate::model::DailyEntry], list: &KanjiList) -> Vec<YourKanji> {
    let mut out: Vec<YourKanji> = Vec::new();
    for e in entries {
        for k in list.in_text(&e.japanese) {
            match out.iter_mut().find(|y| y.kanji.literal == k.literal) {
                Some(y) => y.words.push(e.id.clone()),
                None => out.push(YourKanji { kanji: k.clone(), words: vec![e.id.clone()] }),
            }
        }
    }
    out.sort_by_key(|y| (std::cmp::Reverse(y.words.len()), y.kanji.frequency.unwrap_or(u16::MAX), y.kanji.literal));
    out
}

impl Kanji {
    /// Its meanings for a question: the first two, leaving out notes like
    /// "one radical (no.1)" and numbers like "10**16".
    pub fn short_meaning(&self) -> String {
        self.meanings
            .iter()
            .filter(|m| !m.contains("radical") && !m.contains("**"))
            .take(2)
            .cloned()
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// Its main readings for a question: the first on'yomi and the first
    /// kun'yomi, okurigana in brackets (ショク / た(べる)).
    pub fn short_reading(&self) -> String {
        let kun = self.kun.first().map(|k| {
            let k = k.trim_matches('-');
            match k.split_once('.') {
                Some((stem, oku)) => format!("{stem}({oku})"),
                None => k.to_owned(),
            }
        });
        [self.on.first().cloned(), kun].into_iter().flatten().collect::<Vec<_>>().join(" / ")
    }
}

/// What a kanji question asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KanjiAsk {
    Meaning,
    Reading,
}

/// A kanji question: options to pick from and which is right.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanjiQuestion {
    pub literal: char,
    pub ask: KanjiAsk,
    pub options: Vec<String>,
    pub answer: usize,
}

/// Builds a question on `target`, with up to three wrong options taken from
/// `pool` (other kanji, different answers). `None` if `target` has nothing
/// to ask or no other option exists. `rand_below(n)` returns a number in `0..n`.
pub fn kanji_question(target: &Kanji, pool: &[&Kanji], ask: KanjiAsk, mut rand_below: impl FnMut(usize) -> usize) -> Option<KanjiQuestion> {
    let text = |k: &Kanji| match ask {
        KanjiAsk::Meaning => k.short_meaning(),
        KanjiAsk::Reading => k.short_reading(),
    };
    let correct = text(target);
    if correct.is_empty() {
        return None;
    }
    let mut others: Vec<String> = Vec::new();
    for k in pool {
        let t = text(k);
        if k.literal != target.literal && !t.is_empty() && t != correct && !others.contains(&t) {
            others.push(t);
        }
    }
    if others.is_empty() {
        return None;
    }
    let take = (crate::quiz::CHOICES - 1).min(others.len());
    for i in 0..take {
        let j = i + rand_below(others.len() - i);
        others.swap(i, j);
    }
    others.truncate(take);
    let answer = rand_below(others.len() + 1);
    others.insert(answer, correct);
    Some(KanjiQuestion { literal: target.literal, ask, options: others, answer })
}

/// Kanji schedules by kanji (Phase 20), with the same SM-2 rules as words.
pub type KanjiSchedule = crate::srs::Schedule;

/// The schedule key for a kanji.
pub fn schedule_key(c: char) -> String {
    c.to_string()
}

/// Your kanji due before `cutoff_ms` (usually the end of today): kanji due
/// right now first (reviews before new kanji, oldest due first; new kanji
/// in `yours` order, most used first), then ones coming back later today.
pub fn due_kanji<'a>(yours: &'a [YourKanji], schedule: &KanjiSchedule, now_ms: i64, cutoff_ms: i64) -> Vec<&'a YourKanji> {
    let mut due: Vec<(usize, &YourKanji, Option<i64>)> = yours
        .iter()
        .enumerate()
        .map(|(i, y)| (i, y, schedule.get(&schedule_key(y.kanji.literal)).map(|c| c.due_at)))
        .filter(|(_, _, due_at)| due_at.is_none_or(|d| d < cutoff_ms))
        .collect();
    due.sort_by_key(|&(i, _, due_at)| {
        let at = due_at.unwrap_or(0);
        (at > now_ms, due_at.is_none(), at, i)
    });
    due.into_iter().map(|(_, y, _)| y).collect()
}

/// How far along your kanji are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KanjiProgress {
    /// Never quizzed.
    pub new: usize,
    /// Quizzed, gap under [`crate::history::MATURE_DAYS`].
    pub learning: usize,
    pub learned: usize,
    /// Due before the cutoff (new ones included).
    pub due: usize,
}

pub fn progress(yours: &[YourKanji], schedule: &KanjiSchedule, cutoff_ms: i64) -> KanjiProgress {
    let mut p = KanjiProgress::default();
    for y in yours {
        match schedule.get(&schedule_key(y.kanji.literal)) {
            None => p.new += 1,
            Some(c) if c.interval >= crate::history::MATURE_DAYS => p.learned += 1,
            Some(_) => p.learning += 1,
        }
        if schedule.get(&schedule_key(y.kanji.literal)).is_none_or(|c| c.due_at < cutoff_ms) {
            p.due += 1;
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_kanji_and_progress() {
        use crate::srs::{DAY_MS, Rating, SrsCard};
        const NOW: i64 = 1_800_000_000_000;
        let yours: Vec<YourKanji> = ['食', '学', '校', '猫']
            .iter()
            .map(|&c| YourKanji { kanji: k(c, 1, "", "", "x"), words: vec!["w".into()] })
            .collect();
        let mut schedule = KanjiSchedule::new();
        // 学: reviewed, due tomorrow. 校: failed, back in 10 minutes. 猫: overdue.
        schedule.insert(schedule_key('学'), SrsCard::default().review(Rating::Pass, NOW));
        schedule.insert(schedule_key('校'), SrsCard::default().review(Rating::Fail, NOW));
        schedule.insert(schedule_key('猫'), SrsCard { due_at: NOW - DAY_MS, interval: 30, ..SrsCard::default() });
        let end_of_today = NOW + DAY_MS / 2;
        let order: Vec<char> = due_kanji(&yours, &schedule, NOW, end_of_today).iter().map(|y| y.kanji.literal).collect();
        assert_eq!(order, ['猫', '食', '校'], "overdue review, then new, then later today; 学 not due");
        assert_eq!(progress(&yours, &schedule, end_of_today), KanjiProgress { new: 1, learning: 2, learned: 1, due: 3 });
    }

    fn entry(id: &str, japanese: &str) -> crate::model::DailyEntry {
        let draft = crate::model::EntryDraft { japanese: japanese.into(), translation: "x".into(), ..Default::default() };
        draft.build(None, || id.into(), "2026-12-01".parse().unwrap(), 0).unwrap()
    }

    fn k(literal: char, freq: u16, on: &str, kun: &str, meanings: &str) -> Kanji {
        let list = |s: &str| s.split(';').filter(|x| !x.is_empty()).map(str::to_owned).collect();
        Kanji { literal, strokes: 1, grade: None, frequency: Some(freq), on: list(on), kun: list(kun), meanings: list(meanings) }
    }

    #[test]
    fn collects_your_kanji_most_used_first() {
        let list = KanjiList::from_kanji(vec![
            k('食', 328, "ショク", "た.べる", "eat;food"),
            k('学', 63, "ガク", "まな.ぶ", "study"),
            k('校', 294, "コウ", "", "school"),
            k('物', 215, "ブツ", "もの", "thing"),
        ]);
        let entries = [entry("a", "食べ物"), entry("b", "学校"), entry("c", "食事"), entry("d", "ねこ")];
        let yours = your_kanji(&entries, &list);
        let order: Vec<(char, usize)> = yours.iter().map(|y| (y.kanji.literal, y.words.len())).collect();
        assert_eq!(order, [('食', 2), ('学', 1), ('物', 1), ('校', 1)], "事 isn't in the list; ties by frequency");
        assert_eq!(yours[0].words, ["a", "c"]);
    }

    #[test]
    fn short_texts_and_questions() {
        let eat = k('食', 328, "ショク;ジキ", "く.う;た.べる", "eat;food;meal");
        assert_eq!(eat.short_meaning(), "eat; food");
        assert_eq!(k('京', 74, "キョウ", "", "capital;10**16").short_meaning(), "capital");
        assert_eq!(k('一', 2, "イチ", "", "one;one radical (no.1)").short_meaning(), "one");
        assert_eq!(eat.short_reading(), "ショク / く(う)");
        assert_eq!(k('一', 2, "イチ", "ひと-;ひと.つ", "one").short_reading(), "イチ / ひと");
        let school = k('校', 294, "コウ", "", "school");
        let study = k('学', 63, "ガク", "まな.ぶ", "study");
        let first = |_| 0;
        let q = kanji_question(&eat, &[&eat, &school, &study], KanjiAsk::Meaning, first).unwrap();
        assert_eq!(q.options, ["eat; food", "school", "study"]);
        assert_eq!(q.answer, 0);
        let q = kanji_question(&school, &[&eat, &study], KanjiAsk::Reading, first).unwrap();
        assert_eq!(q.options[q.answer], "コウ");
        assert!(kanji_question(&eat, &[&eat], KanjiAsk::Meaning, first).is_none(), "needs another kanji");
    }

    const SAMPLE: &str = "# sabi-kanji 1
# a comment
食\t9\t2\t328\tショク;ジキ\tく.う;た.べる\teat;food
物\t8\t3\t215\tブツ;モツ\tもの\tthing;object
彅\t11\t\t\t\tなぎ\t
";

    #[test]
    fn parses_and_finds_kanji() {
        let list = KanjiList::parse(SAMPLE).unwrap();
        assert_eq!(list.len(), 3);
        let eat = list.get('食').unwrap();
        assert_eq!((eat.strokes, eat.grade, eat.frequency), (9, Some(2), Some(328)));
        assert_eq!(eat.on, ["ショク", "ジキ"]);
        assert_eq!(eat.kun, ["く.う", "た.べる"]);
        assert_eq!(eat.meanings, ["eat", "food"]);
        let rare = list.get('彅').unwrap();
        assert_eq!((rare.grade, rare.frequency, rare.meanings.len()), (None, None, 0));
        assert!(list.get('犬').is_none());
    }

    #[test]
    fn line_round_trip() {
        let list = KanjiList::parse(SAMPLE).unwrap();
        for k in &list.kanji {
            assert_eq!(Kanji::from_line(&k.to_line()).as_ref(), Some(k));
        }
    }

    #[test]
    fn kanji_in_text_once_each_in_order() {
        let list = KanjiList::parse(SAMPLE).unwrap();
        let found: String = list.in_text("食べ物と食物と犬").iter().map(|k| k.literal).collect();
        assert_eq!(found, "食物");
        assert!(list.in_text("たべる").is_empty());
    }

    #[test]
    fn grade_labels() {
        let mut k = KanjiList::parse(SAMPLE).unwrap().get('食').unwrap().clone();
        assert_eq!(k.grade_label().as_deref(), Some("grade 2"));
        k.grade = Some(8);
        assert_eq!(k.grade_label().as_deref(), Some("secondary school"));
        k.grade = Some(9);
        assert_eq!(k.grade_label().as_deref(), Some("names"));
        k.grade = None;
        assert_eq!(k.grade_label(), None);
    }

    #[test]
    fn rejects_other_files() {
        assert!(KanjiList::parse("# sabi-dict 1\n食\t9").is_err());
        assert!(KanjiList::parse("# sabi-kanji 1\n").is_err());
        assert!(is_kanji('食') && !is_kanji('た') && !is_kanji('タ') && !is_kanji('a'));
    }
}
