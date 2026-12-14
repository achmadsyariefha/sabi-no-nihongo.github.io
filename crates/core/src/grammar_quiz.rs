//! Grammar quiz (Phase 29): fill the gap in a grammar point's example
//! sentence, four choices each.
//!
//! The gaps and wrong choices are written by hand: a particle picked at
//! random is often right too (今日が寒い), so each wrong choice here either
//! breaks the sentence or doesn't say what its English says.
//!
//! Answers are kept in the review history under `grammar:<id>`, like kanji
//! answers, and scores are worked out from there.

use std::collections::BTreeMap;

use crate::grammar::{self, Point};
use crate::history::ReviewEvent;

/// Answers per point that count toward its score.
pub const RECENT: u32 = 5;

/// An example with its answer in brackets, and three wrong choices.
type Gap = (&'static str, [&'static str; 3]);

/// Gaps for each point, in the order of its examples.
const GAPS: &[(&str, &[Gap])] = &[
    ("desu", &[("私は学生[です]。", ["ます", "します", "います"]), ("ここは静か[だ]。", ["い", "な", "する"])]),
    ("wa", &[("今日[は]寒いです。", ["を", "に", "で"]), ("魚[は]食べますが、肉は食べません。", ["に", "で", "へ"])]),
    ("ga", &[("誰[が]来ましたか。", ["は", "を", "に"]), ("私は犬[が]好きです。", ["を", "に", "で"])]),
    ("wo", &[("毎朝、コーヒー[を]飲みます。", ["に", "で", "へ"]), ("公園[を]歩きました。", ["が", "の", "や"])]),
    ("ni", &[("七時[に]起きます。", ["で", "を", "へ"]), ("友達[に]手紙を書きました。", ["を", "で", "や"])]),
    ("de", &[("図書館[で]勉強します。", ["に", "を", "へ"]), ("電車[で]行きましょう。", ["に", "を", "が"])]),
    ("to", &[("パン[と]卵を買いました。", ["を", "に", "が"]), ("母[と]話しました。", ["を", "で", "へ"])]),
    ("mo", &[("私[も]行きます。", ["は", "を", "に"]), ("何[も]食べませんでした。", ["が", "を", "で"])]),
    ("no", &[("これは妹[の]本です。", ["が", "な", "と"]), ("日本[の]夏は暑いです。", ["な", "が", "を"])]),
    (
        "aru-iru",
        &[("机の上に本が[あります]。", ["います", "します", "です"]), ("庭に猫が[います]。", ["あります", "します", "です"])],
    ),
    (
        "masu",
        &[("毎日、日本語を勉強[します]。", ["です", "ます", "あります"]), ("明日は働き[ません]。", ["ない", "ます", "ました"])],
    ),
    (
        "nai-form",
        &[("今日は学校に行[かない]。", ["きない", "くない", "こない"]), ("お金が[ない]。", ["あらない", "いない", "じゃない"])],
    ),
    ("te-form", &[("朝起き[て]、顔を洗います。", ["た", "る", "って"]), ("店に行[って]、牛乳を買った。", ["いて", "んで", "して"])]),
    ("ta-form", &[("昨日、映画を見[た]。", ["る", "ない", "て"]), ("もう薬を飲[んだ]。", ["った", "いだ", "みた"])]),
    (
        "te-kudasai",
        &[
            ("ゆっくり話し[てください]。", ["ください", "たください", "るください"]),
            ("ここで写真を撮ら[ないでください]。", ["なくてください", "ないください", "てください"]),
        ],
    ),
    (
        "te-iru",
        &[
            ("弟は寝[ています]。", ["てあります", "たいます", "るいます"]),
            ("東京に住[んでいます]。", ["っています", "いています", "んであります"]),
        ],
    ),
    (
        "i-adjectives",
        &[
            ("この映画は面白[かったです]。", ["いでした", "だったです", "くでした"]),
            ("今日はあまり暑[くない]。", ["いない", "じゃない", "かない"]),
        ],
    ),
    (
        "na-adjectives",
        &[("きれい[な]花ですね。", ["の", "い", "だ"]), ("昔、ここは有名[だった]。", ["かった", "くなかった", "いだった"])],
    ),
    (
        "tai",
        &[
            ("日本に行き[たいです]。", ["ほしいです", "たがるです", "たます"]),
            ("何も食べ[たくない]。", ["たいない", "たくありない", "たじゃない"]),
        ],
    ),
    (
        "kara",
        &[("雨[だから]、家にいます。", ["から", "くから", "なから"]), ("忙しい[から]、行けません。", ["だから", "まで", "より"])],
    ),
    (
        "mashou",
        &[("一緒に帰り[ましょう]。", ["ください", "ます", "ました"]), ("窓を開け[ましょうか]。", ["ましたか", "ますよ", "てください"])],
    ),
    (
        "te-mo-ii",
        &[
            ("ここに座っ[てもいいですか]。", ["たもいいですか", "てはいいですか", "てがいいですか"]),
            ("ここで泳い[ではいけません]。", ["でもいいです", "てはいけません", "だはいけません"]),
        ],
    ),
    (
        "hou-ga-ii",
        &[
            ("早く寝[たほうがいい]ですよ。", ["てほうがいい", "のほうがいい", "ますほうがいい"]),
            ("無理をし[ないほうがいい]。", ["ないでほうがいい", "なくてほうがいい", "たほうがいい"]),
        ],
    ),
    (
        "nakereba-naranai",
        &[
            ("薬を飲ま[なければなりません]。", ["ないければなりません", "なければいいです", "なくてもいいです"]),
            ("明日は早く起き[なければならない]。", ["てはならない", "ないばならない", "ればならない"]),
        ],
    ),
    (
        "potential",
        &[
            ("漢字が読[めますか]。", ["みますか", "むますか", "みられますか"]),
            ("辛い物は食べ[られない]。", ["らない", "りない", "けない"]),
        ],
    ),
    (
        "tara",
        &[("安[かったら]、買います。", ["いたら", "くたら", "だったら"]), ("駅に着い[たら]、電話してください。", ["だら", "れば", "るなら"])],
    ),
    (
        "to-omou",
        &[
            ("明日は晴れる[と思います]。", ["を思います", "が思います", "に思います"]),
            ("彼は先生[だと思う]。", ["と思う", "なと思う", "をと思う"]),
        ],
    ),
    (
        "tsumori",
        &[
            ("来年、留学する[つもりです]。", ["のつもりです", "つもります", "つもるです"]),
            ("もう会わ[ないつもりだ]。", ["なくつもりだ", "ないのつもりだ", "ずつもりだ"]),
        ],
    ),
    (
        "nagara",
        &[
            ("音楽を聞[きながら]勉強する。", ["くながら", "いてながら", "いたながら"]),
            ("歩[きながら]話しましょう。", ["くながら", "けながら", "いてながら"]),
        ],
    ),
    (
        "te-miru",
        &[
            ("この服を着[てみて]もいいですか。", ["たみて", "るみて", "てみって"]),
            ("一度食べ[てみて]ください。", ["みて", "たみて", "てみで"]),
        ],
    ),
];

/// One question: a sentence with a gap and what might fill it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub point: &'static Point,
    /// Which of the point's examples it is.
    pub example: usize,
    /// The sentence around the gap.
    pub before: &'static str,
    pub after: &'static str,
    pub options: Vec<&'static str>,
    pub answer: usize,
}

/// A point's score: how many of its last [`RECENT`] answers were right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub right: u32,
    pub total: u32,
}

impl Score {
    /// Worth reading again: under 80% right.
    pub fn is_weak(self) -> bool {
        self.right * 5 < self.total * 4
    }
}

/// The score of every point answered so far, by id. `history` is oldest
/// first.
pub fn scores(history: &[ReviewEvent]) -> BTreeMap<&'static str, Score> {
    let mut out: BTreeMap<&'static str, Score> = BTreeMap::new();
    for e in history.iter().rev() {
        let Some(p) = e.grammar() else { continue };
        let s = out.entry(p.id).or_default();
        if s.total < RECENT {
            s.total += 1;
            s.right += u32::from(e.correct);
        }
    }
    out
}

/// How many points are weak, going well, and not tried yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub weak: usize,
    pub good: usize,
    pub untried: usize,
}

pub fn tally(scores: &BTreeMap<&'static str, Score>) -> Tally {
    let weak = scores.values().filter(|s| s.is_weak()).count();
    Tally { weak, good: scores.len() - weak, untried: grammar::POINTS.len() - scores.len() }
}

fn build(point: &'static Point, example: usize, gap: &Gap, rand_below: &mut impl FnMut(usize) -> usize) -> Option<Question> {
    let (before, rest) = gap.0.split_once('[')?;
    let (right, after) = rest.split_once(']')?;
    let mut options = gap.1.to_vec();
    let answer = rand_below(options.len() + 1);
    for i in (1..options.len()).rev() {
        options.swap(i, rand_below(i + 1));
    }
    options.insert(answer, right);
    Some(Question { point, example, before, after, options, answer })
}

/// The next question. Points you haven't answered, or got wrong lately, come
/// up more often; never the point `last` again. `rand_below(n)` must return
/// a number in `0..n`.
pub fn question(
    scores: &BTreeMap<&'static str, Score>,
    last: Option<&str>,
    mut rand_below: impl FnMut(usize) -> usize,
) -> Option<Question> {
    // 1 for five right of five, up to 6 for none.
    let weight = |id: &str| (RECENT + 1 - scores.get(id).map_or(0, |s| s.right)) as usize;
    let pool: Vec<_> = GAPS.iter().filter(|(id, _)| Some(*id) != last).collect();
    let mut at = rand_below(pool.iter().map(|(id, _)| weight(id)).sum());
    let (id, gaps) = pool.into_iter().find(|(id, _)| {
        let w = weight(id);
        let here = at < w;
        at = at.saturating_sub(w);
        here
    })?;
    let example = rand_below(gaps.len());
    build(grammar::point(id)?, example, &gaps[example], &mut rand_below)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grammar::POINTS;
    use crate::history::grammar_event_id;
    use crate::quiz::QuizMode;

    fn ev(at: i64, id: &str, correct: bool) -> ReviewEvent {
        ReviewEvent { at, id: id.into(), correct, mode: QuizMode::Choice }
    }

    #[test]
    fn every_example_has_a_gap() {
        assert_eq!(GAPS.iter().map(|g| g.0).collect::<Vec<_>>(), POINTS.iter().map(|p| p.id).collect::<Vec<_>>());
        for ((id, gaps), p) in GAPS.iter().zip(POINTS) {
            assert_eq!(gaps.len(), p.examples.len(), "{id}");
            for (i, (gap, ex)) in gaps.iter().zip(p.examples).enumerate() {
                let q = build(p, i, gap, &mut |_| 0).unwrap();
                let right = q.options[q.answer];
                assert_eq!(format!("{}{right}{}", q.before, q.after), ex.japanese);
                assert!(!right.is_empty() && q.options.len() == 4, "{}", gap.0);
                let mut unique = q.options.clone();
                unique.sort();
                unique.dedup();
                assert_eq!(unique.len(), 4, "{}", gap.0);
            }
        }
    }

    #[test]
    fn shuffles_but_keeps_the_answer() {
        let gap = &GAPS[0].1[0];
        for n in 0..4 {
            let q = build(&POINTS[0], 0, gap, &mut |k| n % k).unwrap();
            assert_eq!(q.options[q.answer], "です");
            assert_eq!((q.before, q.after), ("私は学生", "。"));
        }
    }

    #[test]
    fn scores_use_the_last_answers() {
        let wa = grammar_event_id("wa");
        let mut h: Vec<_> = (0..4).map(|i| ev(i, &wa, false)).collect();
        h.extend((4..8).map(|i| ev(i, &wa, true)));
        h.push(ev(9, "some-word", false));
        h.push(ev(10, "grammar:from-the-future", false));
        h.push(ev(11, &grammar_event_id("ga"), true));
        let s = scores(&h);
        assert_eq!(s.len(), 2);
        assert_eq!(s["wa"], Score { right: 4, total: 5 });
        assert!(!s["wa"].is_weak());
        assert_eq!(tally(&s), Tally { weak: 0, good: 2, untried: POINTS.len() - 2 });
        let worse = scores(&[ev(0, &wa, false)]);
        assert_eq!(tally(&worse), Tally { weak: 1, good: 0, untried: POINTS.len() - 1 });
        assert!(Score { right: 3, total: 5 }.is_weak());
        assert!(Score { right: 0, total: 1 }.is_weak());
        assert!(!Score::default().is_weak());
    }

    #[test]
    fn asks_weak_points_more() {
        let total = std::cell::Cell::new(0);
        let pick = |s: &BTreeMap<&'static str, Score>, at: usize, last| {
            let mut first = true;
            question(s, last, |n| {
                if std::mem::take(&mut first) {
                    total.set(n);
                    return at;
                }
                0
            })
            .unwrap()
            .point
            .id
        };
        let mut s = BTreeMap::new();
        assert_eq!(pick(&s, 5, None), "desu");
        assert_eq!(total.get(), 6 * POINTS.len());
        assert_eq!(pick(&s, 6, None), "wa");
        assert_eq!(pick(&s, 0, Some("desu")), "wa");
        s.insert("desu", Score { right: 5, total: 5 });
        assert_eq!(pick(&s, 0, None), "desu");
        assert_eq!(pick(&s, 1, None), "wa");
        assert_eq!(pick(&s, 6 * POINTS.len() - 6, None), "te-miru", "the last one can come up");
    }
}
