//! Longer-term numbers for the Stats page (Phase 22): words logged per
//! month, accuracy by quiz mode and by JLPT level, the words you find
//! hardest, and overall totals. Pure functions over your words and answers;
//! "Your progress" on the Review page (see [`crate::history`]) covers the
//! last few weeks.

use std::collections::{BTreeMap, BTreeSet};

use crate::date::DateKey;
use crate::history::ReviewEvent;
use crate::model::DailyEntry;
use crate::quiz::QuizMode;

/// Answers a word needs before it can count as one of the hardest.
pub const HARD_MIN_ANSWERS: u32 = 3;
/// How many hardest words to list.
pub const HARD_COUNT: usize = 10;

/// Percent right, rounded; `None` with no answers.
pub fn percent(correct: u32, total: u32) -> Option<u32> {
    (total > 0).then(|| (correct * 100 + total / 2) / total)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonthCount {
    pub year: i32,
    pub month: u8,
    pub words: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModeStat {
    pub mode: QuizMode,
    pub answers: u32,
    pub correct: u32,
}

/// Words at one JLPT level (`None`: not on the list) and answers given for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelStat {
    pub level: Option<u8>,
    pub words: usize,
    pub answers: u32,
    pub correct: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hard {
    pub id: String,
    pub answers: u32,
    pub correct: u32,
}

/// Kanji quiz answers over all time (Phase 24).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KanjiAnswers {
    pub answers: u32,
    pub correct: u32,
    /// Kanji answered at least [`HARD_MIN_ANSWERS`] times and missed at
    /// least once, lowest share right first (at most [`HARD_COUNT`]).
    pub hardest: Vec<HardKanji>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HardKanji {
    pub kanji: char,
    pub answers: u32,
    pub correct: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub words: usize,
    /// Days with at least one word logged.
    pub days_logged: usize,
    /// The earliest word's date.
    pub since: Option<DateKey>,
    pub answers: u32,
    pub correct: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LongStats {
    /// The last `months` months up to this one, oldest first.
    pub months: Vec<MonthCount>,
    /// Quiz modes with answers, in [`QuizMode::ALL`] order.
    pub modes: Vec<ModeStat>,
    /// N5 to N1, then words without a level; only levels with words or answers.
    pub levels: Vec<LevelStat>,
    /// Words with at least [`HARD_MIN_ANSWERS`] answers and some missed,
    /// lowest share right first (at most [`HARD_COUNT`]).
    pub hardest: Vec<Hard>,
    /// Word answers only; kanji answers are in `kanji`.
    pub totals: Totals,
    pub kanji: KanjiAnswers,
}

fn prev_month(year: i32, month: u8) -> (i32, u8) {
    if month == 1 { (year - 1, 12) } else { (year, month - 1) }
}

impl LongStats {
    /// `level_of` gives a word's JLPT level, if it has one. Answers for
    /// words no longer saved count in the totals and by mode, but not by
    /// level or among the hardest.
    pub fn compute(
        entries: &[DailyEntry],
        history: &[ReviewEvent],
        today: DateKey,
        months: usize,
        level_of: impl Fn(&DailyEntry) -> Option<u8>,
    ) -> Self {
        let kanji = kanji_answers(history);
        let words: Vec<&ReviewEvent> = history.iter().filter(|e| !e.is_kanji()).collect();
        let history = words.as_slice();
        // Words per month.
        let mut per_month: BTreeMap<(i32, u8), usize> = BTreeMap::new();
        for e in entries {
            *per_month.entry((e.date.year(), e.date.month())).or_default() += 1;
        }
        let mut series = Vec::with_capacity(months);
        let (mut y, mut m) = (today.year(), today.month());
        for _ in 0..months {
            series.push(MonthCount { year: y, month: m, words: per_month.get(&(y, m)).copied().unwrap_or(0) });
            (y, m) = prev_month(y, m);
        }
        series.reverse();

        // By mode.
        let mut by_mode: BTreeMap<usize, (u32, u32)> = BTreeMap::new();
        for e in history {
            let i = QuizMode::ALL.iter().position(|m| *m == e.mode).unwrap_or(0);
            let s = by_mode.entry(i).or_default();
            s.0 += 1;
            s.1 += u32::from(e.correct);
        }
        let modes = by_mode
            .into_iter()
            .map(|(i, (answers, correct))| ModeStat { mode: QuizMode::ALL[i], answers, correct })
            .collect();

        // By word, then by level.
        let mut by_word: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
        for e in history {
            let s = by_word.entry(e.id.as_str()).or_default();
            s.0 += 1;
            s.1 += u32::from(e.correct);
        }
        // Key 0..=4 for N5..N1, 5 for no level.
        let slot = |level: Option<u8>| level.map_or(5, |l| usize::from(5 - l.clamp(1, 5)));
        let mut levels: [LevelStat; 6] = std::array::from_fn(|i| LevelStat {
            level: (i < 5).then(|| 5 - u8::try_from(i).unwrap_or(0)),
            words: 0,
            answers: 0,
            correct: 0,
        });
        let mut hardest = Vec::new();
        for e in entries {
            let s = &mut levels[slot(level_of(e))];
            s.words += 1;
            if let Some(&(answers, correct)) = by_word.get(e.id.as_str()) {
                s.answers += answers;
                s.correct += correct;
                if answers >= HARD_MIN_ANSWERS && correct < answers {
                    hardest.push(Hard { id: e.id.clone(), answers, correct });
                }
            }
        }
        // Lowest share right first (compared exactly), then more answers, then id.
        hardest.sort_by(|a, b| {
            (u64::from(a.correct) * u64::from(b.answers))
                .cmp(&(u64::from(b.correct) * u64::from(a.answers)))
                .then(b.answers.cmp(&a.answers))
                .then(a.id.cmp(&b.id))
        });
        hardest.truncate(HARD_COUNT);

        let days: BTreeSet<DateKey> = entries.iter().map(|e| e.date).collect();
        let totals = Totals {
            words: entries.len(),
            days_logged: days.len(),
            since: days.first().copied(),
            answers: u32::try_from(history.len()).unwrap_or(u32::MAX),
            correct: u32::try_from(history.iter().filter(|e| e.correct).count()).unwrap_or(u32::MAX),
        };

        Self {
            months: series,
            modes,
            levels: levels.into_iter().filter(|l| l.words > 0 || l.answers > 0).collect(),
            hardest,
            totals,
            kanji,
        }
    }
}

fn kanji_answers(history: &[ReviewEvent]) -> KanjiAnswers {
    let mut by_kanji: BTreeMap<char, (u32, u32)> = BTreeMap::new();
    for e in history {
        if let Some(k) = e.kanji() {
            let s = by_kanji.entry(k).or_default();
            s.0 += 1;
            s.1 += u32::from(e.correct);
        }
    }
    let answers = by_kanji.values().map(|s| s.0).sum();
    let correct = by_kanji.values().map(|s| s.1).sum();
    let mut hardest: Vec<HardKanji> = by_kanji
        .into_iter()
        .filter(|(_, (n, c))| *n >= HARD_MIN_ANSWERS && c < n)
        .map(|(kanji, (answers, correct))| HardKanji { kanji, answers, correct })
        .collect();
    hardest.sort_by(|a, b| {
        (u64::from(a.correct) * u64::from(b.answers))
            .cmp(&(u64::from(b.correct) * u64::from(a.answers)))
            .then(b.answers.cmp(&a.answers))
            .then(a.kanji.cmp(&b.kanji))
    });
    hardest.truncate(HARD_COUNT);
    KanjiAnswers { answers, correct, hardest }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EntryDraft;

    fn entry(id: &str, date: &str) -> DailyEntry {
        let draft = EntryDraft { japanese: id.into(), translation: "t".into(), ..Default::default() };
        draft.build(None, || id.into(), date.parse().unwrap(), 0).unwrap()
    }

    fn ans(at: i64, id: &str, correct: bool, mode: QuizMode) -> ReviewEvent {
        ReviewEvent { at, id: id.into(), correct, mode }
    }

    #[test]
    fn computes_months_modes_levels_and_hardest() {
        let entries = vec![
            entry("猫", "2026-12-03"),
            entry("犬", "2026-12-03"),
            entry("経済", "2026-11-20"),
            entry("木漏れ日", "2026-01-05"),
        ];
        let level = |e: &DailyEntry| match e.japanese.as_str() {
            "猫" | "犬" => Some(5),
            "経済" => Some(4),
            _ => None,
        };
        use QuizMode::*;
        let history = vec![
            ans(1, "猫", true, Flashcards),
            ans(2, "猫", false, Choice),
            ans(3, "猫", false, Choice),
            ans(4, "経済", true, TypeReading),
            ans(5, "経済", false, TypeReading),
            ans(6, "経済", true, TypeReading),
            ans(7, "経済", true, TypeReading),
            ans(8, "犬", true, Flashcards),
            ans(9, "gone", false, Listen),
        ];
        let s = LongStats::compute(&entries, &history, "2026-12-11".parse().unwrap(), 12, level);

        assert_eq!(s.months.len(), 12);
        assert_eq!((s.months[0].year, s.months[0].month, s.months[0].words), (2026, 1, 1));
        assert_eq!((s.months[11].month, s.months[11].words), (12, 2));
        assert_eq!(s.months[10].words, 1, "November");

        let modes: Vec<(QuizMode, u32, u32)> = s.modes.iter().map(|m| (m.mode, m.answers, m.correct)).collect();
        assert_eq!(modes, [(Flashcards, 2, 2), (TypeReading, 4, 3), (Choice, 2, 0), (Listen, 1, 0)]);

        let levels: Vec<(Option<u8>, usize, u32, u32)> = s.levels.iter().map(|l| (l.level, l.words, l.answers, l.correct)).collect();
        assert_eq!(levels, [(Some(5), 2, 4, 2), (Some(4), 1, 4, 3), (None, 1, 0, 0)], "answers for deleted words left out");

        let hard: Vec<&str> = s.hardest.iter().map(|h| h.id.as_str()).collect();
        assert_eq!(hard, ["猫", "経済"], "1 of 3 before 3 of 4; 犬 has too few answers");

        assert_eq!(s.totals.words, 4);
        assert_eq!(s.totals.days_logged, 3);
        assert_eq!(s.totals.since, Some("2026-01-05".parse().unwrap()));
        assert_eq!((s.totals.answers, s.totals.correct), (9, 5));
        assert_eq!(percent(s.totals.correct, s.totals.answers), Some(56));
    }

    #[test]
    fn kanji_answers_are_counted_apart() {
        use crate::history::kanji_event_id;
        let k = |at: i64, c: char, correct: bool| ReviewEvent { at, id: kanji_event_id(c), correct, mode: QuizMode::Choice };
        let history = vec![
            ans(1, "猫", true, QuizMode::Choice),
            k(2, '学', false),
            k(3, '学', true),
            k(4, '学', false),
            k(5, '校', true),
            k(6, '校', true),
            k(7, '校', false),
            k(8, '食', false),
        ];
        let s = LongStats::compute(&[entry("猫", "2026-12-03")], &history, "2026-12-11".parse().unwrap(), 12, |_| None);
        assert_eq!((s.totals.answers, s.totals.correct), (1, 1), "words only");
        assert_eq!(s.modes.len(), 1);
        assert_eq!((s.kanji.answers, s.kanji.correct), (7, 3));
        let hard: Vec<char> = s.kanji.hardest.iter().map(|h| h.kanji).collect();
        assert_eq!(hard, ['学', '校'], "1 of 3 before 2 of 3; 食 has too few answers");
    }

    #[test]
    fn empty_and_year_boundary() {
        let s = LongStats::compute(&[], &[], "2027-02-01".parse().unwrap(), 3, |_| None);
        let months: Vec<(i32, u8)> = s.months.iter().map(|m| (m.year, m.month)).collect();
        assert_eq!(months, [(2026, 12), (2027, 1), (2027, 2)]);
        assert!(s.modes.is_empty() && s.levels.is_empty() && s.hardest.is_empty());
        assert_eq!(s.totals, Totals::default());
        assert_eq!(percent(0, 0), None);
    }
}
