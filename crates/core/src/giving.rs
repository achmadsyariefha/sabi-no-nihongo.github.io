//! Giving and receiving (Phase 56): あげる, くれる and もらう, on their own
//! and after a て-form (手伝ってくれる, to help me).
//!
//! The quiz shows a sentence with a gap; who gives, who gets and which of
//! them the sentence is about decide which fits. The sentences are written
//! for this app. The polite verbs (差し上げる, くださる, いただく) are in
//! [`crate::keigo`].

use std::collections::BTreeMap;

use crate::history::{GIVING_PREFIX, ReviewEvent};
use crate::score::{self, Score};

#[derive(Debug, PartialEq, Eq)]
pub struct Verb {
    /// Stable id, kept in the review history.
    pub id: &'static str,
    /// あげる, or 〜てあげる for doing something for someone.
    pub title: &'static str,
    pub meaning: &'static str,
    /// The pattern, with who is who.
    pub pattern: &'static str,
    /// When it fits.
    pub rule: &'static str,
    /// Before ます.
    stem: &'static str,
}

/// A sentence with the verb's ending in brackets: `私は友達に本を[ました]。`
#[derive(Debug, PartialEq, Eq)]
pub struct Line {
    pub verb: &'static str,
    japanese: &'static str,
    /// In kana, words apart.
    kana: &'static str,
    pub english: &'static str,
    /// Who gives, or does something, and who gets it.
    from: &'static str,
    to: &'static str,
}

const fn line(
    verb: &'static str,
    japanese: &'static str,
    kana: &'static str,
    english: &'static str,
    from: &'static str,
    to: &'static str,
) -> Line {
    Line { verb, japanese, kana, english, from, to }
}

/// The plain verbs, then the same three after a て-form.
pub const VERBS: &[Verb] = &[
    Verb {
        id: "ageru",
        title: "あげる",
        meaning: "give (away from you)",
        pattern: "giver は receiver に … を あげる",
        rule: "あげる: the sentence is about the giver, and the thing goes from you to someone else, or between other people. It never comes to you.",
        stem: "あげ",
    },
    Verb {
        id: "kureru",
        title: "くれる",
        meaning: "give (to you)",
        pattern: "giver が 私に … を くれる",
        rule: "くれる: the sentence is about the giver, and the thing comes to you or your family.",
        stem: "くれ",
    },
    Verb {
        id: "morau",
        title: "もらう",
        meaning: "get, receive",
        pattern: "receiver は giver に / から … を もらう",
        rule: "もらう: the sentence is about the one who gets it. に or から marks the giver.",
        stem: "もらい",
    },
    Verb {
        id: "te-ageru",
        title: "〜てあげる",
        meaning: "do something for someone",
        pattern: "doer は … を 〜て あげる",
        rule: "〜てあげる: the sentence is about the one who does it, for someone else. Said to that person's face, it can sound as if they owe you.",
        stem: "あげ",
    },
    Verb {
        id: "te-kureru",
        title: "〜てくれる",
        meaning: "do something for you",
        pattern: "doer が … を 〜て くれる",
        rule: "〜てくれる: the sentence is about the one who does it, for you or your family.",
        stem: "くれ",
    },
    Verb {
        id: "te-morau",
        title: "〜てもらう",
        meaning: "have someone do something for you",
        pattern: "receiver は doer に … を 〜て もらう",
        rule: "〜てもらう: the sentence is about the one it is done for. に marks the one who does it.",
        stem: "もらい",
    },
];

pub const LINES: &[Line] = &[
    line("ageru", "私は友達に本を[ました]。", "わたし は ともだち に ほん を [ました]。", "I gave my friend a book.", "you", "your friend"),
    line("ageru", "田中さんは山田さんにお菓子を[ました]。", "たなか さん は やまだ さん に おかし を [ました]。", "Tanaka gave Yamada some sweets.", "Tanaka", "Yamada"),
    line("ageru", "友達の誕生日に花を[ました]。", "ともだち の たんじょうび に はな を [ました]。", "I gave my friend flowers for their birthday.", "you", "your friend"),
    line("ageru", "毎朝、猫にミルクを[ます]。", "まいあさ、ねこ に ミルク を [ます]。", "I give the cat milk every morning.", "you", "the cat"),
    line("ageru", "妹は友達に手紙を[ました]。", "いもうと は ともだち に てがみ を [ました]。", "My younger sister gave her friend a letter.", "your sister", "her friend"),
    line("ageru", "この傘は使わないから、あなたに[ます]。", "この かさ は つかわない から、あなた に [ます]。", "I don't use this umbrella, so I'll give it to you.", "you", "the person you are talking to"),
    line("kureru", "友達が私に本を[ました]。", "ともだち が わたし に ほん を [ました]。", "My friend gave me a book.", "your friend", "you"),
    line("kureru", "祖母は毎年、私にお金を[ます]。", "そぼ は まいとし、わたし に おかね を [ます]。", "My grandmother gives me money every year.", "your grandmother", "you"),
    line("kureru", "田中さんが妹にお菓子を[ました]。", "たなか さん が いもうと に おかし を [ました]。", "Tanaka gave my younger sister some sweets.", "Tanaka", "your sister, who is on your side"),
    line("kureru", "父が私に古い時計を[ました]。", "ちち が わたし に ふるい とけい を [ました]。", "My father gave me an old watch.", "your father", "you"),
    line("kureru", "これは兄が[た]辞書です。", "これ は あに が [た] じしょ です。", "This is the dictionary my older brother gave me.", "your brother", "you"),
    line("kureru", "隣の人が私たちに野菜を[ました]。", "となり の ひと が わたしたち に やさい を [ました]。", "The neighbour gave us some vegetables.", "the neighbour", "you and your family"),
    line("morau", "私は友達に本を[ました]。", "わたし は ともだち に ほん を [ました]。", "I got a book from my friend.", "your friend", "you"),
    line("morau", "父から時計を[ました]。", "ちち から とけい を [ました]。", "I got a watch from my father.", "your father", "you"),
    line("morau", "会社から手紙を[ました]。", "かいしゃ から てがみ を [ました]。", "I got a letter from the company.", "the company", "you"),
    line("morau", "田中さんは山田さんに花を[ました]。", "たなか さん は やまだ さん に はな を [ました]。", "Tanaka got flowers from Yamada.", "Yamada", "Tanaka"),
    line("morau", "これは母から[た]かばんです。", "これ は はは から [た] かばん です。", "This is the bag I got from my mother.", "your mother", "you"),
    line("morau", "弟は友達から本を[ました]。", "おとうと は ともだち から ほん を [ました]。", "My younger brother got a book from his friend.", "his friend", "your brother"),
    line("te-ageru", "私は友達に英語を教えて[ました]。", "わたし は ともだち に えいご を おしえて [ました]。", "I taught my friend English.", "you", "your friend"),
    line("te-ageru", "友達に写真を見せて[ました]。", "ともだち に しゃしん を みせて [ました]。", "I showed my friend some photos.", "you", "your friend"),
    line("te-ageru", "毎晩、子供に本を読んで[ます]。", "まいばん、こども に ほん を よんで [ます]。", "I read my child a book every evening.", "you", "your child"),
    line("te-ageru", "私は妹の宿題を手伝って[ました]。", "わたし は いもうと の しゅくだい を てつだって [ました]。", "I helped my younger sister with her homework.", "you", "your sister"),
    line("te-ageru", "田中さんは山田さんを駅まで送って[ました]。", "たなか さん は やまだ さん を えき まで おくって [ました]。", "Tanaka took Yamada to the station.", "Tanaka", "Yamada"),
    line("te-ageru", "友達に昼ご飯を作って[ました]。", "ともだち に ひるごはん を つくって [ました]。", "I made my friend lunch.", "you", "your friend"),
    line("te-kureru", "友達が宿題を手伝って[ました]。", "ともだち が しゅくだい を てつだって [ました]。", "My friend helped me with my homework.", "your friend", "you"),
    line("te-kureru", "母が毎日お弁当を作って[ます]。", "はは が まいにち おべんとう を つくって [ます]。", "My mother makes me a packed lunch every day.", "your mother", "you"),
    line("te-kureru", "知らない人が道を教えて[ました]。", "しらない ひと が みち を おしえて [ました]。", "A stranger told me the way.", "a stranger", "you"),
    line("te-kureru", "兄が駅まで送って[ました]。", "あに が えき まで おくって [ました]。", "My older brother took me to the station.", "your brother", "you"),
    line("te-kureru", "田中さんがカメラを貸して[ました]。", "たなか さん が カメラ を かして [ました]。", "Tanaka lent me a camera.", "Tanaka", "you"),
    line("te-kureru", "ちょっと手伝って[ませんか]。", "ちょっと てつだって [ませんか]。", "Would you help me for a moment?", "the person you are talking to", "you"),
    line("te-morau", "私は友達に宿題を手伝って[ました]。", "わたし は ともだち に しゅくだい を てつだって [ました]。", "I had my friend help me with my homework.", "your friend", "you"),
    line("te-morau", "私は兄に漢字を教えて[ました]。", "わたし は あに に かんじ を おしえて [ました]。", "I had my older brother teach me kanji.", "your brother", "you"),
    line("te-morau", "田中さんに写真を撮って[ました]。", "たなか さん に しゃしん を とって [ました]。", "I had Tanaka take a photo for me.", "Tanaka", "you"),
    line("te-morau", "医者に薬を出して[ました]。", "いしゃ に くすり を だして [ました]。", "I had the doctor give me some medicine.", "the doctor", "you"),
    line("te-morau", "父に駅まで送って[ました]。", "ちち に えき まで おくって [ました]。", "I had my father take me to the station.", "your father", "you"),
    line("te-morau", "弟は友達に自転車を直して[ました]。", "おとうと は ともだち に じてんしゃ を なおして [ました]。", "My younger brother had his friend fix his bicycle.", "his friend", "your brother"),
];

pub fn verb_by_id(id: &str) -> Option<&'static Verb> {
    VERBS.iter().find(|v| v.id == id)
}

impl Verb {
    pub fn lines(&self) -> impl Iterator<Item = &'static Line> + use<> {
        let id = self.id;
        LINES.iter().filter(move |l| l.verb == id)
    }

    /// Whether it comes after a て-form.
    fn is_te(&self) -> bool {
        self.id.starts_with("te-")
    }

    /// With `ending`: もらい and た make もらった.
    fn with(&self, ending: &str) -> String {
        match self.stem.strip_suffix('い') {
            Some(short) if ending.starts_with('た') => format!("{short}っ{ending}"),
            _ => format!("{}{ending}", self.stem),
        }
    }
}

/// `text` around its brackets, and the ending in them.
fn cut(text: &'static str) -> (&'static str, &'static str, &'static str) {
    let (before, rest) = text.split_once('[').unwrap_or((text, "]"));
    let (ending, after) = rest.split_once(']').unwrap_or((rest, ""));
    (before, ending, after)
}

impl Line {
    fn about(&self) -> Option<&'static Verb> {
        verb_by_id(self.verb)
    }

    pub fn parts(&self) -> (&'static str, &'static str) {
        let (before, _, after) = cut(self.japanese);
        (before, after)
    }

    /// The whole sentence and its reading.
    pub fn full(&self) -> (String, String) {
        let Some(v) = self.about() else { return Default::default() };
        let whole = |text| {
            let (before, ending, after) = cut(text);
            format!("{before}{}{after}", v.with(ending))
        };
        (whole(self.japanese), whole(self.kana))
    }

    /// Who gives and who gets: `From your friend to you.`
    pub fn who(&self) -> String {
        if self.about().is_some_and(Verb::is_te) {
            format!("Done by {}, for {}.", self.from, self.to)
        } else {
            format!("From {} to {}.", self.from, self.to)
        }
    }

    /// Tells sentences apart within a session; the same Japanese can be
    /// about giving or getting. Not saved.
    pub fn key(&self) -> &'static str {
        self.english
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub verb: &'static Verb,
    pub line: &'static Line,
    /// The three verbs, with the ending of the sentence.
    pub options: Vec<String>,
    pub answer: usize,
}

pub fn ask(line: &'static Line, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let verb = line.about()?;
    let ending = cut(line.japanese).1;
    let mut options: Vec<String> = VERBS.iter().filter(|v| v.is_te() == verb.is_te()).map(|v| v.with(ending)).collect();
    for i in 0..options.len() {
        let j = i + rand_below(options.len() - i);
        options.swap(i, j);
    }
    let right = verb.with(ending);
    let answer = options.iter().position(|o| *o == right)?;
    Some(Question { verb, line, options, answer })
}

pub fn event_id(verb: &Verb) -> String {
    format!("{GIVING_PREFIX}{}", verb.id)
}

pub type Scores = BTreeMap<&'static str, Score>;

/// The score of each verb answered so far. `history` is oldest first.
pub fn scores(history: &[ReviewEvent]) -> Scores {
    score::scores(history, |e| e.giving().map(|v| v.id))
}

/// How many verbs are weak, going well, and not tried yet.
pub fn tally(scores: &Scores) -> (usize, usize, usize) {
    let weak = scores.values().filter(|s| s.is_weak()).count();
    (weak, scores.len() - weak, VERBS.len() - scores.len())
}

/// The next question: verbs missed or not tried more often, and sentences
/// in `recent` (see [`Line::key`]) wait.
pub fn question(scores: &Scores, recent: &[&str], mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let fresh = |v: &Verb| v.lines().filter(|l| !recent.contains(&l.key())).collect::<Vec<_>>();
    let pool: Vec<_> = VERBS.iter().map(|v| (v.id, fresh(v))).filter(|(_, l)| !l.is_empty()).collect();
    let weights: Vec<usize> = pool.iter().map(|(id, _)| scores.get(id).copied().unwrap_or_default().weight()).collect();
    let (_, lines) = &pool[score::pick_weighted(&weights, rand_below(weights.iter().sum::<usize>().max(1)))?];
    ask(lines[rand_below(lines.len())], rand_below)
}

/// A question about `verb`.
pub fn about(verb: &Verb, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let lines: Vec<_> = verb.lines().collect();
    (!lines.is_empty()).then(|| lines[rand_below(lines.len())]).and_then(|l| ask(l, rand_below))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjugate::{Class, Form, Inflector};
    use crate::quiz::QuizMode;

    #[test]
    fn verbs_change_as_they_should() {
        for v in VERBS {
            let plain = v.title.trim_start_matches("〜て");
            let class = match plain {
                "あげる" => Class::Ichidan,
                "くれる" => Class::Kureru,
                _ => Class::Godan,
            };
            let form = |f| Inflector::new(plain, plain, class).unwrap().form(f).unwrap().written;
            assert_eq!((v.with("ました"), v.with("た")), (form(Form::PolitePast), form(Form::Past)));
            assert_eq!(VERBS.iter().filter(|o| o.id == v.id).count(), 1);
            assert!(v.lines().count() >= 6, "{}", v.id);
        }
    }

    #[test]
    fn lines_read_right_and_have_one_answer() {
        for l in LINES {
            let v = l.about().unwrap();
            let (text, kana) = l.full();
            assert!(!text.contains(['[', ']']) && !kana.chars().any(crate::kanji::is_kanji), "{text} {kana}");
            assert!(crate::furigana::align(&text, &kana).is_some(), "{text} {kana}");
            let before = l.parts().0;
            assert_eq!(before.ends_with('て') || before.ends_with('で'), v.is_te(), "{text}");
            assert_eq!(LINES.iter().filter(|o| o.key() == l.key()).count(), 1, "{}", l.english);
            assert!(l.to != "you" || v.stem != "あげ", "{text}");
            for r in 0..3 {
                let q = ask(l, |n| r % n).unwrap();
                assert_eq!(q.options.len(), 3);
                assert!(text.contains(&q.options[q.answer]), "{text}");
            }
        }
    }

    #[test]
    fn scores_and_questions() {
        let ev = |id: &str, correct| ReviewEvent { at: 1, id: id.into(), correct, mode: QuizMode::Choice };
        let h = [ev("giving:morau", false), ev("giving:from-the-future", false)];
        assert_eq!(tally(&scores(&h)), (1, 0, VERBS.len() - 1));
        assert!(h.iter().all(|e| !e.is_word()));
        let q = question(&Scores::new(), &[], |_| 0).unwrap();
        assert_eq!((q.verb.id, q.line.full().0.as_str()), ("ageru", "私は友達に本をあげました。"));
        assert_eq!(q.line.who(), "From you to your friend.");
        let recent: Vec<_> = verb_by_id("ageru").unwrap().lines().map(Line::key).collect();
        assert_eq!(question(&Scores::new(), &recent, |_| 0).unwrap().verb.id, "kureru");
        assert!(VERBS.iter().all(|v| about(v, |_| 0).is_some_and(|q| q.verb.id == v.id)));
    }
}
