//! Keigo (Phase 55): the verbs that change when you speak politely about
//! someone you look up to (respectful, 尊敬語) or about yourself and your own
//! side to them (humble, 謙譲語). 食べる is 召し上がる or いただく.
//!
//! The quiz shows a sentence with a gap; who does it decides which fits.
//! The sentences are written for this app.

use std::collections::BTreeMap;

use crate::history::{KEIGO_PREFIX, ReviewEvent};
use crate::score::{self, Score};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Respectful,
    Humble,
}

impl Side {
    pub fn label(self) -> &'static str {
        match self {
            Side::Respectful => "Respectful",
            Side::Humble => "Humble",
        }
    }

    /// Why it fits, shown after answering.
    pub fn why(self) -> &'static str {
        match self {
            Side::Respectful => "Someone you look up to does it, so the respectful verb.",
            Side::Humble => "You, or someone on your own side such as your family or staff, does it, so the humble verb.",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Verb {
    pub written: &'static str,
    pub kana: &'static str,
    /// What comes before ます, written and in kana.
    pub stem: (&'static str, &'static str),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Word {
    /// Stable id, kept in the review history.
    pub id: &'static str,
    /// The everyday verb or verbs, written and in kana.
    pub plain: (&'static str, &'static str),
    pub meaning: &'static str,
    pub respectful: Verb,
    pub humble: Verb,
}

/// A sentence with the verb's ending in brackets: `社長は和食を[ます]。`
#[derive(Debug, PartialEq, Eq)]
pub struct Line {
    pub word: &'static str,
    pub side: Side,
    japanese: &'static str,
    /// In kana, words apart.
    kana: &'static str,
    /// Says who it is about, and to whom where that matters.
    pub english: &'static str,
}

const fn line(word: &'static str, side: Side, japanese: &'static str, kana: &'static str, english: &'static str) -> Line {
    Line { word, side, japanese, kana, english }
}

/// The most common first.
pub const WORDS: &[Word] = &[
    Word {
        id: "taberu",
        plain: ("食べる・飲む", "たべる・のむ"),
        meaning: "eat, drink",
        respectful: Verb { written: "召し上がる", kana: "めしあがる", stem: ("召し上がり", "めしあがり") },
        humble: Verb { written: "いただく", kana: "いただく", stem: ("いただき", "いただき") },
    },
    Word {
        id: "iku",
        plain: ("行く", "いく"),
        meaning: "go",
        respectful: Verb { written: "いらっしゃる", kana: "いらっしゃる", stem: ("いらっしゃい", "いらっしゃい") },
        humble: Verb { written: "参る", kana: "まいる", stem: ("参り", "まいり") },
    },
    Word {
        id: "kuru",
        plain: ("来る", "くる"),
        meaning: "come",
        respectful: Verb { written: "いらっしゃる", kana: "いらっしゃる", stem: ("いらっしゃい", "いらっしゃい") },
        humble: Verb { written: "参る", kana: "まいる", stem: ("参り", "まいり") },
    },
    Word {
        id: "iru",
        plain: ("いる", "いる"),
        meaning: "be (somewhere)",
        respectful: Verb { written: "いらっしゃる", kana: "いらっしゃる", stem: ("いらっしゃい", "いらっしゃい") },
        humble: Verb { written: "おる", kana: "おる", stem: ("おり", "おり") },
    },
    Word {
        id: "iu",
        plain: ("言う", "いう"),
        meaning: "say, be called",
        respectful: Verb { written: "おっしゃる", kana: "おっしゃる", stem: ("おっしゃい", "おっしゃい") },
        humble: Verb { written: "申す", kana: "もうす", stem: ("申し", "もうし") },
    },
    Word {
        id: "suru",
        plain: ("する", "する"),
        meaning: "do",
        respectful: Verb { written: "なさる", kana: "なさる", stem: ("なさい", "なさい") },
        humble: Verb { written: "いたす", kana: "いたす", stem: ("いたし", "いたし") },
    },
    Word {
        id: "miru",
        plain: ("見る", "みる"),
        meaning: "see, look at",
        respectful: Verb { written: "ご覧になる", kana: "ごらんになる", stem: ("ご覧になり", "ごらんになり") },
        humble: Verb { written: "拝見する", kana: "はいけんする", stem: ("拝見し", "はいけんし") },
    },
    Word {
        id: "shiru",
        plain: ("知っている", "しっている"),
        meaning: "know",
        respectful: Verb { written: "ご存じでいらっしゃる", kana: "ごぞんじでいらっしゃる", stem: ("ご存じでいらっしゃい", "ごぞんじでいらっしゃい") },
        humble: Verb { written: "存じている", kana: "ぞんじている", stem: ("存じており", "ぞんじており") },
    },
    Word {
        id: "au",
        plain: ("会う", "あう"),
        meaning: "meet",
        respectful: Verb { written: "お会いになる", kana: "おあいになる", stem: ("お会いになり", "おあいになり") },
        humble: Verb { written: "お目にかかる", kana: "おめにかかる", stem: ("お目にかかり", "おめにかかり") },
    },
    Word {
        id: "ageru",
        plain: ("くれる・あげる", "くれる・あげる"),
        meaning: "give",
        respectful: Verb { written: "くださる", kana: "くださる", stem: ("ください", "ください") },
        humble: Verb { written: "差し上げる", kana: "さしあげる", stem: ("差し上げ", "さしあげ") },
    },
    Word {
        id: "morau",
        plain: ("もらう", "もらう"),
        meaning: "receive",
        respectful: Verb { written: "お受け取りになる", kana: "おうけとりになる", stem: ("お受け取りになり", "おうけとりになり") },
        humble: Verb { written: "いただく", kana: "いただく", stem: ("いただき", "いただき") },
    },
    Word {
        id: "kiku",
        plain: ("聞く", "きく"),
        meaning: "hear, ask",
        respectful: Verb { written: "お聞きになる", kana: "おききになる", stem: ("お聞きになり", "おききになり") },
        humble: Verb { written: "伺う", kana: "うかがう", stem: ("伺い", "うかがい") },
    },
    Word {
        id: "yomu",
        plain: ("読む", "よむ"),
        meaning: "read",
        respectful: Verb { written: "お読みになる", kana: "およみになる", stem: ("お読みになり", "およみになり") },
        humble: Verb { written: "拝読する", kana: "はいどくする", stem: ("拝読し", "はいどくし") },
    },
    Word {
        id: "kariru",
        plain: ("借りる", "かりる"),
        meaning: "borrow",
        respectful: Verb { written: "お借りになる", kana: "おかりになる", stem: ("お借りになり", "おかりになり") },
        humble: Verb { written: "お借りする", kana: "おかりする", stem: ("お借りし", "おかりし") },
    },
    Word {
        id: "matsu",
        plain: ("待つ", "まつ"),
        meaning: "wait",
        respectful: Verb { written: "お待ちになる", kana: "おまちになる", stem: ("お待ちになり", "おまちになり") },
        humble: Verb { written: "お待ちする", kana: "おまちする", stem: ("お待ちし", "おまちし") },
    },
    Word {
        id: "motsu",
        plain: ("持つ", "もつ"),
        meaning: "hold, carry",
        respectful: Verb { written: "お持ちになる", kana: "おもちになる", stem: ("お持ちになり", "おもちになり") },
        humble: Verb { written: "お持ちする", kana: "おもちする", stem: ("お持ちし", "おもちし") },
    },
];

pub const LINES: &[Line] = &[
    line("taberu", Side::Respectful, "社長は毎朝、和食を[ます]。", "しゃちょう は まいあさ、わしょく を [ます]。", "The company president has a Japanese breakfast every morning."),
    line("taberu", Side::Respectful, "先生、何を[ます]か。", "せんせい、なに を [ます] か。", "What will you have, Professor?"),
    line("taberu", Side::Humble, "私はいつも七時に朝ご飯を[ます]。", "わたし は いつも しちじ に あさごはん を [ます]。", "I always have breakfast at seven."),
    line("taberu", Side::Humble, "お菓子をおいしく[ました]。", "おかし を おいしく [ました]。", "I enjoyed the sweets you gave me."),
    line("iku", Side::Respectful, "先生は明日、京都へ[ます]。", "せんせい は あした、きょうと へ [ます]。", "The professor is going to Kyoto tomorrow."),
    line("iku", Side::Respectful, "社長、今日はどちらへ[ます]か。", "しゃちょう、きょう は どちら へ [ます] か。", "Where are you going today? (to the company president)"),
    line("iku", Side::Humble, "私は来週、大阪へ[ます]。", "わたし は らいしゅう、おおさか へ [ます]。", "I am going to Osaka next week."),
    line("iku", Side::Humble, "父は明日、病院へ[ます]。", "ちち は あした、びょういん へ [ます]。", "My father is going to the hospital tomorrow. (to your boss)"),
    line("kuru", Side::Respectful, "先生はもうすぐここに[ます]。", "せんせい は もうすぐ ここ に [ます]。", "The professor will come here soon."),
    line("kuru", Side::Respectful, "お客様が[ました]。", "おきゃくさま が [ました]。", "The customer has come."),
    line("kuru", Side::Humble, "私はベトナムから[ました]。", "わたし は ベトナム から [ました]。", "I come from Vietnam."),
    line("kuru", Side::Humble, "係の者がすぐに[ます]。", "かかり の もの が すぐ に [ます]。", "One of our staff will come right away. (to a customer)"),
    line("iru", Side::Respectful, "田中先生は研究室に[ます]か。", "たなか せんせい は けんきゅうしつ に [ます] か。", "Is Professor Tanaka in the office?"),
    line("iru", Side::Respectful, "社長は今、会議室に[ます]。", "しゃちょう は いま、かいぎしつ に [ます]。", "The company president is in the meeting room now."),
    line("iru", Side::Humble, "私は六時まで会社に[ます]。", "わたし は ろくじ まで かいしゃ に [ます]。", "I am at the office until six."),
    line("iru", Side::Humble, "母は今、家に[ます]。", "はは は いま、いえ に [ます]。", "My mother is at home now. (to your teacher)"),
    line("iu", Side::Respectful, "先生は何と[ました]か。", "せんせい は なん と [ました] か。", "What did the professor say?"),
    line("iu", Side::Respectful, "社長もそう[ました]。", "しゃちょう も そう [ました]。", "The company president said so too."),
    line("iu", Side::Humble, "私は田中と[ます]。", "わたし は たなか と [ます]。", "My name is Tanaka."),
    line("iu", Side::Humble, "兄もそう[ました]。", "あに も そう [ました]。", "My older brother said so too. (to your boss)"),
    line("suru", Side::Respectful, "社長は毎週ゴルフを[ます]。", "しゃちょう は まいしゅう ゴルフ を [ます]。", "The company president plays golf every week."),
    line("suru", Side::Respectful, "お客様、コーヒーに[ます]か。", "おきゃくさま、コーヒー に [ます] か。", "Will you have coffee? (to a customer)"),
    line("suru", Side::Humble, "会議の準備は私が[ます]。", "かいぎ の じゅんび は わたし が [ます]。", "I will do the preparations for the meeting."),
    line("suru", Side::Humble, "後で私から電話を[ます]。", "あと で わたし から でんわ を [ます]。", "I will phone you later."),
    line("miru", Side::Respectful, "先生はもうこの映画を[ました]か。", "せんせい は もう この えいが を [ました] か。", "Has the professor seen this film yet?"),
    line("miru", Side::Respectful, "社長は毎晩ニュースを[ます]。", "しゃちょう は まいばん ニュース を [ます]。", "The company president watches the news every evening."),
    line("miru", Side::Humble, "先生の絵を[ました]。", "せんせい の え を [ました]。", "I saw the professor's paintings."),
    line("miru", Side::Humble, "切符を[ます]。", "きっぷ を [ます]。", "Let me see your ticket. (the conductor)"),
    line("shiru", Side::Respectful, "先生は田中さんを[ます]か。", "せんせい は たなか さん を [ます] か。", "Does the professor know Tanaka?"),
    line("shiru", Side::Respectful, "社長はその店をよく[ます]。", "しゃちょう は その みせ を よく [ます]。", "The company president knows that restaurant well."),
    line("shiru", Side::Humble, "そのことは私もよく[ます]。", "その こと は わたし も よく [ます]。", "I know about that well too."),
    line("shiru", Side::Humble, "お名前は前から[ます]。", "おなまえ は まえ から [ます]。", "I have known your name for a long time."),
    line("au", Side::Respectful, "社長は午後、市長に[ます]。", "しゃちょう は ごご、しちょう に [ます]。", "The company president is meeting the mayor this afternoon."),
    line("au", Side::Respectful, "先生は昨日、どなたに[ました]か。", "せんせい は きのう、どなた に [ました] か。", "Who did the professor meet yesterday?"),
    line("au", Side::Humble, "昨日、初めて先生のご家族に[ました]。", "きのう、はじめて せんせい の ごかぞく に [ました]。", "I met the professor's family for the first time yesterday."),
    line("au", Side::Humble, "私は去年、社長に一度[ました]。", "わたし は きょねん、しゃちょう に いちど [ました]。", "I met the company president once last year."),
    line("ageru", Side::Respectful, "先生が私に辞書を[ました]。", "せんせい が わたし に じしょ を [ました]。", "The professor gave me a dictionary."),
    line("ageru", Side::Respectful, "お客様が私たちにお菓子を[ました]。", "おきゃくさま が わたしたち に おかし を [ました]。", "The customer gave us some sweets."),
    line("ageru", Side::Humble, "私は先生に花を[ました]。", "わたし は せんせい に はな を [ました]。", "I gave the professor flowers."),
    line("ageru", Side::Humble, "お客様にカタログを[ます]。", "おきゃくさま に カタログ を [ます]。", "We give our customers a catalogue."),
    line("morau", Side::Respectful, "社長はお祝いの花を[ました]。", "しゃちょう は おいわい の はな を [ました]。", "The company president received flowers to celebrate."),
    line("morau", Side::Respectful, "お客様は昨日、荷物を[ました]。", "おきゃくさま は きのう、にもつ を [ました]。", "The customer received the parcel yesterday."),
    line("morau", Side::Humble, "私は先生からお手紙を[ました]。", "わたし は せんせい から おてがみ を [ました]。", "I received a letter from the professor."),
    line("morau", Side::Humble, "妹も社長からお土産を[ました]。", "いもうと も しゃちょう から おみやげ を [ました]。", "My younger sister also got a souvenir from the company president."),
    line("kiku", Side::Respectful, "先生はいつも学生の話を[ます]。", "せんせい は いつも がくせい の はなし を [ます]。", "The professor always listens to what the students say."),
    line("kiku", Side::Respectful, "社長はこの曲をもう[ました]か。", "しゃちょう は この きょく を もう [ました] か。", "Has the company president heard this song yet?"),
    line("kiku", Side::Humble, "昨日、先生のお話を[ました]。", "きのう、せんせい の おはなし を [ました]。", "I heard the professor's talk yesterday."),
    line("kiku", Side::Humble, "少し[ます]が、駅はどちらですか。", "すこし [ます] が、えき は どちら です か。", "May I ask you something? Which way is the station?"),
    line("yomu", Side::Respectful, "先生は毎朝、新聞を[ます]。", "せんせい は まいあさ、しんぶん を [ます]。", "The professor reads the newspaper every morning."),
    line("yomu", Side::Respectful, "社長はこの本をもう[ました]か。", "しゃちょう は この ほん を もう [ました] か。", "Has the company president read this book yet?"),
    line("yomu", Side::Humble, "先生の本を[ました]。", "せんせい の ほん を [ました]。", "I read the professor's book."),
    line("yomu", Side::Humble, "お手紙を[ました]。", "おてがみ を [ました]。", "I read your letter."),
    line("kariru", Side::Respectful, "先生は図書館で本を[ました]。", "せんせい は としょかん で ほん を [ました]。", "The professor borrowed a book from the library."),
    line("kariru", Side::Respectful, "社長は昨日、誰かの傘を[ました]。", "しゃちょう は きのう、だれか の かさ を [ました]。", "The company president borrowed somebody's umbrella yesterday."),
    line("kariru", Side::Humble, "私は先生に本を[ました]。", "わたし は せんせい に ほん を [ました]。", "I borrowed a book from the professor."),
    line("kariru", Side::Humble, "すみません、ペンを[ます]。", "すみません、ペン を [ます]。", "Excuse me, I'll borrow your pen."),
    line("matsu", Side::Respectful, "社長は一時間も[ました]。", "しゃちょう は いちじかん も [ました]。", "The company president waited for a whole hour."),
    line("matsu", Side::Respectful, "お客様はあちらで[ます]。", "おきゃくさま は あちら で [ます]。", "The customer will wait over there."),
    line("matsu", Side::Humble, "私は駅の前で[ます]。", "わたし は えき の まえ で [ます]。", "I will wait for you in front of the station."),
    line("matsu", Side::Humble, "私は入口で先生を[ました]。", "わたし は いりぐち で せんせい を [ました]。", "I waited for the professor at the entrance."),
    line("motsu", Side::Respectful, "社長はご自分で荷物を[ました]。", "しゃちょう は ごじぶん で にもつ を [ました]。", "The company president carried the luggage in person."),
    line("motsu", Side::Respectful, "先生はいつも大きいかばんを[ます]。", "せんせい は いつも おおきい かばん を [ます]。", "The professor always carries a big bag."),
    line("motsu", Side::Humble, "お荷物は私が[ます]。", "おにもつ は わたし が [ます]。", "I will carry your luggage."),
    line("motsu", Side::Humble, "先生のかばんは弟が[ます]。", "せんせい の かばん は おとうと が [ます]。", "My younger brother will carry the professor's bag."),
];

/// Words too close to offer in each other's questions: 伺う is also "go",
/// いただく is both "eat" and "receive", and a letter can be 拝見 or 拝読.
const CLOSE: &[&[&str]] =
    &[&["iku", "kuru", "iru", "kiku"], &["taberu", "morau", "ageru", "kariru"], &["miru", "yomu"], &["matsu", "au"], &["kariru", "motsu"]];

pub fn word_by_id(id: &str) -> Option<&'static Word> {
    WORDS.iter().find(|w| w.id == id)
}

impl Word {
    pub fn verb(&self, side: Side) -> &Verb {
        match side {
            Side::Respectful => &self.respectful,
            Side::Humble => &self.humble,
        }
    }

    pub fn lines(&self) -> impl Iterator<Item = &'static Line> + use<> {
        let id = self.id;
        LINES.iter().filter(move |l| l.word == id)
    }

    /// `食べる・飲む → 召し上がる / いただく`
    pub fn title(&self) -> String {
        format!("{} → {} / {}", self.plain.0, self.respectful.written, self.humble.written)
    }
}

/// `text` around its brackets, and the ending in them.
fn cut(text: &'static str) -> (&'static str, &'static str, &'static str) {
    let (before, rest) = text.split_once('[').unwrap_or((text, "]"));
    let (ending, after) = rest.split_once(']').unwrap_or((rest, ""));
    (before, ending, after)
}

impl Line {
    fn about(&self) -> Option<&'static Word> {
        word_by_id(self.word)
    }

    pub fn parts(&self) -> (&'static str, &'static str) {
        let (before, _, after) = cut(self.japanese);
        (before, after)
    }

    /// The whole sentence and its reading.
    pub fn full(&self) -> (String, String) {
        let Some(v) = self.about().map(|w| w.verb(self.side)) else { return Default::default() };
        let whole = |text, stem| {
            let (before, ending, after) = cut(text);
            format!("{before}{stem}{ending}{after}")
        };
        (whole(self.japanese, v.stem.0), whole(self.kana, v.stem.1))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub word: &'static Word,
    pub line: &'static Line,
    /// (written, kana) of each choice.
    pub options: Vec<(String, String)>,
    pub answer: usize,
}

/// `line` with its word's two verbs and another word's two.
pub fn ask(line: &'static Line, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let word = line.about()?;
    let ending = cut(line.japanese).1;
    let form = |v: &Verb| (format!("{}{ending}", v.stem.0), format!("{}{ending}", v.stem.1));
    let close = |id: &str| id == word.id || CLOSE.iter().any(|g| g.contains(&word.id) && g.contains(&id));
    let others: Vec<&Word> = WORDS.iter().filter(|w| !close(w.id)).collect();
    let other = others[rand_below(others.len())];
    let right = form(word.verb(line.side));
    let mut options = vec![right.clone(), form(&word.respectful), form(&word.humble), form(&other.respectful), form(&other.humble)];
    // The right one was put first; drop the copy.
    let copy = 1 + options[1..].iter().position(|o| *o == right)?;
    options.remove(copy);
    for i in 0..options.len() {
        let j = i + rand_below(options.len() - i);
        options.swap(i, j);
    }
    let answer = options.iter().position(|o| *o == right)?;
    Some(Question { word, line, options, answer })
}

pub fn event_id(word: &Word) -> String {
    format!("{KEIGO_PREFIX}{}", word.id)
}

pub type Scores = BTreeMap<&'static str, Score>;

/// The score of each word answered so far. `history` is oldest first.
pub fn scores(history: &[ReviewEvent]) -> Scores {
    score::scores(history, |e| e.keigo().map(|w| w.id))
}

/// How many words are weak, going well, and not tried yet.
pub fn tally(scores: &Scores) -> (usize, usize, usize) {
    let weak = scores.values().filter(|s| s.is_weak()).count();
    (weak, scores.len() - weak, WORDS.len() - scores.len())
}

/// The next question: words missed or not tried more often, and sentences
/// in `recent` (their Japanese, see [`Line::key`]) wait.
pub fn question(scores: &Scores, recent: &[&str], mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let fresh = |w: &Word| w.lines().filter(|l| !recent.contains(&l.key())).collect::<Vec<_>>();
    let pool: Vec<_> = WORDS.iter().map(|w| (w.id, fresh(w))).filter(|(_, l)| !l.is_empty()).collect();
    let weights: Vec<usize> = pool.iter().map(|(id, _)| scores.get(id).copied().unwrap_or_default().weight()).collect();
    let (_, lines) = &pool[score::pick_weighted(&weights, rand_below(weights.iter().sum::<usize>().max(1)))?];
    ask(lines[rand_below(lines.len())], rand_below)
}

impl Line {
    /// Tells sentences apart within a session. Not saved.
    pub fn key(&self) -> &'static str {
        self.japanese
    }
}

/// A question about `word`.
pub fn about(word: &Word, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let lines: Vec<_> = word.lines().collect();
    (!lines.is_empty()).then(|| lines[rand_below(lines.len())]).and_then(|l| ask(l, rand_below))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjugate::{Class, Form, Inflector};
    use crate::dict::Dictionary;
    use crate::quiz::QuizMode;

    #[test]
    fn verbs_are_what_the_dictionary_says() {
        let dict = Dictionary::parse(include_str!("../../../public/dict/jmdict-eng-common-2026-12-07.tsv")).unwrap();
        let mut checked = 0;
        for w in WORDS {
            for v in [&w.respectful, &w.humble] {
                let found = dict.words().iter().find(|d| {
                    // おる is also 織る and 折る, but all change the same way.
                    d.readings.iter().any(|r| r == v.kana) && (v.written == v.kana || d.written.iter().any(|x| x == v.written))
                });
                let Some(class) = found.and_then(|d| d.pos.iter().find_map(|p| Class::of_pos(p))) else { continue };
                let polite = Inflector::new(v.written, v.kana, class).unwrap().form(Form::Polite).unwrap();
                assert_eq!((polite.written, polite.kana), (format!("{}ます", v.stem.0), format!("{}ます", v.stem.1)));
                checked += 1;
            }
        }
        assert!(checked >= 12, "{checked}");
    }

    #[test]
    fn every_word_has_both_sides() {
        assert!(LINES.iter().all(|l| l.about().is_some()));
        for w in WORDS {
            assert_eq!(WORDS.iter().filter(|o| o.id == w.id).count(), 1, "{}", w.id);
            for side in [Side::Respectful, Side::Humble] {
                assert!(w.lines().filter(|l| l.side == side).count() >= 2, "{} {side:?}", w.id);
            }
        }
    }

    #[test]
    fn lines_read_right_and_have_one_answer() {
        let mut seed = 7usize;
        let mut rand = move |n: usize| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345) % (1 << 31);
            (seed >> 8) % n
        };
        for l in LINES {
            let (text, kana) = l.full();
            assert!(!text.contains(['[', ']']) && !kana.chars().any(crate::kanji::is_kanji), "{text} {kana}");
            assert!(crate::furigana::align(&text, &kana).is_some(), "{text} {kana}");
            assert!(l.english.ends_with(['.', '?', ')']), "{}", l.english);
            for _ in 0..20 {
                let q = ask(l, &mut rand).unwrap();
                assert_eq!(q.options.len(), 4);
                assert!(text.contains(&q.options[q.answer].0), "{text}");
                let mut unique: Vec<_> = q.options.iter().map(|o| &o.0).collect();
                unique.sort_unstable();
                unique.dedup();
                assert_eq!(unique.len(), 4, "{q:?}");
            }
        }
    }

    #[test]
    fn scores_and_questions() {
        let ev = |id: &str, correct| ReviewEvent { at: 1, id: id.into(), correct, mode: QuizMode::Choice };
        let h = [ev("keigo:taberu", false), ev("keigo:from-the-future", false)];
        let s = scores(&h);
        assert_eq!(tally(&s), (1, 0, WORDS.len() - 1));
        assert!(h.iter().all(|e| !e.is_word()));
        let q = question(&s, &[], |_| 0).unwrap();
        assert_eq!((q.word.id, q.line.full().0.as_str()), ("taberu", "社長は毎朝、和食を召し上がります。"));
        let recent: Vec<_> = word_by_id("taberu").unwrap().lines().map(Line::key).collect();
        assert_eq!(question(&s, &recent, |_| 0).unwrap().word.id, "iku");
        assert!(WORDS.iter().all(|w| about(w, |_| 0).is_some_and(|q| q.word.id == w.id)));
    }
}
