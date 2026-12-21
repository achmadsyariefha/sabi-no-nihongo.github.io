//! Kanji that look alike (Phase 52): a word with one kanji left out, and
//! its look-alikes to pick from: ＿つ (まつ, to wait) is 待, not 持 or 特.

use std::collections::BTreeMap;

use crate::history::{KANJI_PREFIX, ReviewEvent};
use crate::model::DailyEntry;
use crate::score::{self, Score};

/// A kanji and an everyday word that uses it.
#[derive(Debug, PartialEq, Eq)]
pub struct Form {
    pub kanji: char,
    pub word: &'static str,
    pub reading: &'static str,
    pub english: &'static str,
}

const fn form(kanji: char, word: &'static str, reading: &'static str, english: &'static str) -> Form {
    Form { kanji, word, reading, english }
}

/// Kanji easily taken for each other. Each is in one set only, and no other
/// kanji of its set makes a word read the same in its place.
pub const SETS: &[&[Form]] = &[
    &[
        form('待', "待つ", "まつ", "to wait"),
        form('持', "持つ", "もつ", "to hold; to have"),
        form('特', "特別", "とくべつ", "special"),
        form('侍', "侍", "さむらい", "samurai"),
    ],
    &[
        form('未', "未満", "みまん", "less than; under"),
        form('末', "週末", "しゅうまつ", "weekend"),
        form('来', "来年", "らいねん", "next year"),
        form('米', "米", "こめ", "rice"),
    ],
    &[
        form('土', "土曜日", "どようび", "Saturday"),
        form('士', "弁護士", "べんごし", "lawyer"),
        form('工', "工場", "こうじょう", "factory"),
        form('上', "上着", "うわぎ", "jacket; outer clothes"),
    ],
    &[
        form('王', "王様", "おうさま", "king"),
        form('玉', "玉ねぎ", "たまねぎ", "onion"),
        form('主', "主人", "しゅじん", "head of the house; husband"),
        form('全', "全部", "ぜんぶ", "all"),
    ],
    &[
        form('人', "人間", "にんげん", "human being"),
        form('入', "入口", "いりぐち", "entrance"),
        form('八', "八月", "はちがつ", "August"),
    ],
    &[
        form('日', "毎日", "まいにち", "every day"),
        form('目', "目的", "もくてき", "purpose"),
        form('白', "白い", "しろい", "white"),
        form('自', "自分", "じぶん", "oneself"),
        form('百', "百", "ひゃく", "hundred"),
    ],
    &[
        form('大', "大学", "だいがく", "university"),
        form('犬', "犬", "いぬ", "dog"),
        form('太', "太い", "ふとい", "thick; fat"),
        form('天', "天気", "てんき", "weather"),
    ],
    &[
        form('千', "千", "せん", "thousand"),
        form('干', "干す", "ほす", "to hang out to dry"),
        form('牛', "牛乳", "ぎゅうにゅう", "milk"),
        form('午', "午前", "ごぜん", "morning; a.m."),
    ],
    &[
        form('木', "木曜日", "もくようび", "Thursday"),
        form('本', "日本", "にほん", "Japan"),
        form('休', "休む", "やすむ", "to rest"),
        form('体', "体", "からだ", "body"),
    ],
    &[
        form('左', "左", "ひだり", "left"),
        form('右', "右", "みぎ", "right"),
        form('石', "石", "いし", "stone"),
        form('若', "若い", "わかい", "young"),
    ],
    &[
        form('古', "古い", "ふるい", "old"),
        form('苦', "苦い", "にがい", "bitter"),
        form('吉', "不吉", "ふきつ", "unlucky; ominous"),
        form('告', "広告", "こうこく", "advertisement"),
    ],
    &[
        form('貝', "貝", "かい", "shellfish"),
        form('見', "見る", "みる", "to see"),
        form('具', "道具", "どうぐ", "tool"),
        form('員', "会社員", "かいしゃいん", "company employee"),
        form('買', "買う", "かう", "to buy"),
    ],
    &[
        form('学', "学校", "がっこう", "school"),
        form('字', "漢字", "かんじ", "Chinese characters"),
        form('宇', "宇宙", "うちゅう", "outer space"),
        form('子', "子供", "こども", "child"),
    ],
    &[
        form('問', "質問", "しつもん", "question"),
        form('間', "時間", "じかん", "time"),
        form('聞', "聞く", "きく", "to listen"),
        form('開', "開ける", "あける", "to open"),
        form('閉', "閉める", "しめる", "to close"),
        form('関', "関係", "かんけい", "relationship"),
    ],
    &[
        form('矢', "矢印", "やじるし", "arrow (on a sign)"),
        form('失', "失敗", "しっぱい", "failure"),
        form('夫', "夫", "おっと", "husband"),
        form('先', "先生", "せんせい", "teacher"),
    ],
    &[
        form('読', "読む", "よむ", "to read"),
        form('続', "続く", "つづく", "to continue"),
        form('売', "売る", "うる", "to sell"),
    ],
    &[
        form('話', "電話", "でんわ", "telephone"),
        form('語', "英語", "えいご", "English"),
        form('談', "相談", "そうだん", "consultation"),
        form('計', "時計", "とけい", "clock"),
    ],
    &[
        form('場', "場所", "ばしょ", "place"),
        form('湯', "お湯", "おゆ", "hot water"),
        form('陽', "太陽", "たいよう", "sun"),
        form('揚', "揚げる", "あげる", "to deep-fry"),
    ],
    &[
        form('借', "借りる", "かりる", "to borrow"),
        form('昔', "昔", "むかし", "long ago"),
        form('惜', "惜しい", "おしい", "so close; regrettable"),
        form('籍', "国籍", "こくせき", "nationality"),
    ],
    &[
        form('験', "試験", "しけん", "exam"),
        form('険', "危険", "きけん", "danger"),
        form('検', "検査", "けんさ", "inspection"),
        form('剣', "真剣", "しんけん", "serious"),
    ],
    &[
        form('復', "復習", "ふくしゅう", "going over a lesson"),
        form('複', "複雑", "ふくざつ", "complicated"),
        form('腹', "空腹", "くうふく", "hunger"),
        form('履', "履く", "はく", "to wear (shoes)"),
    ],
    &[
        form('識', "知識", "ちしき", "knowledge"),
        form('職', "職業", "しょくぎょう", "occupation"),
        form('織', "組織", "そしき", "organization"),
    ],
    &[
        form('積', "面積", "めんせき", "area; surface"),
        form('績', "成績", "せいせき", "grades; results"),
        form('責', "責任", "せきにん", "responsibility"),
        form('漬', "漬物", "つけもの", "pickles"),
    ],
    &[
        form('側', "右側", "みぎがわ", "right-hand side"),
        form('測', "測る", "はかる", "to measure"),
        form('則', "規則", "きそく", "rule"),
        form('例', "例えば", "たとえば", "for example"),
    ],
    &[
        form('観', "観光", "かんこう", "sightseeing"),
        form('権', "権利", "けんり", "a right"),
        form('勧', "勧める", "すすめる", "to recommend"),
        form('歓', "歓迎", "かんげい", "a welcome"),
    ],
    &[
        form('壁', "壁", "かべ", "wall"),
        form('癖', "癖", "くせ", "habit"),
        form('避', "避ける", "さける", "to avoid"),
        form('璧', "完璧", "かんぺき", "perfect"),
    ],
    &[
        form('幸', "幸せ", "しあわせ", "happiness"),
        form('辛', "辛い", "からい", "spicy"),
        form('辞', "辞書", "じしょ", "dictionary"),
    ],
    &[
        form('線', "新幹線", "しんかんせん", "bullet train"),
        form('緑', "緑", "みどり", "green"),
        form('縁', "縁起", "えんぎ", "omen; luck"),
        form('録', "記録", "きろく", "a record"),
    ],
    &[
        form('晴', "晴れる", "はれる", "to clear up (weather)"),
        form('清', "清潔", "せいけつ", "clean"),
        form('情', "情報", "じょうほう", "information"),
        form('精', "精神", "せいしん", "mind; spirit"),
        form('請', "申請", "しんせい", "application; request"),
    ],
    &[
        form('住', "住所", "じゅうしょ", "address"),
        form('注', "注意", "ちゅうい", "caution"),
        form('往', "往復", "おうふく", "round trip"),
        form('柱', "柱", "はしら", "pillar"),
        form('駐', "駐車場", "ちゅうしゃじょう", "car park"),
    ],
    &[
        form('低', "低い", "ひくい", "low"),
        form('底', "底", "そこ", "bottom"),
        form('抵', "抵抗", "ていこう", "resistance"),
    ],
    &[
        form('輪', "指輪", "ゆびわ", "ring (jewellery)"),
        form('論', "論文", "ろんぶん", "thesis"),
        form('輸', "輸出", "ゆしゅつ", "export"),
        form('倫', "倫理", "りんり", "ethics"),
    ],
    &[
        form('遣', "派遣", "はけん", "dispatch"),
        form('遺', "遺産", "いさん", "inheritance"),
        form('違', "違う", "ちがう", "to be different"),
        form('遠', "遠い", "とおい", "far"),
    ],
    &[
        form('技', "技術", "ぎじゅつ", "technology; skill"),
        form('枝', "枝", "えだ", "branch"),
        form('肢', "選択肢", "せんたくし", "choice; option"),
    ],
    &[
        form('礼', "失礼", "しつれい", "impolite"),
        form('札', "改札", "かいさつ", "ticket gate"),
        form('乱', "混乱", "こんらん", "confusion"),
    ],
    &[
        form('鳥', "鳥", "とり", "bird"),
        form('島', "島", "しま", "island"),
        form('馬', "馬", "うま", "horse"),
    ],
    &[
        form('雪', "雪", "ゆき", "snow"),
        form('雲', "雲", "くも", "cloud"),
        form('電', "電車", "でんしゃ", "train"),
        form('雷', "雷", "かみなり", "thunder"),
    ],
    &[
        form('氷', "氷", "こおり", "ice"),
        form('水', "水", "みず", "water"),
        form('永', "永遠", "えいえん", "eternity"),
        form('泳', "泳ぐ", "およぐ", "to swim"),
    ],
    &[
        form('酒', "お酒", "おさけ", "alcohol"),
        form('配', "心配", "しんぱい", "worry"),
        form('酔', "酔う", "よう", "to get drunk"),
    ],
    &[
        form('教', "教室", "きょうしつ", "classroom"),
        form('数', "数字", "すうじ", "digit; figure"),
        form('散', "散歩", "さんぽ", "a walk"),
        form('故', "事故", "じこ", "accident"),
    ],
    &[
        form('飲', "飲む", "のむ", "to drink"),
        form('飯', "ご飯", "ごはん", "cooked rice; meal"),
        form('館', "図書館", "としょかん", "library"),
        form('飾', "飾る", "かざる", "to decorate"),
    ],
    &[
        form('族', "家族", "かぞく", "family"),
        form('旅', "旅行", "りょこう", "travel"),
        form('施', "実施", "じっし", "carrying out"),
        form('旗', "国旗", "こっき", "national flag"),
    ],
    &[
        form('作', "作る", "つくる", "to make"),
        form('昨', "昨日", "きのう", "yesterday"),
        form('酢', "酢", "す", "vinegar"),
        form('詐', "詐欺", "さぎ", "fraud"),
    ],
    &[
        form('拾', "拾う", "ひろう", "to pick up"),
        form('捨', "捨てる", "すてる", "to throw away"),
        form('給', "給料", "きゅうりょう", "salary"),
    ],
    &[
        form('暑', "暑い", "あつい", "hot (weather)"),
        form('著', "著名", "ちょめい", "well-known; eminent"),
        form('署', "警察署", "けいさつしょ", "police station"),
        form('者', "医者", "いしゃ", "doctor"),
    ],
    &[
        form('徴', "特徴", "とくちょう", "feature"),
        form('微', "微妙", "びみょう", "subtle"),
        form('徹', "徹夜", "てつや", "staying up all night"),
    ],
    &[
        form('綱', "横綱", "よこづな", "sumo grand champion"),
        form('網', "網", "あみ", "net"),
        form('鋼', "鉄鋼", "てっこう", "steel"),
        form('縄', "縄", "なわ", "rope"),
    ],
    &[
        form('進', "進む", "すすむ", "to go forward"),
        form('運', "運ぶ", "はこぶ", "to carry"),
        form('連', "連絡", "れんらく", "getting in touch"),
        form('道', "道", "みち", "road"),
        form('週', "先週", "せんしゅう", "last week"),
    ],
    &[
        form('力', "力", "ちから", "power; strength"),
        form('刀', "刀", "かたな", "sword"),
        form('九', "九月", "くがつ", "September"),
        form('万', "万", "まん", "ten thousand"),
        form('方', "夕方", "ゆうがた", "evening"),
    ],
    &[
        form('名', "名前", "なまえ", "name"),
        form('各', "各地", "かくち", "every place"),
        form('多', "多い", "おおい", "many"),
    ],
    &[
        form('客', "観客", "かんきゃく", "audience"),
        form('容', "内容", "ないよう", "contents"),
        form('宿', "宿題", "しゅくだい", "homework"),
    ],
    &[
        form('親', "両親", "りょうしん", "parents"),
        form('新', "新しい", "あたらしい", "new"),
        form('薪', "薪", "まき", "firewood"),
    ],
    &[
        form('科', "科学", "かがく", "science"),
        form('料', "料理", "りょうり", "cooking"),
        form('斜', "斜め", "ななめ", "diagonal"),
    ],
    &[
        form('官', "警察官", "けいさつかん", "police officer"),
        form('宮', "宮殿", "きゅうでん", "palace"),
        form('管', "管理", "かんり", "management"),
        form('営', "営業", "えいぎょう", "business; sales"),
    ],
    &[
        form('倍', "倍", "ばい", "double"),
        form('部', "部屋", "へや", "room"),
        form('培', "栽培", "さいばい", "growing (plants)"),
    ],
];

/// Kanji to pick from, at most.
pub const CHOICES: usize = 4;

/// Marks these answers, after [`KANJI_PREFIX`]: `kanji:similar:待`. Saved in
/// histories, so it never changes.
pub const MARK: &str = "similar:";

/// The set a kanji is in.
pub fn set_of(kanji: char) -> Option<&'static [Form]> {
    SETS.iter().copied().find(|s| s.iter().any(|f| f.kanji == kanji))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub kanji: char,
    pub word: String,
    pub reading: String,
    pub english: String,
    /// Whether it's one of your saved words.
    pub yours: bool,
    pub options: Vec<char>,
    pub answer: usize,
}

impl Question {
    /// The word with the kanji left out: `＿つ`.
    pub fn gap(&self) -> String {
        self.word.replace(self.kanji, "＿")
    }

    pub fn event_id(&self) -> String {
        format!("{KANJI_PREFIX}{MARK}{}", self.kanji)
    }
}

pub type Scores = BTreeMap<char, Score>;

/// The kanji an answer was about, if it was from this quiz.
pub fn asked(e: &ReviewEvent) -> Option<char> {
    let mut rest = e.id.strip_prefix(KANJI_PREFIX)?.strip_prefix(MARK)?.chars();
    rest.next().filter(|c| rest.next().is_none() && set_of(*c).is_some())
}

/// Scores by kanji. `history` is oldest first.
pub fn scores(history: &[ReviewEvent]) -> Scores {
    score::scores(history, asked)
}

/// Your words that can ask about `kanji`: those with none of its
/// look-alikes, and with something to tell which word it is.
fn your_words<'a>(kanji: char, set: &[Form], entries: &'a [DailyEntry]) -> Vec<&'a DailyEntry> {
    entries
        .iter()
        .filter(|e| {
            e.japanese.contains(kanji)
                && !e.translation.trim().is_empty()
                && !e.translation.contains(kanji)
                && !e.reading.contains(kanji)
                && !set.iter().any(|f| f.kanji != kanji && e.japanese.contains(f.kanji))
        })
        .collect()
}

/// What to ask next: half the time a kanji in your words, while any is left.
/// Kanji missed or not tried come up more often; those in `recent` wait. `rand_below(n)` must return a
/// number in `0..n`.
pub fn question(entries: &[DailyEntry], scores: &Scores, recent: &[char], mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let forms: Vec<(&'static [Form], &'static Form)> =
        SETS.iter().flat_map(|s| s.iter().map(move |f| (*s, f))).filter(|(_, f)| !recent.contains(&f.kanji)).collect();
    let mine: Vec<Vec<&DailyEntry>> = forms.iter().map(|(s, f)| your_words(f.kanji, s, entries)).collect();
    let only_mine = mine.iter().any(|m| !m.is_empty()) && rand_below(2) == 0;
    let weights: Vec<usize> = forms
        .iter()
        .zip(&mine)
        .map(|((_, f), m)| if only_mine && m.is_empty() { 0 } else { scores.get(&f.kanji).copied().unwrap_or_default().weight() })
        .collect();
    let at = score::pick_weighted(&weights, rand_below(weights.iter().sum::<usize>().max(1)))?;
    let (set, form) = forms[at];
    Some(ask(set, form, &mine[at], rand_below))
}

/// A question about `kanji`, in one of your words if one will do.
pub fn about(kanji: char, entries: &[DailyEntry], rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let set = set_of(kanji)?;
    let form = set.iter().find(|f| f.kanji == kanji)?;
    Some(ask(set, form, &your_words(kanji, set, entries), rand_below))
}

fn ask(set: &[Form], form: &Form, mine: &[&DailyEntry], mut rand_below: impl FnMut(usize) -> usize) -> Question {
    let (word, reading, english) = match mine {
        [] => (form.word.to_owned(), form.reading.to_owned(), form.english.to_owned()),
        m => {
            let e = m[rand_below(m.len())];
            (e.japanese.trim().to_owned(), e.reading.trim().to_owned(), e.translation.trim().to_owned())
        }
    };
    let mut options: Vec<char> = set.iter().map(|f| f.kanji).filter(|k| *k != form.kanji).collect();
    for i in 0..options.len() {
        let j = i + rand_below(options.len() - i);
        options.swap(i, j);
    }
    options.truncate(CHOICES - 1);
    let answer = rand_below(options.len() + 1);
    options.insert(answer, form.kanji);
    Question { kanji: form.kanji, word, reading, english, yours: !mine.is_empty(), options, answer }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kanji::is_kanji;
    use crate::model::EntryDraft;
    use crate::quiz::QuizMode;

    fn entry(japanese: &str, reading: &str, translation: &str) -> DailyEntry {
        let draft = EntryDraft { japanese: japanese.into(), reading: reading.into(), translation: translation.into(), ..Default::default() };
        draft.build(None, || japanese.into(), "2026-12-01".parse().unwrap(), 0).unwrap()
    }

    fn all() -> impl Iterator<Item = (&'static [Form], &'static Form)> {
        SETS.iter().flat_map(|s| s.iter().map(move |f| (*s, f)))
    }

    /// Everything but `kanji`, so that it is asked next.
    fn others(kanji: char) -> Vec<char> {
        all().map(|(_, f)| f.kanji).filter(|k| *k != kanji).collect()
    }

    #[test]
    fn sets_are_complete() {
        assert!(SETS.iter().all(|s| s.len() >= 3));
        for (set, f) in all() {
            assert!(is_kanji(f.kanji) && f.word.contains(f.kanji), "{f:?}");
            assert!(!f.english.is_empty() && !f.reading.is_empty(), "{f:?}");
            assert!(f.reading.chars().all(|c| matches!(c, 'ぁ'..='ゖ')), "{f:?}");
            assert_eq!(all().filter(|(_, o)| o.kanji == f.kanji).count(), 1, "{f:?}");
            assert!(set.iter().all(|o| o.kanji == f.kanji || !f.word.contains(o.kanji)), "{f:?} gives a look-alike away");
        }
    }

    #[test]
    fn shipped_kanji_list_knows_them_all() {
        let list = crate::kanji::KanjiList::parse(include_str!("../../../public/dict/kanjidic2-en-2026-12-07.tsv")).unwrap();
        for (_, f) in all() {
            assert!(list.get(f.kanji).is_some_and(|k| !k.short_meaning().is_empty()), "{f:?}");
        }
    }

    #[test]
    fn asks_with_a_built_in_word() {
        let q = question(&[], &Scores::new(), &others('待'), |_| 0).unwrap();
        assert_eq!((q.gap().as_str(), q.reading.as_str(), q.yours), ("＿つ", "まつ", false));
        assert_eq!((q.options.len(), q.options[q.answer]), (4, '待'));
        assert_eq!(q.event_id(), "kanji:similar:待");
        // A set of six shows four.
        let q = question(&[], &Scores::new(), &others('問'), |_| 0).unwrap();
        assert_eq!(q.options.len(), CHOICES);
        assert_eq!(question(&[], &Scores::new(), &all().map(|(_, f)| f.kanji).collect::<Vec<_>>(), |_| 0), None);
    }

    #[test]
    fn asks_your_words_half_the_time() {
        let words = [entry("招待", "しょうたい", "invitation"), entry("待", "まつ", "the kanji 待"), entry("持参を待つ", "じさんをまつ", "x")];
        let q = question(&words, &Scores::new(), &others('待'), |n| n - 1).unwrap();
        assert_eq!((q.gap().as_str(), q.yours), ("招＿", true), "the others give it away or have two of the set");
        // The first number drawn decides whether to use your words.
        let ask = |own: usize, at: usize, recent: &[char]| {
            let mut draws = vec![at, own];
            question(&words, &Scores::new(), recent, |n| draws.pop().unwrap_or(0) % n).unwrap()
        };
        assert!((0..50).all(|at| ask(0, at, &[]).yours), "only 待 is in them");
        assert!((0..all().count()).filter(|at| ask(1, at * 6, &[]).yours).count() == 1, "anything");
        assert!(!ask(0, 0, &['待']).yours, "asked lately, so on to the others");

        // About one kanji, whatever was asked lately.
        let q = about('待', &words, |_| 0).unwrap();
        assert_eq!((q.kanji, q.word.as_str(), q.options[q.answer]), ('待', "招待", '待'));
        assert_eq!(about('持', &[], |_| 0).map(|q| q.word), Some("持つ".to_owned()));
        assert_eq!(about('猫', &words, |_| 0), None);
    }

    #[test]
    fn answers_count_for_the_kanji() {
        let ev = |id: &str, correct| ReviewEvent { at: 1, id: id.into(), correct, mode: QuizMode::Choice };
        let history = [ev("kanji:similar:待", true), ev("kanji:待", false), ev("kanji:similar:待待", true), ev("kanji:similar:猫", true)];
        assert_eq!(scores(&history), [('待', Score { right: 1, total: 1 })].into(), "apart from the kanji quiz");
        assert_eq!(history.iter().map(ReviewEvent::kanji).collect::<Vec<_>>(), [Some('待'), Some('待'), None, Some('猫')]);
        assert!(history.iter().all(|e| !e.is_word()));
    }
}
