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
use crate::score;
pub use crate::score::Score;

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
    (
        "passive",
        &[
            ("先生に褒[められました]。", ["めました", "めさせました", "まれました"]),
            ("弟にケーキを食べ[られた]。", ["た", "させた", "まれた"]),
        ],
    ),
    (
        "causative",
        &[
            ("母は子供に野菜を食べ[させます]。", ["ます", "られます", "せます"]),
            ("私に払[わせてください]。", ["ってください", "われてください", "いてください"]),
        ],
    ),
    (
        "volitional",
        &[
            ("もう遅いから、帰[ろう]。", ["よう", "おう", "りよう"]),
            ("来年、日本へ行[こう]と思っています。", ["よう", "きよう", "かよう"]),
        ],
    ),
    (
        "ba",
        &[
            ("薬を飲[めば]、治ります。", ["みば", "まば", "むば"]),
            ("天気がよ[ければ]、散歩しましょう。", ["くば", "かれば", "いければ"]),
        ],
    ),
    (
        "to-if",
        &[
            ("春になる[と]、桜が咲きます。", ["に", "を", "で"]),
            ("このボタンを押[すと]、ドアが開きます。", ["しと", "したと", "すに"]),
        ],
    ),
    (
        "nara",
        &[
            ("京都に行く[なら]、秋がいいですよ。", ["たら", "だら", "ながら"]),
            ("寿司[なら]、あの店がおいしいです。", ["たら", "れば", "ながら"]),
        ],
    ),
    (
        "te-shimau",
        &[
            ("宿題を全部やっ[てしまいました]。", ["でしまいました", "たしまいました", "てしめました"]),
            ("財布を忘れ[てしまった]。", ["しまった", "でしまった", "たしまった"]),
        ],
    ),
    (
        "te-oku",
        &[
            ("パーティーの前に、飲み物を買っ[ておきます]。", ["でおきます", "たおきます", "ておいます"]),
            ("窓を開け[ておいて]ください。", ["てあって", "ておきて", "でおいて"]),
        ],
    ),
    (
        "te-aru",
        &[
            ("壁に絵がかけ[てあります]。", ["ています", "たあります", "であります"]),
            ("名前が書い[てある]。", ["ている", "たある", "である"]),
        ],
    ),
    (
        "te-kuru",
        &[
            ("ちょっと飲み物を買っ[てきます]。", ["できます", "たきます", "てくます"]),
            ("寒くなっ[てきました]ね。", ["できました", "たきました", "てくました"]),
        ],
    ),
    (
        "te-ageru",
        &[
            ("妹に本を読ん[であげました]。", ["てあげました", "だあげました", "でくれました"]),
            ("友達に写真を送っ[てあげた]。", ["であげた", "たあげた", "てくれた"]),
        ],
    ),
    (
        "te-kureru",
        &[
            ("友達が手伝っ[てくれました]。", ["てあげました", "てもらいました", "たくれました"]),
            ("窓を閉め[てくれませんか]。", ["てあげませんか", "てもらいませんか", "でくれませんか"]),
        ],
    ),
    (
        "te-morau",
        &[
            ("先生に作文を直し[てもらいました]。", ["てくれました", "てあげました", "でもらいました"]),
            ("兄に駅まで送っ[てもらった]。", ["てくれた", "でもらった", "たもらった"]),
        ],
    ),
    (
        "sou-looks",
        &[
            ("このケーキはおいし[そうです]。", ["いそうです", "くそうです", "なそうです"]),
            ("雨が降[りそうだ]。", ["るそうだ", "らそうだ", "れそうだ"]),
        ],
    ),
    (
        "sou-hearsay",
        &[
            ("明日は雨[だそうです]。", ["そうです", "なそうです", "のそうです"]),
            ("彼は来月結婚する[そうだ]。", ["だそうだ", "のそうだ", "なそうだ"]),
        ],
    ),
    (
        "you-da",
        &[
            ("誰もいない[ようです]。", ["のようです", "なようです", "だようです"]),
            ("まるで夢[のようだ]。", ["ようだ", "なようだ", "だようだ"]),
        ],
    ),
    (
        "hazu",
        &[
            ("彼はもう着いた[はずです]。", ["のはずです", "なはずです", "だはずです"]),
            ("今日、店は休み[のはずだ]。", ["はずだ", "だはずだ", "いはずだ"]),
        ],
    ),
    (
        "kamoshirenai",
        &[
            ("明日は雪[かもしれません]。", ["だかもしれません", "なかもしれません", "かもしりません"]),
            ("道を間違えた[かもしれない]。", ["だかもしれない", "かもしらない", "かしれない"]),
        ],
    ),
    (
        "deshou",
        &[
            ("明日は晴れる[でしょう]。", ["ましょう", "だでしょう", "のしょう"]),
            ("彼は来ない[だろう]。", ["だだろう", "なだろう", "だよう"]),
        ],
    ),
    (
        "node",
        &[
            ("熱がある[ので]、休みます。", ["のに", "なので", "だので"]),
            ("日曜日[なので]、銀行は閉まっています。", ["ので", "だので", "のので"]),
        ],
    ),
    (
        "noni",
        &[
            ("薬を飲んだ[のに]、治りません。", ["ので", "なのに", "だのに"]),
            ("冬[なのに]、暖かい。", ["のに", "なので", "のなのに"]),
        ],
    ),
    (
        "temo",
        &[
            ("雨が降っ[ても]、行きます。", ["たら", "でも", "たも"]),
            ("高[くても]、買いたい。", ["いでも", "ても", "かっても"]),
        ],
    ),
    (
        "you-ni-naru",
        &[
            ("日本語が話せる[ようになりました]。", ["になりました", "くなりました", "ようなりました"]),
            ("毎朝走る[ようになった]。", ["になった", "くなった", "ことなった"]),
        ],
    ),
    (
        "koto-ga-aru",
        &[
            ("富士山に登っ[たことがあります]。", ["てことがあります", "たことをあります", "たものがあります"]),
            ("寿司を食べ[たことがない]。", ["てことがない", "たことをない", "たことがいない"]),
        ],
    ),
    (
        "koto-ni-suru",
        &[
            ("毎日運動する[ことにしました]。", ["ことがしました", "のにしました", "ようしました"]),
            ("お酒を飲まない[ことにした]。", ["ことがした", "のにした", "ことへした"]),
        ],
    ),
    (
        "tame-ni",
        &[
            ("家を買う[ために]、貯金しています。", ["のために", "なために", "だために"]),
            ("健康[のために]、毎日歩きます。", ["ために", "だために", "でために"]),
        ],
    ),
    (
        "sugiru",
        &[
            ("昨日、食べ[すぎました]。", ["てすぎました", "るすぎました", "たすぎました"]),
            ("この靴は大き[すぎる]。", ["いすぎる", "くすぎる", "なすぎる"]),
        ],
    ),
    (
        "yasui-nikui",
        &[
            ("この本は読[みやすい]です。", ["むやすい", "めやすい", "んでやすい"]),
            ("この漢字は覚え[にくい]。", ["やすい", "るにくい", "てにくい"]),
        ],
    ),
    (
        "tari",
        &[
            ("週末は本を読んだり、映画を見[たりします]。", ["てします", "たします", "るします"]),
            ("子供が泣い[たり]笑ったりしている。", ["だり", "てり", "るり"]),
        ],
    ),
    (
        "shi",
        &[
            ("この店は安い[し]、おいしい。", ["だし", "て", "に"]),
            ("今日は日曜日[だし]、ゆっくりしよう。", ["し", "なし", "いし"]),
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

/// The score of every point answered so far, by id. `history` is oldest
/// first.
pub fn scores(history: &[ReviewEvent]) -> BTreeMap<&'static str, Score> {
    score::scores(history, |e| e.grammar().map(|p| p.id))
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

/// The question about `example` of `point` again, its choices in a new order.
pub fn again(point: &Point, example: usize, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let (id, gaps) = GAPS.iter().find(|(id, _)| *id == point.id)?;
    build(grammar::point(id)?, example, gaps.get(example)?, &mut rand_below)
}

/// A question about `point`, from any of its examples (Phase 43).
pub fn about(point: &Point, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let (_, gaps) = GAPS.iter().find(|(id, _)| *id == point.id)?;
    if gaps.is_empty() {
        return None;
    }
    let example = rand_below(gaps.len());
    again(point, example, rand_below)
}

/// The next question. Points you haven't answered, or got wrong lately, come
/// up more often; never the point `last` again. Only points of `level`, if
/// given. `rand_below(n)` must return a number in `0..n`.
pub fn question(
    scores: &BTreeMap<&'static str, Score>,
    last: Option<&str>,
    level: Option<u8>,
    mut rand_below: impl FnMut(usize) -> usize,
) -> Option<Question> {
    let at_level = |id: &str| level.is_none_or(|l| grammar::point(id).is_some_and(|p| p.level == l));
    let pool: Vec<_> = GAPS.iter().filter(|(id, _)| Some(*id) != last && at_level(id)).collect();
    if pool.is_empty() {
        return None;
    }
    let weights: Vec<usize> = pool.iter().map(|(id, _)| scores.get(id).copied().unwrap_or_default().weight()).collect();
    let (id, gaps) = pool[score::pick_weighted(&weights, rand_below(weights.iter().sum()))?];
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
            question(s, last, None, |n| {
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
        assert_eq!(pick(&s, 6 * POINTS.len() - 6, None), POINTS.last().unwrap().id, "the last one can come up");
        let n4 = question(&s, None, Some(4), |_| 0).unwrap().point;
        assert_eq!(Some(n4.id), POINTS.iter().find(|p| p.level == 4).map(|p| p.id));
        assert_eq!(question(&s, None, Some(1), |_| 0), None);
    }

    #[test]
    fn asks_every_question_again() {
        for (id, gaps) in GAPS {
            let point = grammar::point(id).unwrap();
            for i in 0..gaps.len() {
                let q = again(point, i, |n| n - 1).unwrap();
                assert_eq!((q.point.id, q.example, q.options.len()), (*id, i, 4));
                assert_eq!(format!("{}{}{}", q.before, q.options[q.answer], q.after), point.examples[i].japanese);
            }
            assert_eq!(again(point, gaps.len(), |_| 0), None);
        }
    }
}
