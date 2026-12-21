//! Picking a counter (Phase 51): is it 三本, 三枚 or 三匹 for three pencils?
//! The numbers quiz ([`crate::numbers`]) asks how a count is read; this asks
//! which counter a thing takes.

use std::collections::BTreeMap;

use crate::history::{NUMBER_PREFIX, ReviewEvent};
use crate::numbers::{self, Counter, Item};
use crate::score::{self, Score};

/// Something to count.
#[derive(Debug, PartialEq, Eq)]
pub struct Thing {
    pub written: &'static str,
    /// Empty if it's written in kana.
    pub reading: &'static str,
    /// For two or more.
    pub english: &'static str,
    /// The id of its usual counter.
    pub counter: &'static str,
    /// Others here that people use for it too, so they are never offered as
    /// wrong answers.
    also: &'static [&'static str],
}

const fn thing(
    written: &'static str,
    reading: &'static str,
    english: &'static str,
    counter: &'static str,
    also: &'static [&'static str],
) -> Thing {
    Thing { written, reading, english, counter, also }
}

/// つ isn't here: it would do for most of these.
pub const THINGS: &[Thing] = &[
    // nin
    thing("学生", "がくせい", "students", "nin", &[]),
    thing("子供", "こども", "children", "nin", &[]),
    thing("友達", "ともだち", "friends", "nin", &[]),
    thing("先生", "せんせい", "teachers", "nin", &[]),
    thing("医者", "いしゃ", "doctors", "nin", &[]),
    thing("店員", "てんいん", "shop assistants", "nin", &[]),
    thing("家族", "かぞく", "family members", "nin", &[]),
    thing("外国人", "がいこくじん", "foreigners", "nin", &[]),
    thing("警官", "けいかん", "police officers", "nin", &[]),
    // hon
    thing("鉛筆", "えんぴつ", "pencils", "hon", &[]),
    thing("ペン", "", "pens", "hon", &[]),
    thing("傘", "かさ", "umbrellas", "hon", &[]),
    thing("木", "き", "trees", "hon", &[]),
    thing("瓶", "びん", "bottles", "hon", &[]),
    thing("バナナ", "", "bananas", "hon", &["ko"]),
    thing("花", "はな", "flowers", "hon", &["ko"]),
    thing("映画", "えいが", "films", "hon", &[]),
    thing("ネクタイ", "", "neckties", "hon", &[]),
    thing("川", "かわ", "rivers", "hon", &[]),
    thing("道", "みち", "roads", "hon", &[]),
    thing("歯", "は", "teeth", "hon", &["ko"]),
    thing("鍵", "かぎ", "keys", "hon", &["ko"]),
    thing("スプーン", "", "spoons", "hon", &["ko"]),
    // mai
    thing("紙", "かみ", "sheets of paper", "mai", &[]),
    thing("切手", "きって", "stamps", "mai", &[]),
    thing("切符", "きっぷ", "tickets", "mai", &[]),
    thing("写真", "しゃしん", "photos", "mai", &[]),
    thing("皿", "さら", "plates", "mai", &["ko"]),
    thing("シャツ", "", "shirts", "mai", &["chaku"]),
    thing("タオル", "", "towels", "mai", &["hon"]),
    thing("ハンカチ", "", "handkerchiefs", "mai", &[]),
    thing("葉書", "はがき", "postcards", "mai", &[]),
    thing("毛布", "もうふ", "blankets", "mai", &[]),
    thing("葉", "は", "leaves", "mai", &[]),
    thing("地図", "ちず", "maps", "mai", &[]),
    thing("セーター", "", "sweaters", "mai", &["chaku"]),
    // ko
    thing("卵", "たまご", "eggs", "ko", &[]),
    thing("りんご", "", "apples", "ko", &[]),
    thing("みかん", "", "mandarins", "ko", &[]),
    thing("おにぎり", "", "rice balls", "ko", &[]),
    thing("石", "いし", "stones", "ko", &[]),
    thing("消しゴム", "けしごむ", "erasers", "ko", &[]),
    thing("箱", "はこ", "boxes", "ko", &[]),
    thing("飴", "あめ", "sweets", "ko", &[]),
    thing("ボール", "", "balls", "ko", &[]),
    thing("玉ねぎ", "たまねぎ", "onions", "ko", &[]),
    thing("桃", "もも", "peaches", "ko", &[]),
    thing("荷物", "にもつ", "pieces of luggage", "ko", &[]),
    // hai
    thing("コーヒー", "", "cups of coffee", "hai", &["hon"]),
    thing("お茶", "おちゃ", "cups of tea", "hai", &["hon"]),
    thing("紅茶", "こうちゃ", "cups of black tea", "hai", &["hon"]),
    thing("水", "みず", "glasses of water", "hai", &["hon"]),
    thing("ご飯", "ごはん", "bowls of rice", "hai", &[]),
    thing("味噌汁", "みそしる", "bowls of miso soup", "hai", &[]),
    thing("ラーメン", "", "bowls of ramen", "hai", &[]),
    thing("ビール", "", "glasses of beer", "hai", &["hon"]),
    thing("ワイン", "", "glasses of wine", "hai", &["hon"]),
    thing("スープ", "", "bowls of soup", "hai", &[]),
    // satsu
    thing("本", "ほん", "books", "satsu", &[]),
    thing("雑誌", "ざっし", "magazines", "satsu", &[]),
    thing("辞書", "じしょ", "dictionaries", "satsu", &[]),
    thing("ノート", "", "notebooks", "satsu", &[]),
    thing("漫画", "まんが", "comic books", "satsu", &[]),
    thing("教科書", "きょうかしょ", "textbooks", "satsu", &[]),
    thing("小説", "しょうせつ", "novels", "satsu", &[]),
    thing("日記", "にっき", "diaries", "satsu", &[]),
    // hiki
    thing("猫", "ねこ", "cats", "hiki", &[]),
    thing("犬", "いぬ", "dogs", "hiki", &["tou"]),
    thing("魚", "さかな", "fish", "hiki", &["hon", "mai"]),
    thing("虫", "むし", "insects", "hiki", &["tou"]),
    thing("ねずみ", "", "mice", "hiki", &[]),
    thing("蛇", "へび", "snakes", "hiki", &["hon"]),
    thing("猿", "さる", "monkeys", "hiki", &["tou"]),
    thing("金魚", "きんぎょ", "goldfish", "hiki", &[]),
    thing("カエル", "", "frogs", "hiki", &[]),
    // tou
    thing("牛", "うし", "cows", "tou", &[]),
    thing("馬", "うま", "horses", "tou", &[]),
    thing("象", "ぞう", "elephants", "tou", &[]),
    thing("ライオン", "", "lions", "tou", &[]),
    thing("クジラ", "", "whales", "tou", &[]),
    thing("虎", "とら", "tigers", "tou", &[]),
    thing("熊", "くま", "bears", "tou", &[]),
    thing("キリン", "", "giraffes", "tou", &[]),
    // wa
    thing("鳥", "とり", "birds", "wa", &[]),
    thing("鶏", "にわとり", "chickens", "wa", &[]),
    thing("鳩", "はと", "pigeons", "wa", &[]),
    thing("すずめ", "", "sparrows", "wa", &[]),
    thing("ペンギン", "", "penguins", "wa", &[]),
    thing("うさぎ", "", "rabbits", "wa", &["hiki"]),
    thing("アヒル", "", "ducks", "wa", &[]),
    thing("カラス", "", "crows", "wa", &[]),
    thing("白鳥", "はくちょう", "swans", "wa", &[]),
    // dai
    thing("車", "くるま", "cars", "dai", &[]),
    thing("自転車", "じてんしゃ", "bicycles", "dai", &[]),
    thing("テレビ", "", "televisions", "dai", &[]),
    thing("パソコン", "", "computers", "dai", &[]),
    thing("冷蔵庫", "れいぞうこ", "refrigerators", "dai", &[]),
    thing("カメラ", "", "cameras", "dai", &["ko"]),
    thing("バス", "", "buses", "dai", &["hon"]),
    thing("タクシー", "", "taxis", "dai", &[]),
    thing("ピアノ", "", "pianos", "dai", &[]),
    thing("洗濯機", "せんたくき", "washing machines", "dai", &[]),
    thing("ベッド", "", "beds", "dai", &[]),
    thing("電話", "でんわ", "telephones", "dai", &["hon", "ko"]),
    // chaku
    thing("スーツ", "", "suits", "chaku", &[]),
    thing("着物", "きもの", "kimono", "chaku", &["mai"]),
    thing("コート", "", "coats", "chaku", &["mai"]),
    thing("ドレス", "", "dresses", "chaku", &["mai"]),
    thing("水着", "みずぎ", "swimsuits", "chaku", &["mai"]),
    thing("ジャケット", "", "jackets", "chaku", &["mai"]),
    // soku
    thing("靴", "くつ", "pairs of shoes", "soku", &[]),
    thing("靴下", "くつした", "pairs of socks", "soku", &["mai"]),
    thing("スリッパ", "", "pairs of slippers", "soku", &[]),
    thing("サンダル", "", "pairs of sandals", "soku", &[]),
    thing("ブーツ", "", "pairs of boots", "soku", &[]),
    thing("下駄", "げた", "pairs of geta", "soku", &[]),
    thing("長靴", "ながぐつ", "pairs of rubber boots", "soku", &[]),
    // ken
    thing("家", "いえ", "houses", "ken", &[]),
    thing("店", "みせ", "shops", "ken", &[]),
    thing("レストラン", "", "restaurants", "ken", &[]),
    thing("本屋", "ほんや", "bookshops", "ken", &[]),
    thing("喫茶店", "きっさてん", "coffee shops", "ken", &[]),
    thing("パン屋", "ぱんや", "bakeries", "ken", &[]),
    thing("花屋", "はなや", "flower shops", "ken", &[]),
    thing("ホテル", "", "hotels", "ken", &[]),
];

/// Counters easily mixed up. A question offers one of these if it can.
const ALIKE: &[&[&str]] = &[&["hiki", "tou", "wa"], &["mai", "chaku", "soku"], &["hon", "mai", "ko", "satsu", "hai"], &["dai", "ken"]];

/// Counters to pick from.
pub const CHOICES: usize = 4;

/// Fewest and most to count. From two, as the English is plural.
const COUNTS: (u32, u32) = (2, 10);

/// Marks a counter picked, after [`NUMBER_PREFIX`]: `number:pick:hon`. Saved
/// in histories, so it never changes.
const PICK: &str = "pick:";

/// The counters asked about, in the order of [`numbers::COUNTERS`].
pub fn counters() -> impl Iterator<Item = &'static Counter> {
    numbers::COUNTERS.iter().filter(|c| THINGS.iter().any(|t| t.counter == c.id))
}

/// The counter an answer's key (without [`NUMBER_PREFIX`]) was about, if it
/// was from this quiz.
pub fn picked(key: &str) -> Option<&'static Counter> {
    let id = key.strip_prefix(PICK)?;
    counters().find(|c| c.id == id)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub thing: &'static Thing,
    pub n: u32,
    /// The same number with different counters.
    pub options: Vec<Item>,
    pub answer: usize,
}

impl Question {
    pub fn right(&self) -> Item {
        self.options[self.answer]
    }

    /// `3 pencils`
    pub fn english(&self) -> String {
        format!("{} {}", self.n, self.thing.english)
    }

    /// `鉛筆が三本`
    pub fn text(&self) -> String {
        format!("{}が{}", self.thing.written, self.right().written())
    }

    /// `えんぴつがさんぼん`
    pub fn reading(&self) -> String {
        let word = if self.thing.reading.is_empty() { self.thing.written } else { self.thing.reading };
        format!("{word}が{}", self.right().readings()[0])
    }

    /// The id its answers are kept under: one for each counter.
    pub fn event_id(&self) -> String {
        format!("{NUMBER_PREFIX}{PICK}{}", self.thing.counter)
    }
}

/// By counter id. `history` is oldest first.
pub type Scores = BTreeMap<&'static str, Score>;

pub fn scores(history: &[ReviewEvent]) -> Scores {
    score::scores(history, |e| picked(e.number()?).map(|c| c.id))
}

/// What to ask next: counters missed or not tried come up more often, and
/// things in `recent` wait. `rand_below(n)` must return a number in `0..n`.
pub fn question(scores: &Scores, recent: &[&str], mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let fresh = |id: &str| THINGS.iter().filter(|t| t.counter == id && !recent.contains(&t.written)).collect::<Vec<_>>();
    let sets: Vec<_> = counters().map(|c| (c.id, fresh(c.id))).filter(|(_, t)| !t.is_empty()).collect();
    let weights: Vec<_> = sets.iter().map(|(id, _)| scores.get(id).copied().unwrap_or_default().weight()).collect();
    let (_, things) = &sets[score::pick_weighted(&weights, rand_below(weights.iter().sum::<usize>().max(1)))?];
    Some(ask(things[rand_below(things.len())], rand_below))
}

/// A question about a thing that takes `counter`.
pub fn about(counter: &str, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let things: Vec<_> = THINGS.iter().filter(|t| t.counter == counter).collect();
    (!things.is_empty()).then(|| ask(things[rand_below(things.len())], rand_below))
}

/// A question about `thing`.
pub fn ask(thing: &'static Thing, mut rand_below: impl FnMut(usize) -> usize) -> Question {
    let (least, most) = COUNTS;
    let n = least + rand_below((most - least + 1) as usize) as u32;
    let mut wrong: Vec<&'static str> = counters().map(|c| c.id).filter(|id| *id != thing.counter && !thing.also.contains(id)).collect();
    for i in 0..wrong.len() {
        let j = i + rand_below(wrong.len() - i);
        wrong.swap(i, j);
    }
    let alike = |id: &str| ALIKE.iter().any(|g| g.contains(&thing.counter) && g.contains(&id));
    if let Some(i) = wrong.iter().position(|id| alike(id)) {
        wrong.swap(0, i);
    }
    wrong.truncate(CHOICES - 1);
    let answer = rand_below(wrong.len() + 1);
    wrong.insert(answer, thing.counter);
    Question { thing, n, options: wrong.into_iter().map(|set| Item { set, n }).collect(), answer }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quiz::QuizMode;

    #[test]
    fn things_are_complete() {
        let ids: Vec<_> = counters().map(|c| c.id).collect();
        assert_eq!(ids.len(), 13);
        for t in THINGS {
            assert!(numbers::counter(t.counter).is_some(), "{t:?}");
            assert!(t.also.iter().all(|a| ids.contains(a) && *a != t.counter), "{t:?}");
            assert!(!t.english.is_empty(), "{t:?}");
            let kanji = t.written.chars().any(crate::kanji::is_kanji);
            assert_eq!(kanji, !t.reading.is_empty(), "{t:?}");
            assert!(t.reading.chars().all(|c| matches!(c, 'ぁ'..='ゖ')), "{t:?}");
            assert_eq!(THINGS.iter().filter(|o| o.written == t.written).count(), 1, "{t:?}");
        }
        // Enough that a counter doesn't give one thing away.
        assert!(ids.iter().all(|id| THINGS.iter().filter(|t| t.counter == *id).count() >= 6));
        assert!(ALIKE.iter().flat_map(|g| g.iter()).all(|id| ids.contains(id)));
    }

    #[test]
    fn asks_with_one_right_counter() {
        let mut seed = 7usize;
        let mut rand = move |n: usize| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345) % (1 << 31);
            (seed >> 8) % n
        };
        for t in THINGS {
            for _ in 0..20 {
                let q = ask(t, &mut rand);
                assert_eq!((q.options.len(), q.right().set), (CHOICES, t.counter));
                assert!((2..=10).contains(&q.n));
                let mut sets: Vec<_> = q.options.iter().map(|o| o.set).collect();
                assert!(sets.iter().all(|s| !t.also.contains(s)), "{q:?}");
                sets.sort_unstable();
                sets.dedup();
                assert_eq!(sets.len(), CHOICES);
                assert!(q.options.iter().all(|o| !o.readings().is_empty()));
            }
        }
    }

    #[test]
    fn says_the_answer() {
        let pencils = THINGS.iter().find(|t| t.written == "鉛筆").unwrap();
        let q = ask(pencils, |n| 1.min(n - 1));
        assert_eq!((q.english().as_str(), q.text().as_str(), q.reading().as_str()), ("3 pencils", "鉛筆が三本", "えんぴつがさんぼん"));
        assert_eq!(q.event_id(), "number:pick:hon");
    }

    #[test]
    fn asks_weak_counters_more_and_lets_recent_things_wait() {
        let ev = |id: &str, correct| ReviewEvent { at: 1, id: id.into(), correct, mode: QuizMode::Choice };
        let mut history = vec![ev("number:hon:3", true), ev("number:pick:tsu", true), ev("number:pick:mai", false)];
        history.extend((0..5).map(|_| ev("number:pick:hon", true)));
        let s = scores(&history);
        assert_eq!(s.keys().copied().collect::<Vec<_>>(), ["hon", "mai"]);
        assert_eq!(crate::mistakes::mistakes(&history, 1).len(), 1, "mai was missed last time");
        assert!(counters().all(|c| about(c.id, |_| 0).is_some_and(|q| q.right().set == c.id)));
        assert_eq!(about("tsu", |_| 0), None);
        assert_eq!(numbers::scores(&history).sets.len(), 1, "nor in the reading quiz's scores");
        let total: usize = counters().map(|c| s.get(c.id).copied().unwrap_or_default().weight()).sum();
        let mut count = BTreeMap::new();
        for at in 0..total {
            let mut first = Some(at);
            let q = question(&s, &[], |_| first.take().unwrap_or(0)).unwrap();
            *count.entry(q.thing.counter).or_insert(0) += 1;
        }
        assert_eq!((count["hon"], count["mai"]), (1, 6));
        let but_one: Vec<_> = THINGS.iter().map(|t| t.written).filter(|w| *w != "猫").collect();
        assert_eq!(question(&s, &but_one, |_| 0).unwrap().thing.written, "猫");
    }
}
