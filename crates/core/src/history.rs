//! Every answer given on the Review page, and the stats built from it:
//! accuracy over time, review streaks, the words missed most, and how far
//! along the spaced-repetition schedule the words are.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::DateKey;
use crate::activity::DayCounts;
use crate::conjugate::Form;
use crate::model::DailyEntry;
use crate::quiz::QuizMode;
use crate::srs::Schedule;

/// Answers kept; older ones are dropped first.
pub const MAX_EVENTS: usize = 5_000;

/// A word whose last gap is at least this many days counts as learned.
pub const MATURE_DAYS: u32 = 21;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewEvent {
    /// Milliseconds since the Unix epoch.
    pub at: i64,
    pub id: String,
    pub correct: bool,
    #[serde(default)]
    pub mode: QuizMode,
}

/// Ids of kanji quiz answers start with this (Phase 24), so they share the
/// history, its sync and its backups with word answers while staying
/// apart in the stats. Older app versions see them as answers for a word
/// they don't have.
pub const KANJI_PREFIX: &str = "kanji:";

/// The history id for an answer about kanji `c`.
pub fn kanji_event_id(c: char) -> String {
    format!("{KANJI_PREFIX}{c}")
}

/// The history id for a grammar quiz answer about a point (Phase 29). Kept
/// with the other answers for the same reasons as [`KANJI_PREFIX`].
pub fn grammar_event_id(point: &str) -> String {
    format!("{}{point}", crate::grammar::PREFIX)
}

/// Ids of word form quiz answers start with this (Phase 32), kept with the
/// other answers for the same reasons as [`KANJI_PREFIX`].
pub const FORM_PREFIX: &str = "form:";

pub fn form_event_id(form: Form) -> String {
    format!("{FORM_PREFIX}{}", form.id())
}

/// Ids of listening answers (Phase 33) start with this, then the word's id
/// or the grammar point's tag. Apart from word answers, as hearing a word is
/// a different skill from knowing it.
pub const LISTEN_PREFIX: &str = "listen:";

pub fn listening_event_id(key: &str) -> String {
    format!("{LISTEN_PREFIX}{key}")
}

/// Ids of number and counter answers (Phase 35) start with this, then
/// [`Item::key`](crate::numbers::Item::key).
pub const NUMBER_PREFIX: &str = "number:";

pub fn number_event_id(item: crate::numbers::Item) -> String {
    format!("{NUMBER_PREFIX}{}", item.key())
}

/// Ids of verb pair answers (Phase 38) start with this, then the pair's id.
pub const PAIR_PREFIX: &str = "pair:";

pub fn pair_event_id(pair: &crate::verb_pairs::Pair) -> String {
    format!("{PAIR_PREFIX}{}", pair.id)
}

/// Ids of particle answers (Phase 40) start with this, then the particle's key.
pub const PARTICLE_PREFIX: &str = "particle:";

pub fn particle_event_id(particle: &crate::particles::Particle) -> String {
    format!("{PARTICLE_PREFIX}{}", particle.key)
}

/// Ids of sentence building answers (Phase 45) start with this, then the
/// sentence's id.
pub const BUILD_PREFIX: &str = "build:";

pub fn build_event_id(line: &crate::building::Line) -> String {
    format!("{BUILD_PREFIX}{}", line.id)
}

/// Ids of keigo answers (Phase 55) start with this, then the word's id.
pub const KEIGO_PREFIX: &str = "keigo:";

/// Ids of giving and receiving answers (Phase 56) start with this, then the
/// verb's id.
pub const GIVING_PREFIX: &str = "giving:";

impl ReviewEvent {
    /// Whether this is an answer about a saved word, not from the kanji,
    /// grammar, word forms, listening, numbers, verb pairs, particles, sentence
    /// building, keigo or giving quizzes.
    pub fn is_word(&self) -> bool {
        !self.is_kanji()
            && !crate::grammar::is_grammar_tag(&self.id)
            && !self.id.starts_with(FORM_PREFIX)
            && !self.id.starts_with(LISTEN_PREFIX)
            && !self.id.starts_with(NUMBER_PREFIX)
            && !self.id.starts_with(PAIR_PREFIX)
            && !self.id.starts_with(PARTICLE_PREFIX)
            && !self.id.starts_with(BUILD_PREFIX)
            && !self.id.starts_with(KEIGO_PREFIX)
            && !self.id.starts_with(GIVING_PREFIX)
    }

    /// The sentence this answer built, if this version knows it.
    pub fn built(&self) -> Option<&'static crate::building::Line> {
        crate::building::line_by_id(self.id.strip_prefix(BUILD_PREFIX)?)
    }

    /// The giving verb this answer was about, if this version knows it.
    pub fn giving(&self) -> Option<&'static crate::giving::Verb> {
        crate::giving::verb_by_id(self.id.strip_prefix(GIVING_PREFIX)?)
    }

    /// The keigo word this answer was about, if this version knows it.
    pub fn keigo(&self) -> Option<&'static crate::keigo::Word> {
        crate::keigo::word_by_id(self.id.strip_prefix(KEIGO_PREFIX)?)
    }

    /// The particle this answer was about, if this version knows it.
    pub fn particle(&self) -> Option<&'static crate::particles::Particle> {
        crate::particles::particle_by_key(self.id.strip_prefix(PARTICLE_PREFIX)?)
    }

    /// The verb pair this answer was about, if this version knows it.
    pub fn verb_pair(&self) -> Option<&'static crate::verb_pairs::Pair> {
        crate::verb_pairs::pair_by_id(self.id.strip_prefix(PAIR_PREFIX)?)
    }

    /// What was read, if this is a numbers answer: an item's key.
    pub fn number(&self) -> Option<&str> {
        self.id.strip_prefix(NUMBER_PREFIX)
    }

    /// What was heard, if this is a listening answer: a word's id or a
    /// grammar point's tag.
    pub fn listening(&self) -> Option<&str> {
        self.id.strip_prefix(LISTEN_PREFIX)
    }

    /// The word form this answer was about, if this version knows it.
    pub fn form(&self) -> Option<Form> {
        Form::from_id(self.id.strip_prefix(FORM_PREFIX)?)
    }

    /// The grammar point this answer was about, if this version knows it.
    pub fn grammar(&self) -> Option<&'static crate::grammar::Point> {
        crate::grammar::point(self.id.strip_prefix(crate::grammar::PREFIX)?)
    }

    /// The kanji this answer was about, if it is a kanji quiz answer or one
    /// about look-alikes ([`crate::similar_kanji`]).
    pub fn kanji(&self) -> Option<char> {
        let rest = self.id.strip_prefix(KANJI_PREFIX)?;
        let rest = rest.strip_prefix(crate::similar_kanji::MARK).unwrap_or(rest);
        let mut chars = rest.chars();
        let c = chars.next()?;
        chars.next().is_none().then_some(c)
    }

    pub fn is_kanji(&self) -> bool {
        self.id.starts_with(KANJI_PREFIX)
    }
}

/// Adds an answer, dropping the oldest past [`MAX_EVENTS`].
pub fn record(history: &mut Vec<ReviewEvent>, event: ReviewEvent) {
    history.push(event);
    if history.len() > MAX_EVENTS {
        let extra = history.len() - MAX_EVENTS;
        history.drain(..extra);
    }
}

/// Reviews per day: this device's log, or the answers in the history (which
/// sync brings from other devices), whichever is higher for each day.
pub fn review_days(log: &DayCounts, history: &[ReviewEvent], day_of: impl Fn(i64) -> DateKey) -> DayCounts {
    let mut answers = DayCounts::new();
    for e in history {
        *answers.entry(day_of(e.at)).or_default() += 1;
    }
    let mut days = log.clone();
    for (day, n) in answers {
        let count = days.entry(day).or_default();
        *count = (*count).max(n);
    }
    days
}

/// Answers on `day`, which runs from `start` up to `end` (timestamps):
/// the same as that day in [`review_days`], without working out the rest.
pub fn answers_on(log: &DayCounts, history: &[ReviewEvent], day: DateKey, start: i64, end: i64) -> u32 {
    let answers = history.iter().filter(|e| (start..end).contains(&e.at)).count();
    u32::try_from(answers).unwrap_or(u32::MAX).max(log.get(&day).copied().unwrap_or(0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayStat {
    pub day: DateKey,
    pub reviewed: u32,
    pub correct: u32,
}

impl DayStat {
    pub fn empty(day: DateKey) -> Self {
        Self { day, reviewed: 0, correct: 0 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missed {
    pub id: String,
    pub wrong: u32,
    pub total: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewStats {
    /// The last `days` days, oldest first, ending today.
    pub days: Vec<DayStat>,
    /// Percent right over the last 7 and 30 days; `None` with no answers.
    pub accuracy_7: Option<u32>,
    pub accuracy_30: Option<u32>,
    /// Answers in the last 30 days.
    pub reviewed_30: u32,
    /// Days in a row with a review, up to today (or yesterday, if today has
    /// none yet), and the longest run ever.
    pub streak: u32,
    pub best_streak: u32,
    /// Words missed in the last 30 days, most misses first (at most 5).
    pub most_missed: Vec<Missed>,
    /// Words never reviewed with spaced repetition, still being learned
    /// (gap under [`MATURE_DAYS`]), and learned.
    pub new: usize,
    pub learning: usize,
    pub mature: usize,
    /// Quiz answers on kanji (Phase 24; a missed `id` is the kanji itself)
    /// grammar (Phase 30; the point's id) and word forms (Phase 32; the
    /// form's id), listening (Phase 33; a word's id or a point's tag), and
    /// numbers (Phase 35; an item's key), verb pairs (Phase 38; the
    /// pair's id), particles (Phase 40; the particle's key), sentence
    /// building (Phase 45; the sentence's id), keigo (Phase 55; the
    /// word's id) and giving (Phase 56; the verb's id).
    /// The figures above are words
    /// only; the streak counts every answer.
    pub kanji: QuizStats,
    pub grammar: QuizStats,
    pub forms: QuizStats,
    pub listening: QuizStats,
    pub numbers: QuizStats,
    pub pairs: QuizStats,
    pub particles: QuizStats,
    pub building: QuizStats,
    pub keigo: QuizStats,
    pub giving: QuizStats,
}

/// Answers in a quiz over the last 30 days.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuizStats {
    pub answers: u32,
    /// Percent right; `None` with no answers.
    pub accuracy: Option<u32>,
    /// Most misses first (at most 5).
    pub missed: Vec<Missed>,
}

impl QuizStats {
    /// From wrong and total answers per kanji or point.
    fn new(counts: BTreeMap<String, (u32, u32)>) -> Self {
        let (wrong, answers) = counts.values().fold((0, 0), |(w, t), (wrong, total)| (w + wrong, t + total));
        let missed = counts.into_iter().map(|(id, (wrong, total))| Missed { id, wrong, total });
        Self { answers, accuracy: percent(answers - wrong, answers), missed: most_missed(missed) }
    }
}

/// The five missed most.
fn most_missed(all: impl Iterator<Item = Missed>) -> Vec<Missed> {
    let mut list: Vec<Missed> = all.filter(|m| m.wrong > 0).collect();
    list.sort_by(|a, b| b.wrong.cmp(&a.wrong).then(a.total.cmp(&b.total)).then(a.id.cmp(&b.id)));
    list.truncate(5);
    list
}

fn percent(correct: u32, total: u32) -> Option<u32> {
    (total > 0).then(|| (correct * 100 + total / 2) / total)
}

/// Current and best run of consecutive days in `log`.
pub fn streaks(log: &DayCounts, today: DateKey) -> (u32, u32) {
    let mut best = 0;
    let mut run = 0;
    let mut prev: Option<DateKey> = None;
    for &day in log.iter().filter(|(d, n)| **n > 0 && **d <= today).map(|(d, _)| d) {
        run = if prev.is_some_and(|p| p.next() == day) { run + 1 } else { 1 };
        best = best.max(run);
        prev = Some(day);
    }
    let current = match prev {
        Some(last) if last == today || last.next() == today => run,
        _ => 0,
    };
    (current, best)
}

impl ReviewStats {
    /// `day_of` turns a timestamp into the learner's local date.
    pub fn compute(
        history: &[ReviewEvent],
        log: &DayCounts,
        entries: &[DailyEntry],
        schedule: &Schedule,
        today: DateKey,
        days: usize,
        day_of: impl Fn(i64) -> DateKey,
    ) -> Self {
        let mut first = today;
        for _ in 1..days.max(30) {
            first = first.prev();
        }
        let mut by_day: BTreeMap<DateKey, DayStat> = BTreeMap::new();
        let mut missed: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
        let mut kanji: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        let mut grammar: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        let mut forms: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        let mut listening: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        let mut numbers: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        let mut pairs: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        let mut particles: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        let mut building: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        let mut keigo: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        let mut giving: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        let mut month_start = today;
        for _ in 1..30 {
            month_start = month_start.prev();
        }
        for e in history {
            let day = day_of(e.at);
            if day < first || day > today {
                continue;
            }
            let quiz = if let Some(k) = e.kanji() {
                Some((&mut kanji, k.to_string()))
            } else if let Some(p) = e.grammar() {
                Some((&mut grammar, p.id.to_owned()))
            } else if let Some(key) = e.listening() {
                Some((&mut listening, key.to_owned()))
            } else if let Some(key) = e.number() {
                Some((&mut numbers, key.to_owned()))
            } else if let Some(p) = e.verb_pair() {
                Some((&mut pairs, p.id.to_owned()))
            } else if let Some(p) = e.particle() {
                Some((&mut particles, p.key.to_owned()))
            } else if let Some(l) = e.built() {
                Some((&mut building, l.id.clone()))
            } else if let Some(w) = e.keigo() {
                Some((&mut keigo, w.id.to_owned()))
            } else if let Some(v) = e.giving() {
                Some((&mut giving, v.id.to_owned()))
            } else {
                e.form().map(|f| (&mut forms, f.id().to_owned()))
            };
            if let Some((counts, id)) = quiz {
                if day >= month_start {
                    let m = counts.entry(id).or_default();
                    m.1 += 1;
                    m.0 += u32::from(!e.correct);
                }
                continue;
            }
            if !e.is_word() {
                continue;
            }
            let stat = by_day.entry(day).or_insert(DayStat::empty(day));
            stat.reviewed += 1;
            stat.correct += u32::from(e.correct);
            let m = missed.entry(e.id.as_str()).or_default();
            m.1 += 1;
            m.0 += u32::from(!e.correct);
        }

        let mut series = Vec::with_capacity(days);
        let mut day = today;
        for _ in 0..days {
            series.push(by_day.get(&day).copied().unwrap_or(DayStat::empty(day)));
            day = day.prev();
        }
        series.reverse();

        let since = |n: usize| {
            let mut start = today;
            for _ in 1..n {
                start = start.prev();
            }
            by_day.range(start..).fold((0, 0), |(c, t), (_, s)| (c + s.correct, t + s.reviewed))
        };
        let (c7, t7) = since(7);
        let (c30, t30) = since(30);

        let alive = |id: &str| entries.iter().any(|e| e.id == id);
        let most_missed = most_missed(
            missed.into_iter().filter(|(id, _)| alive(id)).map(|(id, (wrong, total))| Missed { id: id.to_owned(), wrong, total }),
        );

        let (mut new, mut learning, mut mature) = (0, 0, 0);
        for e in entries {
            match schedule.get(&e.id) {
                None => new += 1,
                Some(c) if c.interval >= MATURE_DAYS => mature += 1,
                Some(_) => learning += 1,
            }
        }
        let mut listening = QuizStats::new(listening);
        listening.missed.retain(|m| crate::listening::is_known(&m.id, entries));
        let mut numbers = QuizStats::new(numbers);
        numbers.missed.retain(|m| crate::numbers::key_label(&m.id).is_some());

        // Days with a review here or, through sync, on another device.
        let (streak, best_streak) = streaks(&review_days(log, history, &day_of), today);

        Self {
            days: series,
            accuracy_7: percent(c7, t7),
            accuracy_30: percent(c30, t30),
            reviewed_30: t30,
            streak,
            best_streak,
            most_missed,
            new,
            learning,
            mature,
            kanji: QuizStats::new(kanji),
            grammar: QuizStats::new(grammar),
            forms: QuizStats::new(forms),
            listening,
            numbers,
            pairs: QuizStats::new(pairs),
            particles: QuizStats::new(particles),
            building: QuizStats::new(building),
            keigo: QuizStats::new(keigo),
            giving: QuizStats::new(giving),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EntryDraft;
    use crate::srs::SrsCard;

    const DAY: i64 = 86_400_000;

    fn d(s: &str) -> DateKey {
        s.parse().unwrap()
    }

    /// Day 0 is 2026-12-01; timestamps are whole days from there.
    fn day_of(ms: i64) -> DateKey {
        let mut day = d("2026-12-01");
        for _ in 0..ms.div_euclid(DAY) {
            day = day.next();
        }
        day
    }

    fn ev(day: i64, id: &str, correct: bool) -> ReviewEvent {
        ReviewEvent { at: day * DAY + 1000, id: id.into(), correct, mode: QuizMode::Flashcards }
    }

    fn entry(id: &str) -> DailyEntry {
        let draft = EntryDraft { japanese: id.into(), translation: "t".into(), ..Default::default() };
        draft.build(None, || id.into(), d("2026-11-01"), 0).unwrap()
    }

    #[test]
    fn kanji_answers_are_kept_apart() {
        let k = |day: i64, c: char, correct: bool| ReviewEvent { at: day * DAY + 5, id: kanji_event_id(c), correct, mode: QuizMode::Choice };
        assert_eq!(k(0, '学', true).kanji(), Some('学'));
        assert_eq!(ev(0, "a", true).kanji(), None);
        assert!(!ev(0, "a", true).is_kanji());
        let history = vec![
            ev(8, "a", true),
            ev(9, "a", false),
            k(9, '学', false),
            k(9, '学', false),
            k(9, '校', true),
            k(10, '校', false),
            k(10, '食', true),
            ReviewEvent { at: 11 * DAY, id: grammar_event_id("wa"), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: form_event_id(Form::Te), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: listening_event_id("a"), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: listening_event_id("gone"), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: "number:hon:3".into(), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: "number:from-the-future".into(), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: "pair:aku-akeru".into(), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: "pair:from-the-future".into(), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: "particle:ni".into(), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: "particle:from-the-future".into(), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: "keigo:taberu".into(), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: "giving:morau".into(), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: "keigo:from-the-future".into(), correct: false, mode: QuizMode::Choice },
            ReviewEvent { at: 11 * DAY, id: "form:from-the-future".into(), correct: false, mode: QuizMode::Choice },
        ];
        let entries = vec![entry("a")];
        let s = ReviewStats::compute(&history, &DayCounts::new(), &entries, &Schedule::new(), d("2026-12-12"), 14, day_of);
        assert_eq!(s.reviewed_30, 2, "words only");
        assert_eq!(s.accuracy_30, Some(50));
        assert_eq!(s.days.iter().map(|d| d.reviewed).sum::<u32>(), 2);
        assert_eq!(s.most_missed.len(), 1);
        assert_eq!(s.kanji.answers, 5);
        assert_eq!(s.kanji.accuracy, Some(40));
        let missed: Vec<(&str, u32, u32)> = s.kanji.missed.iter().map(|m| (m.id.as_str(), m.wrong, m.total)).collect();
        assert_eq!(missed, [("学", 2, 2), ("校", 1, 2)]);
        assert_eq!((s.grammar.answers, s.grammar.accuracy), (1, Some(0)));
        assert_eq!(s.grammar.missed, [Missed { id: "wa".into(), wrong: 1, total: 1 }]);
        assert_eq!(s.listening.answers, 2);
        assert_eq!(s.listening.missed, [Missed { id: "a".into(), wrong: 1, total: 1 }], "deleted words left out");
        assert_eq!((s.numbers.answers, s.numbers.missed.len(), s.numbers.missed[0].id.as_str()), (2, 1, "hon:3"));
        assert_eq!((s.forms.answers, s.forms.missed[0].id.as_str()), (1, "te"));
        assert_eq!((s.pairs.answers, s.pairs.missed[0].id.as_str()), (1, "aku-akeru"), "unknown pairs are left out");
        assert_eq!((s.particles.answers, s.particles.missed[0].id.as_str()), (1, "ni"), "unknown particles are left out");
        assert_eq!((s.keigo.answers, s.keigo.missed[0].id.as_str()), (1, "taberu"));
        assert_eq!((s.giving.answers, s.giving.missed[0].id.as_str()), (1, "morau"));
        assert_eq!(s.streak, 4, "kanji and grammar days count toward the streak");
    }

    #[test]
    fn record_keeps_the_newest() {
        let mut h = Vec::new();
        for i in 0..(MAX_EVENTS + 3) {
            record(&mut h, ev(0, &i.to_string(), true));
        }
        assert_eq!(h.len(), MAX_EVENTS);
        assert_eq!(h[0].id, "3");
    }

    #[test]
    fn streaks_allow_a_quiet_today() {
        let mut log = DayCounts::new();
        for day in ["2026-12-01", "2026-12-02", "2026-12-03", "2026-12-05", "2026-12-06"] {
            log.insert(d(day), 2);
        }
        assert_eq!(streaks(&log, d("2026-12-06")), (2, 3));
        assert_eq!(streaks(&log, d("2026-12-07")), (2, 3), "yesterday still counts");
        assert_eq!(streaks(&log, d("2026-12-08")), (0, 3));
        assert_eq!(streaks(&DayCounts::new(), d("2026-12-08")), (0, 0));
    }

    #[test]
    fn stats_count_accuracy_days_and_misses() {
        let history = vec![
            ev(0, "a", false), // 2026-12-01, outside the last 7 days of 12-10
            ev(5, "a", false),
            ev(5, "b", true),
            ev(9, "a", true),
            ev(9, "b", false),
            ev(9, "gone", false),
            ev(9, "c", true),
        ];
        let entries = vec![entry("a"), entry("b"), entry("c"), entry("d")];
        let mut schedule = Schedule::new();
        schedule.insert("a".into(), SrsCard { interval: 1, ..Default::default() });
        schedule.insert("b".into(), SrsCard { interval: 30, ..Default::default() });
        schedule.insert("c".into(), SrsCard { interval: 0, ..Default::default() });
        let log: DayCounts = [(d("2026-12-09"), 1), (d("2026-12-10"), 4)].into_iter().collect();
        let today = d("2026-12-10");
        let s = ReviewStats::compute(&history, &log, &entries, &schedule, today, 14, day_of);

        assert_eq!(s.days.len(), 14);
        assert_eq!(s.days.last().unwrap(), &DayStat { day: today, reviewed: 4, correct: 2 });
        assert_eq!(s.days[13 - 4], DayStat { day: d("2026-12-06"), reviewed: 2, correct: 1 });
        assert_eq!(s.reviewed_30, 7);
        assert_eq!(s.accuracy_30, Some(43), "3 of 7");
        assert_eq!(s.accuracy_7, Some(50), "3 of 6");
        assert_eq!((s.streak, s.best_streak), (2, 2));
        let missed: Vec<(&str, u32, u32)> = s.most_missed.iter().map(|m| (m.id.as_str(), m.wrong, m.total)).collect();
        assert_eq!(missed, [("a", 2, 3), ("b", 1, 2)], "deleted words left out");
        assert_eq!((s.new, s.learning, s.mature), (1, 2, 1));
    }

    #[test]
    fn answers_from_other_devices_count_toward_the_streak() {
        // Reviewed here on the 10th only; synced answers from the 8th and 9th.
        let history = vec![ev(7, "a", true), ev(8, "a", true), ev(9, "a", true)];
        let log: DayCounts = [(d("2026-12-10"), 1)].into_iter().collect();
        let s = ReviewStats::compute(&history, &log, &[], &Schedule::new(), d("2026-12-10"), 7, day_of);
        assert_eq!((s.streak, s.best_streak), (3, 3));
        let days = review_days(&log, &history, day_of);
        assert_eq!(days.values().copied().collect::<Vec<_>>(), [1, 1, 1], "the 10th: one answer, one log entry");
        for (i, (day, n)) in days.iter().enumerate() {
            let start = (7 + i as i64) * DAY;
            assert_eq!(answers_on(&log, &history, *day, start, start + DAY), *n);
        }
        assert_eq!(answers_on(&log, &[], d("2026-12-10"), 9 * DAY, 10 * DAY), 1, "from the log alone");
        assert_eq!(answers_on(&log, &history, d("2026-12-11"), 10 * DAY, 11 * DAY), 0);
    }

    #[test]
    fn no_history_means_no_accuracy() {
        let s = ReviewStats::compute(&[], &DayCounts::new(), &[], &Schedule::new(), d("2026-12-10"), 7, day_of);
        assert_eq!((s.accuracy_7, s.accuracy_30, s.reviewed_30), (None, None, 0));
        assert!(s.days.iter().all(|x| x.reviewed == 0));
    }

    #[test]
    fn events_serialize_in_camel_case() {
        let json = serde_json::to_value(ev(1, "a", true)).unwrap();
        assert_eq!(json["mode"], "flashcards");
        let old: ReviewEvent = serde_json::from_str(r#"{"at":5,"id":"x","correct":false}"#).unwrap();
        assert_eq!(old.mode, QuizMode::Flashcards);
    }
}
