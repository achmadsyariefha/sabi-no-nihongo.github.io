//! Numbers and counters (Phase 35): how 三本, 八日 or 3,600 is read, and a
//! quiz on it.
//!
//! Counter readings are written out rather than built by rule: the sound
//! changes have too many exceptions. Plain numbers do follow rules.

use std::collections::BTreeMap;

use crate::history::ReviewEvent;
use crate::quiz;
use crate::score::{self, Score};

/// Stands for 何 ("how many") in place of a number.
pub const HOW_MANY: u32 = 0;

/// Ids of the two sets of plain numbers: 1 to 100, and 100 to 99,999.
pub const TO_100: &str = "to100";
pub const BIG: &str = "big";
const MAX: u32 = 99_999;

#[derive(Debug, PartialEq, Eq)]
pub struct Counter {
    pub id: &'static str,
    /// As written after a number: `本`.
    pub written: &'static str,
    /// Its usual sound: `ほん`.
    pub sound: &'static str,
    pub title: &'static str,
    /// What it's used for.
    pub about: &'static str,
    /// English for one, for more, and for "how many". `#` is the number and
    /// `#th` its ordinal.
    one: &'static str,
    many: &'static str,
    ask: &'static str,
    /// Readings for 1, 2, 3… then for 何. Other right readings follow a `|`.
    readings: &'static [&'static str],
}

/// Every counter, the most useful first.
pub const COUNTERS: &[Counter] = &[
    Counter {
        id: "tsu", written: "つ", sound: "つ", title: "Things", about: "anything without its own counter, and orders in a café",
        one: "# thing", many: "# things", ask: "how many things?",
        readings: &["ひとつ", "ふたつ", "みっつ", "よっつ", "いつつ", "むっつ", "ななつ", "やっつ", "ここのつ", "とお", "いくつ"],
    },
    Counter {
        id: "nin", written: "人", sound: "にん", title: "People", about: "people",
        one: "# person", many: "# people", ask: "how many people?",
        readings: &["ひとり", "ふたり", "さんにん", "よにん", "ごにん", "ろくにん", "ななにん|しちにん", "はちにん", "きゅうにん|くにん", "じゅうにん", "なんにん"],
    },
    Counter {
        id: "ji", written: "時", sound: "じ", title: "Hours of the clock", about: "what time it is",
        one: "# o'clock", many: "# o'clock", ask: "what time?",
        readings: &["いちじ", "にじ", "さんじ", "よじ", "ごじ", "ろくじ", "しちじ|ななじ", "はちじ", "くじ", "じゅうじ", "じゅういちじ", "じゅうにじ", "なんじ"],
    },
    Counter {
        id: "fun", written: "分", sound: "ふん", title: "Minutes", about: "minutes, past the hour or as a length of time",
        one: "# minute", many: "# minutes", ask: "how many minutes?",
        readings: &[
            "いっぷん", "にふん", "さんぷん", "よんぷん|よんふん", "ごふん", "ろっぷん", "ななふん|しちふん", "はっぷん|はちふん", "きゅうふん",
            "じゅっぷん|じっぷん", "なんぷん",
        ],
    },
    Counter {
        id: "nichi", written: "日", sound: "にち", title: "Days of the month", about: "dates; from 2 up, also a number of days",
        one: "the #th of the month", many: "the #th of the month", ask: "what day of the month?",
        readings: &[
            "ついたち", "ふつか", "みっか", "よっか", "いつか", "むいか", "なのか|なぬか", "ようか", "ここのか", "とおか",
            "じゅういちにち", "じゅうににち", "じゅうさんにち", "じゅうよっか", "じゅうごにち", "じゅうろくにち", "じゅうしちにち|じゅうななにち",
            "じゅうはちにち", "じゅうくにち|じゅうきゅうにち", "はつか", "にじゅういちにち", "にじゅうににち", "にじゅうさんにち", "にじゅうよっか",
            "にじゅうごにち", "にじゅうろくにち", "にじゅうしちにち|にじゅうななにち", "にじゅうはちにち", "にじゅうくにち|にじゅうきゅうにち",
            "さんじゅうにち", "さんじゅういちにち", "なんにち",
        ],
    },
    Counter {
        id: "gatsu", written: "月", sound: "がつ", title: "Months of the year", about: "January to December",
        one: "", many: "", ask: "what month?",
        readings: &[
            "いちがつ", "にがつ", "さんがつ", "しがつ", "ごがつ", "ろくがつ", "しちがつ", "はちがつ", "くがつ", "じゅうがつ", "じゅういちがつ",
            "じゅうにがつ", "なんがつ",
        ],
    },
    Counter {
        id: "shuukan", written: "週間", sound: "しゅうかん", title: "Weeks", about: "a number of weeks",
        one: "# week", many: "# weeks", ask: "how many weeks?",
        readings: &[
            "いっしゅうかん", "にしゅうかん", "さんしゅうかん", "よんしゅうかん", "ごしゅうかん", "ろくしゅうかん", "ななしゅうかん|しちしゅうかん",
            "はっしゅうかん|はちしゅうかん", "きゅうしゅうかん", "じゅっしゅうかん|じっしゅうかん", "なんしゅうかん",
        ],
    },
    Counter {
        id: "kagetsu", written: "か月", sound: "かげつ", title: "Months", about: "a number of months",
        one: "# month", many: "# months", ask: "how many months?",
        readings: &[
            "いっかげつ", "にかげつ", "さんかげつ", "よんかげつ", "ごかげつ", "ろっかげつ", "ななかげつ|しちかげつ", "はちかげつ|はっかげつ",
            "きゅうかげつ", "じゅっかげつ|じっかげつ", "なんかげつ",
        ],
    },
    Counter {
        id: "nen", written: "年", sound: "ねん", title: "Years", about: "a number of years, or a year's name",
        one: "# year", many: "# years", ask: "how many years?",
        readings: &[
            "いちねん", "にねん", "さんねん", "よねん", "ごねん", "ろくねん", "ななねん|しちねん", "はちねん", "きゅうねん|くねん", "じゅうねん",
            "なんねん",
        ],
    },
    Counter {
        id: "sai", written: "歳", sound: "さい", title: "Age", about: "how old someone is; 20 is its own word",
        one: "# year old", many: "# years old", ask: "how old?",
        readings: &[
            "いっさい", "にさい", "さんさい", "よんさい", "ごさい", "ろくさい", "ななさい", "はっさい", "きゅうさい", "じゅっさい|じっさい",
            "なんさい",
        ],
    },
    Counter {
        id: "hon", written: "本", sound: "ほん", title: "Long things", about: "pens, bottles, trees, umbrellas",
        one: "# long thing", many: "# long things", ask: "how many long things?",
        readings: &[
            "いっぽん", "にほん", "さんぼん", "よんほん", "ごほん", "ろっぽん", "ななほん|しちほん", "はっぽん|はちほん", "きゅうほん",
            "じゅっぽん|じっぽん", "なんぼん",
        ],
    },
    Counter {
        id: "mai", written: "枚", sound: "まい", title: "Flat things", about: "paper, tickets, plates, shirts",
        one: "# flat thing", many: "# flat things", ask: "how many flat things?",
        readings: &[
            "いちまい", "にまい", "さんまい", "よんまい|よまい", "ごまい", "ろくまい", "ななまい|しちまい", "はちまい", "きゅうまい", "じゅうまい",
            "なんまい",
        ],
    },
    Counter {
        id: "ko", written: "個", sound: "こ", title: "Small things", about: "apples, eggs, sweets",
        one: "# small thing", many: "# small things", ask: "how many small things?",
        readings: &[
            "いっこ", "にこ", "さんこ", "よんこ", "ごこ", "ろっこ", "ななこ|しちこ", "はっこ|はちこ", "きゅうこ", "じゅっこ|じっこ", "なんこ",
        ],
    },
    Counter {
        id: "hai", written: "杯", sound: "はい", title: "Cups and bowls", about: "drinks, bowls of rice, spoonfuls",
        one: "# cup", many: "# cups", ask: "how many cups?",
        readings: &[
            "いっぱい", "にはい", "さんばい", "よんはい", "ごはい", "ろっぱい", "ななはい|しちはい", "はっぱい|はちはい", "きゅうはい",
            "じゅっぱい|じっぱい", "なんばい",
        ],
    },
    Counter {
        id: "satsu", written: "冊", sound: "さつ", title: "Books", about: "books, magazines, notebooks",
        one: "# book", many: "# books", ask: "how many books?",
        readings: &[
            "いっさつ", "にさつ", "さんさつ", "よんさつ", "ごさつ", "ろくさつ", "ななさつ|しちさつ", "はっさつ|はちさつ", "きゅうさつ",
            "じゅっさつ|じっさつ", "なんさつ",
        ],
    },
    Counter {
        id: "hiki", written: "匹", sound: "ひき", title: "Small animals", about: "cats, dogs, fish, insects",
        one: "# small animal", many: "# small animals", ask: "how many small animals?",
        readings: &[
            "いっぴき", "にひき", "さんびき", "よんひき", "ごひき", "ろっぴき", "ななひき|しちひき", "はっぴき|はちひき", "きゅうひき",
            "じゅっぴき|じっぴき", "なんびき",
        ],
    },
    Counter {
        id: "dai", written: "台", sound: "だい", title: "Machines", about: "cars, bicycles, computers",
        one: "# machine", many: "# machines", ask: "how many machines?",
        readings: &[
            "いちだい", "にだい", "さんだい", "よんだい", "ごだい", "ろくだい", "ななだい|しちだい", "はちだい", "きゅうだい", "じゅうだい",
            "なんだい",
        ],
    },
    Counter {
        id: "kai", written: "回", sound: "かい", title: "Times", about: "how often something happens",
        one: "# time", many: "# times", ask: "how many times?",
        readings: &[
            "いっかい", "にかい", "さんかい", "よんかい", "ごかい", "ろっかい", "ななかい|しちかい", "はっかい|はちかい", "きゅうかい",
            "じゅっかい|じっかい", "なんかい",
        ],
    },
    Counter {
        id: "floor", written: "階", sound: "かい", title: "Floors", about: "floors of a building; the 1st is at street level",
        one: "the #th floor", many: "the #th floor", ask: "what floor?",
        readings: &[
            "いっかい", "にかい", "さんがい|さんかい", "よんかい", "ごかい", "ろっかい", "ななかい|しちかい", "はっかい|はちかい", "きゅうかい",
            "じゅっかい|じっかい", "なんがい|なんかい",
        ],
    },
    Counter {
        id: "tou", written: "頭", sound: "とう", title: "Large animals", about: "cows, horses, elephants",
        one: "# large animal", many: "# large animals", ask: "how many large animals?",
        readings: &[
            "いっとう", "にとう", "さんとう", "よんとう", "ごとう", "ろくとう", "ななとう|しちとう", "はっとう|はちとう", "きゅうとう", "じゅっとう|じっとう", "なんとう",
        ],
    },
    Counter {
        id: "wa", written: "羽", sound: "わ", title: "Birds", about: "birds, and rabbits",
        one: "# bird", many: "# birds", ask: "how many birds?",
        readings: &[
            "いちわ", "にわ", "さんわ|さんば", "よんわ|よんば", "ごわ", "ろくわ|ろっぱ", "ななわ|しちわ", "はちわ|はっぱ", "きゅうわ", "じゅうわ|じゅっぱ|じっぱ", "なんわ|なんば",
        ],
    },
    Counter {
        id: "chaku", written: "着", sound: "ちゃく", title: "Clothes", about: "suits, coats, dresses, kimono",
        one: "# outfit", many: "# outfits", ask: "how many outfits?",
        readings: &[
            "いっちゃく", "にちゃく", "さんちゃく", "よんちゃく", "ごちゃく", "ろくちゃく", "ななちゃく|しちちゃく", "はっちゃく|はちちゃく", "きゅうちゃく", "じゅっちゃく|じっちゃく", "なんちゃく",
        ],
    },
    Counter {
        id: "soku", written: "足", sound: "そく", title: "Pairs of shoes", about: "shoes and socks, by the pair",
        one: "# pair", many: "# pairs", ask: "how many pairs?",
        readings: &[
            "いっそく", "にそく", "さんぞく|さんそく", "よんそく", "ごそく", "ろくそく", "ななそく|しちそく", "はっそく|はちそく", "きゅうそく", "じゅっそく|じっそく", "なんぞく|なんそく",
        ],
    },
    Counter {
        id: "ken", written: "軒", sound: "けん", title: "Houses and shops", about: "houses, shops, restaurants",
        one: "# building", many: "# buildings", ask: "how many buildings?",
        readings: &[
            "いっけん", "にけん", "さんげん|さんけん", "よんけん", "ごけん", "ろっけん", "ななけん|しちけん", "はっけん|はちけん", "きゅうけん", "じゅっけん|じっけん", "なんげん|なんけん",
        ],
    },
];

const MONTHS: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub fn counter(id: &str) -> Option<&'static Counter> {
    COUNTERS.iter().find(|c| c.id == id)
}

/// Ids of everything to practise: both sets of numbers, then each counter.
pub fn set_ids() -> impl Iterator<Item = &'static str> {
    [TO_100, BIG].into_iter().chain(COUNTERS.iter().map(|c| c.id))
}

pub fn set_title(id: &str) -> Option<&'static str> {
    match id {
        TO_100 => Some("Numbers to 100"),
        BIG => Some("Big numbers"),
        _ => counter(id).map(|c| c.title),
    }
}

/// A number, plain or with a counter, to be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    /// One of [`set_ids`].
    pub set: &'static str,
    /// [`HOW_MANY`] for 何.
    pub n: u32,
}

impl Counter {
    /// The numbers it's taught with, then [`HOW_MANY`]; age adds 20.
    pub fn items(&self) -> Vec<Item> {
        let last = self.readings.len() as u32 - 1;
        let twenty = (self.id == "sai").then_some(20);
        (1..=last).chain(twenty).chain([HOW_MANY]).map(|n| Item { set: self.id, n }).collect()
    }

    /// Right readings, the usual one first.
    fn readings(&self, n: u32) -> Vec<String> {
        let last = self.readings.len() - 1;
        let text = match n {
            HOW_MANY => self.readings[last],
            20 if self.id == "sai" => "はたち|にじゅっさい|にじっさい",
            n if n as usize <= last => self.readings[n as usize - 1],
            _ => return Vec::new(),
        };
        text.split('|').map(str::to_owned).collect()
    }
}

impl Item {
    fn counter(self) -> Option<&'static Counter> {
        counter(self.set)
    }

    /// `三本`, or `3,600` for a plain number.
    pub fn written(self) -> String {
        match self.counter() {
            None => grouped(self.n),
            Some(c) if self.n == HOW_MANY => format!("{}{}", if c.id == "tsu" { "幾" } else { "何" }, c.written),
            Some(c) if c.id == "tsu" && self.n == 10 => "十".into(),
            Some(c) => format!("{}{}", in_kanji(self.n), c.written),
        }
    }

    /// In English; for a plain number, how it's written in kanji.
    pub fn meaning(self) -> String {
        let Some(c) = self.counter() else { return in_kanji(self.n) };
        if self.n == HOW_MANY {
            return c.ask.into();
        }
        if c.id == "gatsu" {
            return MONTHS[self.n as usize - 1].into();
        }
        let text = if self.n == 1 { c.one } else { c.many };
        text.replace("#th", &ordinal(self.n)).replace('#', &self.n.to_string())
    }

    /// Whether this is a number with no counter.
    pub fn is_plain(self) -> bool {
        self.counter().is_none()
    }

    /// Right readings in hiragana, the usual one first.
    pub fn readings(self) -> Vec<String> {
        match self.counter() {
            Some(c) => c.readings(self.n),
            None => number_readings(self.n),
        }
    }

    /// Whether the reading isn't just the number's and the counter's put
    /// together, so it has to be learned: さんぼん, ひとり, よじ.
    pub fn is_irregular(self) -> bool {
        let Some(c) = self.counter() else { return false };
        let number = if self.n == HOW_MANY { "なん".to_owned() } else { number_readings(self.n)[0].clone() };
        self.readings()[0] != number + c.sound
    }

    /// Whether `typed` (kana or romaji) is a right reading. `None` if it
    /// isn't a reading at all, such as the kanji.
    pub fn check(self, typed: &str) -> Option<bool> {
        let typed = typed.trim();
        if typed.is_empty() || typed.chars().any(|c| c.is_numeric() || crate::kanji::is_kanji(c)) {
            return None;
        }
        let key = quiz::typed_key(typed)?;
        Some(self.readings().iter().any(|r| quiz::kana_key(r) == key))
    }

    /// What its answers are kept under in the history (see
    /// [`crate::history::number_event_id`]). Plain numbers share one key for
    /// each set, as the same one rarely comes up twice.
    pub fn key(self) -> String {
        if self.is_plain() { self.set.to_owned() } else { format!("{}:{}", self.set, self.n) }
    }

    /// What to read aloud: the usual reading, so a voice can't choose
    /// another. Katakana is never read as a particle.
    pub fn spoken(self) -> String {
        crate::listening::to_katakana(&self.readings()[0])
    }
}

/// The set and, for a counter, the item an answer was about.
fn parse_key(key: &str) -> Option<(&'static str, Option<Item>)> {
    let (set, n) = key.split_once(':').map_or((key, None), |(s, n)| (s, Some(n)));
    let set = set_ids().find(|id| *id == set)?;
    match (counter(set), n) {
        (None, None) => Some((set, None)),
        (Some(c), Some(n)) => {
            let n: u32 = n.parse().ok()?;
            c.items().into_iter().find(|i| i.n == n).map(|i| (set, Some(i)))
        }
        _ => None,
    }
}

/// Something to read about an answer's key (Phase 43): that counter item,
/// or a number from that set.
pub fn about(key: &str, scores: &Scores, rand_below: impl FnMut(usize) -> usize) -> Option<Item> {
    match parse_key(key)? {
        (_, Some(item)) => Some(item),
        (set, None) => question(Some(set), scores, None, rand_below),
    }
}

/// A name for what an answer was about: `三本 (さんぼん)`. `None` if this
/// version doesn't know it.
pub fn key_label(key: &str) -> Option<String> {
    if let Some(c) = crate::counting::picked(key) {
        return Some(format!("〜{} ({})", c.written, c.title.to_lowercase()));
    }
    let (set, item) = parse_key(key)?;
    match item {
        Some(i) => Some(format!("{} ({})", i.written(), i.readings()[0])),
        None => set_title(set).map(str::to_owned),
    }
}

/// Scores of everything answered so far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scores {
    /// By set id.
    pub sets: BTreeMap<&'static str, Score>,
    /// By [`Item::key`].
    items: BTreeMap<String, Score>,
}

/// `history` is oldest first.
pub fn scores(history: &[ReviewEvent]) -> Scores {
    Scores {
        sets: score::scores(history, |e| parse_key(e.number()?).map(|(set, _)| set)),
        items: score::scores(history, |e| e.number().map(str::to_owned)),
    }
}

/// What to ask next, from one set or (`None`) any of them. Sets and items
/// not tried or missed lately come up more often; `last` isn't repeated.
/// `rand_below(n)` must return a number in `0..n`.
pub fn question(set: Option<&str>, scores: &Scores, last: Option<Item>, mut rand_below: impl FnMut(usize) -> usize) -> Option<Item> {
    let mut pick = |weights: &[usize]| score::pick_weighted(weights, rand_below(weights.iter().sum::<usize>().max(1)));
    let sets: Vec<_> = set_ids().filter(|id| set.is_none_or(|s| s == *id)).collect();
    let weights: Vec<_> = sets.iter().map(|s| scores.sets.get(s).copied().unwrap_or_default().weight()).collect();
    let set = sets[pick(&weights)?];
    if let Some(c) = counter(set) {
        let items: Vec<_> = c.items().into_iter().filter(|i| Some(*i) != last).collect();
        let weights: Vec<_> = items.iter().map(|i| scores.items.get(&i.key()).copied().unwrap_or_default().weight()).collect();
        return pick(&weights).map(|i| items[i]);
    }
    let (n, top) = if set == TO_100 {
        (1 + rand_below(100) as u32, 100)
    } else {
        // As many hundreds as thousands and ten thousands, half of them round.
        let unit = [100, 1_000, 10_000][rand_below(3)];
        let n = unit + rand_below(9 * unit as usize) as u32;
        (if rand_below(2) == 0 { n - n % (unit / 10) } else { n }, MAX)
    };
    let n = match last {
        Some(l) if l == (Item { set, n }) => if n < top { n + 1 } else { n - 1 },
        _ => n,
    };
    Some(Item { set, n })
}

/// Plain numbers that show how the others are built.
pub fn samples(set: &str) -> Vec<Item> {
    let (set, ns): (&'static str, &[u32]) = match set {
        TO_100 => (TO_100, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 14, 20, 35, 47, 99]),
        BIG => (BIG, &[100, 200, 300, 600, 800, 1_000, 1_500, 3_000, 3_600, 8_000, 10_000, 12_000, 45_000, 99_999]),
        _ => return Vec::new(),
    };
    ns.iter().map(|&n| Item { set, n }).collect()
}

/// `3,600`
fn grouped(n: u32) -> String {
    if n < 1_000 { n.to_string() } else { format!("{},{:03}", n / 1_000, n % 1_000) }
}

fn ordinal(n: u32) -> String {
    let end = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{end}")
}

/// `三千六百`, for 1 to 99,999.
fn in_kanji(n: u32) -> String {
    const DIGITS: [&str; 10] = ["", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    debug_assert!((1..=MAX).contains(&n));
    let mut out = String::new();
    for (unit, name) in [(10_000, "万"), (1_000, "千"), (100, "百"), (10, "十"), (1, "")] {
        let d = (n / unit % 10) as usize;
        if d == 0 {
            continue;
        }
        // 一万 and 一万一千, but 千, 百 and 十 alone.
        if d > 1 || matches!(unit, 10_000 | 1) || (unit == 1_000 && n > 10_000) {
            out.push_str(DIGITS[d]);
        }
        out.push_str(name);
    }
    out
}

/// Right readings of a number from 1 to 99,999, the usual one first.
fn number_readings(n: u32) -> Vec<String> {
    const ONES: [&[&str]; 10] =
        [&[""], &["いち"], &["に"], &["さん"], &["よん", "し"], &["ご"], &["ろく"], &["なな", "しち"], &["はち"], &["きゅう", "く"]];
    const HUNDREDS: [&[&str]; 10] = [
        &[""], &["ひゃく"], &["にひゃく"], &["さんびゃく"], &["よんひゃく"], &["ごひゃく"], &["ろっぴゃく"], &["ななひゃく", "しちひゃく"],
        &["はっぴゃく"], &["きゅうひゃく"],
    ];
    const THOUSANDS: [&[&str]; 10] = [
        &[""], &["せん", "いっせん"], &["にせん"], &["さんぜん"], &["よんせん"], &["ごせん"], &["ろくせん"], &["ななせん", "しちせん"],
        &["はっせん"], &["きゅうせん"],
    ];
    debug_assert!((1..=MAX).contains(&n));
    let digit = |unit: u32| (n / unit % 10) as usize;
    let own = |list: &[&str]| -> Vec<String> { list.iter().map(|s| (*s).to_owned()).collect() };
    let with = |d: usize, unit: &str| -> Vec<String> {
        if d == 0 { vec![String::new()] } else { ONES[d].iter().map(|r| format!("{r}{unit}")).collect() }
    };
    let thousands = match digit(1_000) {
        // せん alone, but いちまんいっせん.
        1 if n > 10_000 => own(&["いっせん", "せん"]),
        d => own(THOUSANDS[d]),
    };
    let tens = if digit(10) == 1 { own(&["じゅう"]) } else { with(digit(10), "じゅう") };
    let parts = [with(digit(10_000), "まん"), thousands, own(HUNDREDS[digit(100)]), tens, with(digit(1), "")];
    parts.iter().fold(vec![String::new()], |so_far, part| {
        so_far.iter().flat_map(|s| part.iter().map(move |p| format!("{s}{p}"))).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::number_event_id;
    use crate::quiz::QuizMode;
    use crate::romaji::to_romaji;

    fn item(set: &'static str, n: u32) -> Item {
        Item { set, n }
    }

    fn read(n: u32) -> String {
        number_readings(n)[0].clone()
    }

    #[test]
    fn reads_numbers() {
        for (n, kana) in [
            (4, "よん"), (10, "じゅう"), (14, "じゅうよん"), (20, "にじゅう"), (47, "よんじゅうなな"), (99, "きゅうじゅうきゅう"), (100, "ひゃく"),
            (105, "ひゃくご"), (300, "さんびゃく"), (600, "ろっぴゃく"), (888, "はっぴゃくはちじゅうはち"), (1_000, "せん"),
            (1_111, "せんひゃくじゅういち"), (3_600, "さんぜんろっぴゃく"), (8_000, "はっせん"), (10_000, "いちまん"), (11_000, "いちまんいっせん"),
            (45_001, "よんまんごせんいち"),
        ] {
            assert_eq!(read(n), kana, "{n}");
        }
        assert_eq!(number_readings(7), ["なな", "しち"]);
        assert!(number_readings(1_000).contains(&"いっせん".to_owned()));
    }

    #[test]
    fn writes_numbers() {
        for (n, kanji) in [(10, "十"), (21, "二十一"), (110, "百十"), (1_000, "千"), (3_605, "三千六百五"), (10_000, "一万"), (11_100, "一万一千百")] {
            assert_eq!(in_kanji(n), kanji);
        }
        assert_eq!([999, 3_005, 45_000].map(grouped).join(" "), "999 3,005 45,000");
        assert_eq!([1, 2, 3, 4, 11, 12, 13, 21, 22, 23, 31].map(ordinal).join(" "), "1st 2nd 3rd 4th 11th 12th 13th 21st 22nd 23rd 31st");
    }

    #[test]
    fn counters_are_complete() {
        let mut ids: Vec<_> = set_ids().collect();
        assert!(ids.iter().all(|id| !id.contains(':') && set_title(id).is_some()));
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), COUNTERS.len() + 2);
        for c in COUNTERS {
            let want = match c.id {
                "ji" | "gatsu" => 12,
                "nichi" => 31,
                _ => 10,
            };
            assert_eq!(c.readings.len(), want + 1, "{}", c.id);
            for i in c.items() {
                assert!(!i.meaning().is_empty() && !i.meaning().contains('#'), "{i:?}");
                for r in i.readings() {
                    assert!(r.chars().all(|c| matches!(c, 'ぁ'..='ゖ')), "{r}");
                }
            }
        }
    }

    /// Sound changes follow the number and the counter's first sound, so a
    /// slip in one table shows up against the others.
    #[test]
    fn sound_changes_agree() {
        for c in COUNTERS.iter().filter(|c| !matches!(c.id, "tsu" | "nin" | "ji" | "nichi" | "gatsu" | "nen")) {
            let first = c.sound.chars().next().unwrap();
            let rest = &c.sound[first.len_utf8()..];
            let (p, b) = match first {
                'は' => ('ぱ', 'ば'),
                'ひ' => ('ぴ', 'び'),
                'ふ' => ('ぷ', 'ぷ'),
                'ほ' => ('ぽ', 'ぼ'),
                // さんぞく and さんげん, but いっそく and いっけん.
                'そ' => ('そ', 'ぞ'),
                'け' => ('け', 'げ'),
                c => (c, c),
            };
            let h = p != first;
            let doubles = h || "かこけさしそちと".contains(first);
            for i in c.items().into_iter().filter(|i| i.n <= 10) {
                let (start, change) = match i.n {
                    1 if doubles => ("いっ", p),
                    6 if h || "かこけ".contains(first) => ("ろっ", p),
                    8 if doubles && c.id != "kagetsu" => ("はっ", p),
                    10 if doubles => ("じゅっ", p),
                    3 if c.id == "floor" => ("さん", 'が'),
                    HOW_MANY if c.id == "floor" => ("なん", 'が'),
                    3 => ("さん", b),
                    HOW_MANY => ("なん", b),
                    4 if c.id == "fun" => ("よん", 'ぷ'),
                    _ => ("", first),
                };
                let start = if start.is_empty() { read(i.n) } else { start.to_owned() };
                assert_eq!(i.readings()[0], format!("{start}{change}{rest}"), "{i:?}");
            }
        }
    }

    #[test]
    fn marks_what_must_be_learned() {
        for i in [item("hon", 3), item("nin", 1), item("ji", 4), item("nichi", 8), item("nichi", 19), item("sai", 20), item("floor", HOW_MANY)] {
            assert!(i.is_irregular(), "{i:?}");
        }
        for i in [item("hon", 2), item("mai", 3), item("nin", 5), item("nichi", 11), item("kai", HOW_MANY), item(BIG, 300)] {
            assert!(!i.is_irregular(), "{i:?}");
        }
    }

    #[test]
    fn describes_items() {
        let said = |i: Item| (i.written(), i.meaning());
        assert_eq!(said(item("hon", 3)), ("三本".into(), "3 long things".into()));
        assert_eq!(said(item("hon", 1)), ("一本".into(), "1 long thing".into()));
        assert_eq!(said(item("nichi", 23)), ("二十三日".into(), "the 23rd of the month".into()));
        assert_eq!(said(item("gatsu", 9)), ("九月".into(), "September".into()));
        assert_eq!(said(item("tsu", 10)), ("十".into(), "10 things".into()));
        assert_eq!(said(item("tsu", HOW_MANY)), ("幾つ".into(), "how many things?".into()));
        assert_eq!(said(item("floor", HOW_MANY)), ("何階".into(), "what floor?".into()));
        assert_eq!(said(item(BIG, 3_600)), ("3,600".into(), "三千六百".into()));
        assert_eq!(item("hai", 2).spoken(), "ニハイ");
    }

    #[test]
    fn checks_answers() {
        let sanbon = item("hon", 3);
        for right in ["さんぼん", "サンボン", "sanbon", " San Bon "] {
            assert_eq!(sanbon.check(right), Some(true), "{right}");
        }
        assert_eq!(sanbon.check("さんほん"), Some(false));
        for unreadable in ["", "三本", "3本", "3", "xyz"] {
            assert_eq!(sanbon.check(unreadable), None, "{unreadable}");
        }
        assert_eq!(item("hon", 10).check("jippon"), Some(true));
        assert_eq!(item("nichi", 1).check("ichinichi"), Some(false), "that is a length of time");
        assert_eq!(item(BIG, 1_000).check("issen"), Some(true));
        for (i, romaji) in
            [(item("nen", 3), "sannen"), (item("nin", HOW_MANY), "nannin"), (item("nichi", HOW_MANY), "nannichi"), (item("nen", 1), "ichinen")]
        {
            assert_eq!(i.check(romaji), Some(true), "{romaji}");
        }
    }

    #[test]
    fn its_own_readings_are_right_in_romaji_too() {
        let all = COUNTERS.iter().flat_map(Counter::items).chain((1..=MAX).step_by(37).map(|n| item(BIG, n)));
        for i in all {
            for r in i.readings() {
                assert_eq!(i.check(&r), Some(true), "{r}");
                assert_eq!(i.check(&to_romaji(&r)), Some(true), "{} for {r}", to_romaji(&r));
            }
        }
    }

    fn ev(i: Item, correct: bool) -> ReviewEvent {
        ReviewEvent { at: 1, id: number_event_id(i), correct, mode: QuizMode::Choice }
    }

    #[test]
    fn scores_sets_and_asks_weak_ones_more() {
        let mut history: Vec<_> = (0..5).map(|_| ev(item("hon", 1), true)).collect();
        history.push(ev(item("hon", 3), false));
        history.push(ev(item(BIG, 345), true));
        history.push(ReviewEvent { id: "number:future:3".into(), ..ev(item("hon", 1), true) });
        history.push(ReviewEvent { id: "number:hon:99".into(), ..ev(item("hon", 1), true) });
        let s = scores(&history);
        assert_eq!(s.sets, [(BIG, Score { right: 1, total: 1 }), ("hon", Score { right: 4, total: 5 })].into());
        let mut asked = BTreeMap::new();
        let mut at = 0;
        for _ in 0..610 {
            let next = |n: usize| {
                at += 1;
                at % n
            };
            let i = question(Some("hon"), &s, None, next).unwrap();
            assert_eq!(i.set, "hon");
            *asked.entry(i.n).or_insert(0) += 1;
        }
        assert_eq!(asked.len(), 11, "every item comes up");
        assert!(asked[&3] > 3 * asked[&1], "{asked:?}");
    }

    #[test]
    fn questions_stay_in_range_and_never_repeat() {
        let mut seed = 7usize;
        let mut rand = move |n: usize| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345) % (1 << 31);
            (seed >> 8) % n
        };
        let mut seen = std::collections::BTreeSet::new();
        for set in [None, Some(TO_100), Some(BIG), Some("ji")] {
            let mut last = None;
            for _ in 0..3_000 {
                let i = question(set, &Scores::default(), last, &mut rand).unwrap();
                assert_ne!(Some(i), last);
                assert!(set.is_none_or(|s| s == i.set));
                match i.set {
                    TO_100 => assert!((1..=100).contains(&i.n)),
                    BIG => assert!((100..=MAX).contains(&i.n)),
                    _ => assert!(!i.readings().is_empty()),
                }
                seen.insert(i.set);
                last = Some(i);
            }
        }
        assert_eq!(seen.len(), COUNTERS.len() + 2);
        assert_eq!(question(Some("nope"), &Scores::default(), None, |_| 0), None);
    }

    #[test]
    fn labels_keys() {
        assert_eq!(key_label("hon:3").as_deref(), Some("三本 (さんぼん)"));
        assert_eq!(key_label(BIG).as_deref(), Some("Big numbers"));
        assert_eq!(key_label("hon:99"), None);
        assert_eq!(key_label("future:1"), None);
        assert_eq!(key_label("pick:hon").as_deref(), Some("〜本 (long things)"));
        assert_eq!(key_label("pick:tsu"), None, "not in that quiz");
    }
}
