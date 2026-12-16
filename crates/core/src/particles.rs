//! Particles (Phase 40): は, が, を, に, で and the others that tie a
//! Japanese sentence together. The quiz shows a sentence with a gap and
//! four particles to choose from.
//!
//! Two particles often both fit (学校に行く, 学校へ行く), so each sentence
//! lists its own three wrong choices, each one that doesn't fit there. The
//! sentences are written for this app.

use std::collections::BTreeMap;

use crate::history::ReviewEvent;
use crate::score::{self, Score};

#[derive(Debug, PartialEq, Eq)]
pub struct Particle {
    /// Stable id, kept in the review history.
    pub key: &'static str,
    pub kana: &'static str,
    /// What it does, in a line.
    pub uses: &'static str,
}

pub const PARTICLES: &[Particle] = &[
    Particle { key: "wa", kana: "は", uses: "The topic: what the sentence is about. Read わ." },
    Particle { key: "ga", kana: "が", uses: "Who or what does something or is there; what is liked, wanted or understood." },
    Particle { key: "wo", kana: "を", uses: "What an action is done to; the place you go through. Read お." },
    Particle { key: "ni", kana: "に", uses: "A point in time; where you go or where something is; who receives something." },
    Particle { key: "de", kana: "で", uses: "Where an action happens; what you use to do it." },
    Particle { key: "e", kana: "へ", uses: "The way you go, toward a place. Read え." },
    Particle { key: "to", kana: "と", uses: "And, between nouns; with someone." },
    Particle { key: "kara", kana: "から", uses: "From: a place, a time, or who gave something." },
    Particle { key: "made", kana: "まで", uses: "Until or as far as: a time or a place." },
    Particle { key: "mo", kana: "も", uses: "Also, too; with a question word and a negative, none at all." },
    Particle { key: "no", kana: "の", uses: "Of, 's: joins one noun to another." },
];

/// A sentence with the particle in brackets: `図書館[で]勉強します。`
#[derive(Debug, PartialEq, Eq)]
pub struct Sentence {
    /// Stable id, kept by a round: the particle's key and a number.
    pub id: &'static str,
    pub japanese: &'static str,
    /// The whole sentence in kana, words apart.
    pub reading: &'static str,
    pub english: &'static str,
    /// Three particles that don't fit here.
    pub wrong: [&'static str; 3],
    /// Why the right one does.
    pub why: &'static str,
}

const fn s(id: &'static str, japanese: &'static str, reading: &'static str, english: &'static str, wrong: [&'static str; 3], why: &'static str) -> Sentence {
    Sentence { id, japanese, reading, english, wrong, why }
}

pub const SENTENCES: &[Sentence] = &[
    // は
    s("wa-1", "私[は]学生です。", "わたし は がくせい です。", "I am a student.", ["を", "で", "へ"], "は marks the topic, the person the sentence is about."),
    s("wa-2", "今日[は]暑いですね。", "きょう は あつい です ね。", "It's hot today, isn't it?", ["を", "で", "から"], "は makes today the topic."),
    s("wa-3", "田中さん[は]先生です。", "たなか さん は せんせい です。", "Mr Tanaka is a teacher.", ["を", "へ", "で"], "は marks who the sentence is about."),
    s("wa-4", "この本[は]おもしろいです。", "この ほん は おもしろい です。", "This book is interesting.", ["を", "に", "で"], "は marks the topic, the book being described."),
    s("wa-5", "私の名前[は]山田です。", "わたし の なまえ は やまだ です。", "My name is Yamada.", ["を", "で", "へ"], "は marks the topic, my name."),
    // が
    s("ga-1", "猫[が]好きです。", "ねこ が すき です。", "I like cats.", ["で", "へ", "から"], "好き takes が for what is liked."),
    s("ga-2", "お金[が]ありません。", "おかね が ありません。", "I have no money.", ["を", "で", "へ"], "ある takes が for what there is or isn't."),
    s("ga-3", "机の上に本[が]あります。", "つくえ の うえ に ほん が あります。", "There is a book on the desk.", ["を", "へ", "から"], "ある takes が for what is there."),
    s("ga-4", "日本語[が]分かります。", "にほんご が わかります。", "I understand Japanese.", ["で", "へ", "から"], "分かる takes が for what is understood."),
    s("ga-5", "雨[が]降っています。", "あめ が ふって います。", "It is raining.", ["を", "で", "へ"], "が marks what is doing something, here the rain falling."),
    s("ga-6", "頭[が]痛いです。", "あたま が いたい です。", "I have a headache.", ["を", "で", "へ"], "が marks what hurts."),
    // を
    s("wo-1", "水[を]飲みます。", "みず を のみます。", "I drink water.", ["へ", "まで", "の"], "を marks what is drunk."),
    s("wo-2", "毎朝新聞[を]読みます。", "まいあさ しんぶん を よみます。", "I read the newspaper every morning.", ["へ", "まで", "に"], "を marks what is read."),
    s("wo-3", "窓[を]開けてください。", "まど を あけて ください。", "Please open the window.", ["へ", "で", "まで"], "を marks what is opened."),
    s("wo-4", "公園[を]散歩します。", "こうえん を さんぽ します。", "I take a walk through the park.", ["が", "と", "の"], "を marks the place you go through or along."),
    s("wo-5", "道[を]渡ります。", "みち を わたります。", "I cross the road.", ["が", "と", "の"], "を marks what you cross."),
    s("wo-6", "朝ご飯[を]食べました。", "あさごはん を たべました。", "I ate breakfast.", ["へ", "まで", "に"], "を marks what is eaten."),
    // に
    s("ni-1", "毎朝七時[に]起きます。", "まいあさ しちじ に おきます。", "I get up at seven every morning.", ["で", "を", "の"], "に marks a point in time."),
    s("ni-2", "学校[に]行きます。", "がっこう に いきます。", "I go to school.", ["を", "で", "の"], "に marks where you go. へ fits too."),
    s("ni-3", "妹[に]本をあげました。", "いもうと に ほん を あげました。", "I gave my sister a book.", ["で", "を", "から"], "に marks who receives something."),
    s("ni-4", "部屋[に]猫がいます。", "へや に ねこ が います。", "There is a cat in the room.", ["を", "へ", "まで"], "に marks where something is, with いる and ある."),
    s("ni-5", "駅で友達[に]会いました。", "えき で ともだち に あいました。", "I met a friend at the station.", ["を", "で", "へ"], "会う takes に for who you meet. と fits too."),
    s("ni-6", "電車[に]乗ります。", "でんしゃ に のります。", "I get on the train.", ["を", "が", "で"], "乗る takes に for what you get on."),
    // で
    s("de-1", "図書館[で]勉強します。", "としょかん で べんきょう します。", "I study at the library.", ["へ", "が", "の"], "で marks where an action happens."),
    s("de-2", "バス[で]学校に行きます。", "バス で がっこう に いきます。", "I go to school by bus.", ["を", "へ", "まで"], "で marks how you go, what you use."),
    s("de-3", "はし[で]ご飯を食べます。", "はし で ごはん を たべます。", "I eat rice with chopsticks.", ["を", "へ", "に"], "で marks what you use."),
    s("de-4", "日本語[で]話してください。", "にほんご で はなして ください。", "Please speak in Japanese.", ["が", "へ", "に"], "で marks the language you use."),
    s("de-5", "公園[で]遊びます。", "こうえん で あそびます。", "I play in the park.", ["を", "が", "の"], "で marks where an action happens."),
    // へ
    s("e-1", "来週日本[へ]行きます。", "らいしゅう にほん へ いきます。", "I'm going to Japan next week.", ["を", "で", "が"], "へ marks the way you go. に fits too."),
    s("e-2", "家[へ]帰ります。", "いえ へ かえります。", "I go home.", ["を", "で", "が"], "へ marks where you are headed. に fits too."),
    s("e-3", "右[へ]曲がってください。", "みぎ へ まがって ください。", "Please turn right.", ["で", "が", "の"], "へ marks the direction. に fits too."),
    s("e-4", "東京[へ]引っ越しました。", "とうきょう へ ひっこしました。", "I moved to Tokyo.", ["が", "と", "の"], "へ marks where you moved to. に fits too."),
    s("e-5", "どこ[へ]行きますか。", "どこ へ いきます か。", "Where are you going?", ["が", "で", "の"], "へ marks where you are headed. に fits too."),
    // と
    s("to-1", "友達[と]映画を見ました。", "ともだち と えいが を みました。", "I watched a film with a friend.", ["を", "へ", "に"], "と marks who you do something with."),
    s("to-2", "パン[と]牛乳を買いました。", "パン と ぎゅうにゅう を かいました。", "I bought bread and milk.", ["を", "へ", "まで"], "と joins nouns: and."),
    s("to-3", "母[と]話しました。", "はは と はなしました。", "I talked with my mother.", ["を", "へ", "で"], "と marks who you talk with."),
    s("to-4", "姉[と]一緒に行きます。", "あね と いっしょ に いきます。", "I'm going with my older sister.", ["を", "に", "で"], "と goes with 一緒に: together with."),
    s("to-5", "犬[と]猫がいます。", "いぬ と ねこ が います。", "There are a dog and a cat.", ["を", "へ", "で"], "と joins nouns: and."),
    // から
    s("kara-1", "九時[から]五時まで働きます。", "くじ から ごじ まで はたらきます。", "I work from nine to five.", ["を", "へ", "が"], "から marks when something starts, often with まで."),
    s("kara-2", "駅[から]家まで歩きました。", "えき から いえ まで あるきました。", "I walked from the station to my house.", ["に", "へ", "が"], "から marks where you start."),
    s("kara-3", "中国[から]来ました。", "ちゅうごく から きました。", "I came from China.", ["を", "で", "の"], "から marks where someone comes from."),
    s("kara-4", "友達[から]手紙をもらいました。", "ともだち から てがみ を もらいました。", "I got a letter from a friend.", ["を", "で", "へ"], "から marks who gave something. に fits too."),
    s("kara-5", "明日[から]夏休みです。", "あした から なつやすみ です。", "Summer holidays start tomorrow.", ["を", "へ", "に"], "から marks when something starts."),
    // まで
    s("made-1", "駅[まで]歩きます。", "えき まで あるきます。", "I walk to the station.", ["が", "の", "と"], "まで marks as far as."),
    s("made-2", "夜遅く[まで]勉強しました。", "よる おそく まで べんきょう しました。", "I studied until late at night.", ["を", "へ", "が"], "まで marks until when."),
    s("made-3", "五時[まで]待ってください。", "ごじ まで まって ください。", "Please wait until five.", ["を", "へ", "が"], "まで marks until when."),
    s("made-4", "東京から大阪[まで]新幹線で行きました。", "とうきょう から おおさか まで しんかんせん で いきました。", "I went from Tokyo to Osaka by bullet train.", ["を", "が", "と"], "まで marks as far as, often after から."),
    s("made-5", "月曜日から金曜日[まで]働きます。", "げつようび から きんようび まで はたらきます。", "I work from Monday to Friday.", ["を", "へ", "が"], "まで marks until when, often after から."),
    // も
    s("mo-1", "私[も]学生です。", "わたし も がくせい です。", "I am a student too.", ["を", "で", "へ"], "も means also, too."),
    s("mo-2", "兄[も]姉もいます。", "あに も あね も います。", "I have both an older brother and an older sister.", ["を", "で", "へ"], "も after each noun means both."),
    s("mo-3", "今日[も]雨です。", "きょう も あめ です。", "It's raining today too.", ["を", "で", "へ"], "も means also, too."),
    s("mo-4", "肉も魚[も]食べます。", "にく も さかな も たべます。", "I eat both meat and fish.", ["へ", "で", "に"], "も after each noun means both."),
    s("mo-5", "誰[も]いません。", "だれ も いません。", "There is nobody here.", ["を", "で", "へ"], "も after a question word, with a negative, means none at all."),
    // の
    s("no-1", "これは私[の]かばんです。", "これ は わたし の かばん です。", "This is my bag.", ["を", "で", "へ"], "の joins nouns: my bag."),
    s("no-2", "田中さんは日本語[の]先生です。", "たなか さん は にほんご の せんせい です。", "Mr Tanaka is a Japanese teacher.", ["を", "で", "へ"], "の joins nouns: a teacher of Japanese."),
    s("no-3", "机[の]上に本があります。", "つくえ の うえ に ほん が あります。", "There is a book on the desk.", ["を", "で", "へ"], "の joins a place word: on top of the desk."),
    s("no-4", "友達[の]家に行きました。", "ともだち の いえ に いきました。", "I went to my friend's house.", ["を", "で", "へ"], "の joins nouns: a friend's house."),
    s("no-5", "兄は東京[の]大学で勉強しています。", "あに は とうきょう の だいがく で べんきょう して います。", "My older brother studies at a university in Tokyo.", ["を", "へ", "が"], "の joins nouns: a university in Tokyo."),
];

/// The particle with this key, if this version has it.
pub fn particle_by_key(key: &str) -> Option<&'static Particle> {
    PARTICLES.iter().find(|p| p.key == key)
}

pub fn sentence_by_id(id: &str) -> Option<&'static Sentence> {
    SENTENCES.iter().find(|s| s.id == id)
}

impl Particle {
    /// Its sentences.
    pub fn sentences(&'static self) -> impl Iterator<Item = &'static Sentence> {
        SENTENCES.iter().filter(move |s| s.particle() == Some(self))
    }
}

impl Sentence {
    /// The sentence around the gap, and the particle in it.
    pub fn parts(&self) -> Option<(&'static str, &'static str, &'static str)> {
        let (before, rest) = self.japanese.split_once('[')?;
        let (gap, after) = rest.split_once(']')?;
        Some((before, gap, after))
    }

    /// The particle that fits.
    pub fn particle(&self) -> Option<&'static Particle> {
        let key = self.id.split_once('-')?.0;
        particle_by_key(key)
    }

    /// The whole sentence.
    pub fn text(&self) -> String {
        self.japanese.replace(['[', ']'], "")
    }
}

/// One question: a sentence with a gap, and four particles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub sentence: &'static Sentence,
    pub before: &'static str,
    pub after: &'static str,
    pub options: [&'static str; 4],
    pub answer: usize,
}

impl Question {
    pub fn particle(&self) -> &'static Particle {
        self.sentence.particle().expect("checked when asked")
    }
}

/// The question about `sentence`, with the right particle among the wrong
/// ones at a random place.
pub fn ask(sentence: &'static Sentence, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let (before, gap, after) = sentence.parts()?;
    sentence.particle()?;
    let answer = rand_below(4);
    let mut options = [""; 4];
    let mut wrong = sentence.wrong.iter();
    for (i, o) in options.iter_mut().enumerate() {
        *o = if i == answer { gap } else { wrong.next()? };
    }
    Some(Question { sentence, before, after, options, answer })
}

/// The next question: particles missed lately or not tried yet more
/// often, then one of their sentences not in `recent` (ids, newest last)
/// if there is one, and never the newest again.
pub fn question(scores: &Scores, recent: &[&str], mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let weights: Vec<usize> = PARTICLES.iter().map(|p| scores.get(p.key).copied().unwrap_or_default().weight()).collect();
    let particle = &PARTICLES[score::pick_weighted(&weights, rand_below(weights.iter().sum()))?];
    let mut pool: Vec<&'static Sentence> = particle.sentences().filter(|s| !recent.contains(&s.id)).collect();
    if pool.is_empty() {
        pool = particle.sentences().filter(|s| recent.last() != Some(&s.id)).collect();
    }
    let sentence = pool.get(rand_below(pool.len()))?;
    ask(sentence, rand_below)
}

pub type Scores = BTreeMap<&'static str, Score>;

/// The score of each particle answered so far. `history` is oldest first.
pub fn scores(history: &[ReviewEvent]) -> Scores {
    score::scores(history, |e| e.particle().map(|p| p.key))
}

/// How many particles are weak, going well, and not tried yet.
pub fn tally(scores: &Scores) -> (usize, usize, usize) {
    let weak = scores.values().filter(|s| s.is_weak()).count();
    (weak, scores.len() - weak, PARTICLES.len() - scores.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::particle_event_id;
    use crate::quiz::QuizMode;

    #[test]
    fn sentences_fit() {
        let mut ids = std::collections::HashSet::new();
        for s in SENTENCES {
            assert!(ids.insert(s.id), "{} twice", s.id);
            let p = s.particle().unwrap_or_else(|| panic!("{}: no such particle", s.id));
            let (before, gap, _) = s.parts().unwrap();
            assert_eq!(gap, p.kana, "{}", s.japanese);
            assert!(!before.is_empty(), "{}", s.japanese);
            let mut seen = vec![gap];
            for w in s.wrong {
                assert!(PARTICLES.iter().any(|p| p.kana == w), "{}: {w} isn't a particle here", s.id);
                assert!(!seen.contains(&w), "{}: {w} twice", s.id);
                seen.push(w);
            }
            assert!(s.reading.contains(&format!(" {gap} ")), "{}: the reading has the particle apart", s.id);
            assert!(crate::furigana::align(&s.text(), s.reading).is_some(), "{}", s.japanese);
            for at in 0..4 {
                let q = ask(s, |_| at).unwrap();
                assert_eq!(q.options[q.answer], gap);
                assert_eq!(q.answer, at);
            }
        }
        for p in PARTICLES {
            assert!(p.sentences().count() >= 5, "{} has too few sentences", p.kana);
        }
    }

    #[test]
    fn asks_weak_particles_more_often() {
        let mut s = Scores::new();
        let q = question(&s, &[], |_| 0).unwrap();
        assert_eq!(q.sentence.id, "wa-1");
        assert_eq!(question(&s, &["wa-1", "wa-2"], |_| 0).unwrap().sentence.id, "wa-3", "not one asked lately");
        let all = ["wa-2", "wa-3", "wa-4", "wa-5", "wa-1"];
        assert_eq!(question(&s, &all, |_| 0).unwrap().sentence.id, "wa-2", "all asked lately: any but the last");
        s.insert("wa", Score { right: 5, total: 5 });
        // は now weighs 1 against 6 for each of the others.
        let n = 6 * (PARTICLES.len() - 1) + 1;
        let mut first = true;
        let q = question(&s, &[], |k| {
            if std::mem::take(&mut first) {
                assert_eq!(k, n);
                1
            } else {
                0
            }
        })
        .unwrap();
        assert_eq!(q.particle().key, "ga");
    }

    #[test]
    fn scores_from_history() {
        let ev = |id: String, correct| ReviewEvent { at: 0, id, correct, mode: QuizMode::Choice };
        let ni = particle_by_key("ni").unwrap();
        let h = [ev(particle_event_id(ni), false), ev(particle_event_id(ni), true), ev("particle:from-the-future".into(), false)];
        let s = scores(&h);
        assert_eq!(s, Scores::from([("ni", Score { right: 1, total: 2 })]));
        assert_eq!(tally(&s), (1, 0, PARTICLES.len() - 1));
        assert!(!h[0].is_word());
    }
}
