//! Verb pairs (Phase 38): verbs like 開く and 開ける that share a kanji, one
//! saying what happens by itself (ドアが開く) and one what someone does to
//! something (ドアを開ける). The quiz shows a sentence with a gap and asks
//! which of the two fits; the particle before it is the clue.
//!
//! The sentences are written for this app so that only one verb of each
//! pair fits: a sentence without が or を before the verb could often take
//! either.

use std::collections::BTreeMap;

use crate::conjugate::{Class, Form, Inflector};
use crate::history::ReviewEvent;
use crate::score::{self, Score};

#[derive(Debug, PartialEq, Eq)]
pub struct Verb {
    pub written: &'static str,
    pub kana: &'static str,
    /// What it means, in a few words.
    pub meaning: &'static str,
}

/// A sentence with the verb in brackets: `窓が[開きました]。`
#[derive(Debug, PartialEq, Eq)]
pub struct Example {
    pub japanese: &'static str,
    /// The whole sentence in kana, words apart.
    pub reading: &'static str,
    pub english: &'static str,
    /// The form of the verb in the gap.
    pub form: Form,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Pair {
    /// Stable id, kept in the review history.
    pub id: &'static str,
    /// Happens by itself; takes が.
    pub intransitive: Verb,
    /// Done to something; takes を.
    pub transitive: Verb,
    /// One for each verb, in that order.
    pub examples: [Example; 2],
}

type V = (&'static str, &'static str, &'static str);
type E = (&'static str, &'static str, &'static str, Form);

const fn pair(id: &'static str, i: V, t: V, ie: E, te: E) -> Pair {
    Pair {
        id,
        intransitive: Verb { written: i.0, kana: i.1, meaning: i.2 },
        transitive: Verb { written: t.0, kana: t.1, meaning: t.2 },
        examples: [
            Example { japanese: ie.0, reading: ie.1, english: ie.2, form: ie.3 },
            Example { japanese: te.0, reading: te.1, english: te.2, form: te.3 },
        ],
    }
}

use Form::{Negative, Past, Polite, PolitePast, Te, Want};

/// Every pair, the most common first.
pub const PAIRS: &[Pair] = &[
    pair(
        "aku-akeru",
        ("開く", "あく", "(something) opens"),
        ("開ける", "あける", "open (something)"),
        ("風で窓が[開きました]。", "かぜ で まど が あきました。", "The window opened in the wind.", PolitePast),
        ("暑いので、窓を[開けました]。", "あつい ので、まど を あけました。", "It was hot, so I opened the window.", PolitePast),
    ),
    pair(
        "shimaru-shimeru",
        ("閉まる", "しまる", "(something) closes"),
        ("閉める", "しめる", "close (something)"),
        ("店のシャッターが[閉まって]います。", "みせ の シャッター が しまって います。", "The shop's shutter is down.", Te),
        ("ドアを[閉めて]ください。", "ドア を しめて ください。", "Please close the door.", Te),
    ),
    pair(
        "hajimaru-hajimeru",
        ("始まる", "はじまる", "(something) begins"),
        ("始める", "はじめる", "begin (something)"),
        ("もうすぐ映画が[始まります]。", "もうすぐ えいが が はじまります。", "The film is about to start.", Polite),
        ("去年、日本語の勉強を[始めました]。", "きょねん、にほんご の べんきょう を はじめました。", "I started studying Japanese last year.", PolitePast),
    ),
    pair(
        "owaru-oeru",
        ("終わる", "おわる", "(something) ends"),
        ("終える", "おえる", "finish (something)"),
        ("会議がやっと[終わった]。", "かいぎ が やっと おわった。", "The meeting finally ended.", Past),
        ("宿題を[終えて]から、遊びに行きます。", "しゅくだい を おえて から、あそび に いきます。", "I'll go out to play after I finish my homework.", Te),
    ),
    pair(
        "tsuku-tsukeru",
        ("つく", "つく", "(a light) comes on"),
        ("つける", "つける", "turn on (a light)"),
        ("部屋の電気が[ついて]います。", "へや の でんき が ついて います。", "The light in the room is on.", Te),
        ("暗いから、電気を[つけて]ください。", "くらい から、でんき を つけて ください。", "It's dark, so please turn on the light.", Te),
    ),
    pair(
        "kieru-kesu",
        ("消える", "きえる", "(something) goes out"),
        ("消す", "けす", "turn off, put out"),
        ("急に電気が[消えました]。", "きゅう に でんき が きえました。", "The lights suddenly went out.", PolitePast),
        ("寝る前にテレビを[消しました]。", "ねる まえ に テレビ を けしました。", "I turned off the TV before going to bed.", PolitePast),
    ),
    pair(
        "hairu-ireru",
        ("入る", "はいる", "go in, be inside"),
        ("入れる", "いれる", "put (something) in"),
        ("箱に何が[入って]いますか。", "はこ に なに が はいって います か。", "What's in the box?", Te),
        ("コーヒーに砂糖を[入れます]か。", "コーヒー に さとう を いれます か。", "Do you take sugar in your coffee?", Polite),
    ),
    pair(
        "deru-dasu",
        ("出る", "でる", "come out"),
        ("出す", "だす", "take out, send"),
        ("昨日の夜、熱が[出ました]。", "きのう の よる、ねつ が でました。", "I came down with a fever last night.", PolitePast),
        ("友達に手紙を[出しました]。", "ともだち に てがみ を だしました。", "I sent a letter to a friend.", PolitePast),
    ),
    pair(
        "ochiru-otosu",
        ("落ちる", "おちる", "(something) falls"),
        ("落とす", "おとす", "drop (something)"),
        ("あそこに財布が[落ちて]いますよ。", "あそこ に さいふ が おちて います よ。", "There's a wallet lying over there.", Te),
        ("駅で財布を[落としました]。", "えき で さいふ を おとしました。", "I dropped my wallet at the station.", PolitePast),
    ),
    pair(
        "okiru-okosu",
        ("起きる", "おきる", "wake up, get up"),
        ("起こす", "おこす", "wake (someone) up"),
        ("大きな音で赤ちゃんが[起きました]。", "おおきな おと で あかちゃん が おきました。", "The baby woke up at the loud noise.", PolitePast),
        ("明日の朝、七時に私を[起こして]ください。", "あした の あさ、しちじ に わたし を おこして ください。", "Please wake me at seven tomorrow morning.", Te),
    ),
    pair(
        "kowareru-kowasu",
        ("壊れる", "こわれる", "(something) breaks"),
        ("壊す", "こわす", "break (something)"),
        ("パソコンが[壊れました]。", "パソコン が こわれました。", "My computer broke.", PolitePast),
        ("弟が私のカメラを[壊した]。", "おとうと が わたし の カメラ を こわした。", "My little brother broke my camera.", Past),
    ),
    pair(
        "tomaru-tomeru",
        ("止まる", "とまる", "(something) stops"),
        ("止める", "とめる", "stop, park (something)"),
        ("時計が[止まって]います。", "とけい が とまって います。", "The clock has stopped.", Te),
        ("ここに車を[止めない]でください。", "ここ に くるま を とめないで ください。", "Please don't park your car here.", Negative),
    ),
    pair(
        "kawaru-kaeru",
        ("変わる", "かわる", "(something) changes"),
        ("変える", "かえる", "change (something)"),
        ("この町はずいぶん様子が[変わりました]。", "この まち は ずいぶん ようす が かわりました。", "This town has changed a lot.", PolitePast),
        ("髪型を[変えました]。", "かみがた を かえました。", "I changed my hairstyle.", PolitePast),
    ),
    pair(
        "kimaru-kimeru",
        ("決まる", "きまる", "be decided"),
        ("決める", "きめる", "decide (something)"),
        ("旅行の日が[決まりました]。", "りょこう の ひ が きまりました。", "The date of the trip has been set.", PolitePast),
        ("次の会議の日を[決めました]。", "つぎ の かいぎ の ひ を きめました。", "We set the date of the next meeting.", PolitePast),
    ),
    pair(
        "atsumaru-atsumeru",
        ("集まる", "あつまる", "gather, come together"),
        ("集める", "あつめる", "collect (things)"),
        ("駅の前に人が[集まって]います。", "えき の まえ に ひと が あつまって います。", "People have gathered in front of the station.", Te),
        ("趣味で切手を[集めて]います。", "しゅみ で きって を あつめて います。", "I collect stamps as a hobby.", Te),
    ),
    pair(
        "agaru-ageru",
        ("上がる", "あがる", "go up, rise"),
        ("上げる", "あげる", "raise (something)"),
        ("来月から電車の料金が[上がります]。", "らいげつ から でんしゃ の りょうきん が あがります。", "Train fares go up from next month.", Polite),
        ("分かった人は手を[上げて]ください。", "わかった ひと は て を あげて ください。", "If you know, raise your hand.", Te),
    ),
    pair(
        "sagaru-sageru",
        ("下がる", "さがる", "go down, fall"),
        ("下げる", "さげる", "lower (something)"),
        ("やっと熱が[下がりました]。", "やっと ねつ が さがりました。", "My fever has finally gone down.", PolitePast),
        ("音楽の音を少し[下げて]ください。", "おんがく の おと を すこし さげて ください。", "Please turn the music down a little.", Te),
    ),
    pair(
        "mitsukaru-mitsukeru",
        ("見つかる", "みつかる", "be found"),
        ("見つける", "みつける", "find (something)"),
        ("なくした鍵が[見つかりました]。", "なくした かぎ が みつかりました。", "The key I lost has turned up.", PolitePast),
        ("駅の近くでいいレストランを[見つけました]。", "えき の ちかく で いい レストラン を みつけました。", "I found a good restaurant near the station.", PolitePast),
    ),
    pair(
        "tsuzuku-tsuzukeru",
        ("続く", "つづく", "go on, continue"),
        ("続ける", "つづける", "keep (doing something)"),
        ("雨が一週間[続いて]います。", "あめ が いっしゅうかん つづいて います。", "It has been raining for a week.", Te),
        ("毎日運動を[続けて]います。", "まいにち うんどう を つづけて います。", "I keep exercising every day.", Te),
    ),
    pair(
        "naoru-naosu",
        ("直る", "なおる", "be fixed"),
        ("直す", "なおす", "fix (something)"),
        ("自転車が[直りました]。", "じてんしゃ が なおりました。", "The bicycle has been fixed.", PolitePast),
        ("父が時計を[直して]くれました。", "ちち が とけい を なおして くれました。", "My father fixed the clock for me.", Te),
    ),
    pair(
        "nokoru-nokosu",
        ("残る", "のこる", "be left over"),
        ("残す", "のこす", "leave (something)"),
        ("料理がたくさん[残りました]。", "りょうり が たくさん のこりました。", "There was a lot of food left over.", PolitePast),
        ("野菜を[残さない]でください。", "やさい を のこさないで ください。", "Please don't leave your vegetables.", Negative),
    ),
    pair(
        "wareru-waru",
        ("割れる", "われる", "(glass) breaks"),
        ("割る", "わる", "break (glass)"),
        ("コップが[割れて]しまった。", "コップ が われて しまった。", "The glass broke.", Te),
        ("お皿を[割って]しまいました。", "おさら を わって しまいました。", "I broke a plate.", Te),
    ),
    pair(
        "yogoreru-yogosu",
        ("汚れる", "よごれる", "get dirty"),
        ("汚す", "よごす", "make (something) dirty"),
        ("雨で靴が[汚れました]。", "あめ で くつ が よごれました。", "My shoes got dirty in the rain.", PolitePast),
        ("白いシャツを[汚さない]ように気をつけて。", "しろい シャツ を よごさない よう に き を つけて。", "Be careful not to get your white shirt dirty.", Negative),
    ),
    pair(
        "taoreru-taosu",
        ("倒れる", "たおれる", "fall over"),
        ("倒す", "たおす", "knock (something) over"),
        ("台風で木が[倒れました]。", "たいふう で き が たおれました。", "A tree fell in the typhoon.", PolitePast),
        ("子どもが花瓶を[倒しました]。", "こども が かびん を たおしました。", "The child knocked over the vase.", PolitePast),
    ),
    pair(
        "todoku-todokeru",
        ("届く", "とどく", "arrive, reach"),
        ("届ける", "とどける", "deliver, bring"),
        ("注文した本が[届きました]。", "ちゅうもん した ほん が とどきました。", "The book I ordered has arrived.", PolitePast),
        ("忘れ物を[届けて]くれて、ありがとう。", "わすれもの を とどけて くれて、ありがとう。", "Thanks for bringing me what I left behind.", Te),
    ),
    pair(
        "narabu-naraberu",
        ("並ぶ", "ならぶ", "line up, stand in a row"),
        ("並べる", "ならべる", "set out, line (things) up"),
        ("店の前に人が[並んで]います。", "みせ の まえ に ひと が ならんで います。", "People are queuing in front of the shop.", Te),
        ("テーブルにお皿を[並べて]ください。", "テーブル に おさら を ならべて ください。", "Please set the plates out on the table.", Te),
    ),
    pair(
        "fueru-fuyasu",
        ("増える", "ふえる", "increase, grow"),
        ("増やす", "ふやす", "increase (something)"),
        ("外国からの観光客が[増えました]。", "がいこく から の かんこうきゃく が ふえました。", "Tourists from abroad have grown in number.", PolitePast),
        ("練習の時間を[増やしたい]です。", "れんしゅう の じかん を ふやしたい です。", "I want to practise for longer.", Want),
    ),
    pair(
        "heru-herasu",
        ("減る", "へる", "decrease, go down"),
        ("減らす", "へらす", "cut down on (something)"),
        ("最近、体重が[減りました]。", "さいきん、たいじゅう が へりました。", "I've lost weight lately.", PolitePast),
        ("甘い物を[減らして]います。", "あまい もの を へらして います。", "I'm cutting down on sweets.", Te),
    ),
    pair(
        "waku-wakasu",
        ("沸く", "わく", "(water) boils"),
        ("沸かす", "わかす", "boil (water)"),
        ("お湯が[沸きました]よ。", "おゆ が わきました よ。", "The water has boiled.", PolitePast),
        ("やかんでお湯を[沸かします]。", "やかん で おゆ を わかします。", "I boil water in the kettle.", Polite),
    ),
    pair(
        "kawaku-kawakasu",
        ("乾く", "かわく", "dry, get dry"),
        ("乾かす", "かわかす", "dry (something)"),
        ("洗濯物がもう[乾きました]。", "せんたくもの が もう かわきました。", "The washing is dry already.", PolitePast),
        ("髪を[乾かして]から寝ます。", "かみ を かわかして から ねます。", "I'll dry my hair, then go to bed.", Te),
    ),
    pair(
        "hieru-hiyasu",
        ("冷える", "ひえる", "get cold"),
        ("冷やす", "ひやす", "chill (something)"),
        ("ビールがよく[冷えて]います。", "ビール が よく ひえて います。", "The beer is nicely chilled.", Te),
        ("スイカを冷蔵庫で[冷やして]おきます。", "スイカ を れいぞうこ で ひやして おきます。", "I'll chill the watermelon in the fridge.", Te),
    ),
    pair(
        "sodatsu-sodateru",
        ("育つ", "そだつ", "grow, grow up"),
        ("育てる", "そだてる", "raise, grow (something)"),
        ("庭の木が大きく[育ちました]。", "にわ の き が おおきく そだちました。", "The tree in the garden has grown big.", PolitePast),
        ("庭で野菜を[育てて]います。", "にわ で やさい を そだてて います。", "I grow vegetables in the garden.", Te),
    ),
    pair(
        "tsutawaru-tsutaeru",
        ("伝わる", "つたわる", "get across, be passed on"),
        ("伝える", "つたえる", "tell, pass on"),
        ("私の気持ちがやっと[伝わりました]。", "わたし の きもち が やっと つたわりました。", "At last, how I feel got across.", PolitePast),
        ("このことを田中さんに[伝えて]ください。", "この こと を たなか さん に つたえて ください。", "Please tell Mr Tanaka about this.", Te),
    ),
    pair(
        "mawaru-mawasu",
        ("回る", "まわる", "turn, go round"),
        ("回す", "まわす", "turn (something)"),
        ("扇風機が[回って]います。", "せんぷうき が まわって います。", "The fan is turning.", Te),
        ("ハンドルを右に[回して]ください。", "ハンドル を みぎ に まわして ください。", "Please turn the handle to the right.", Te),
    ),
    pair(
        "modoru-modosu",
        ("戻る", "もどる", "come back"),
        ("戻す", "もどす", "put back"),
        ("なくした財布が[戻って]きました。", "なくした さいふ が もどって きました。", "The wallet I lost came back to me.", Te),
        ("使った本を棚に[戻して]ください。", "つかった ほん を たな に もどして ください。", "Please put the books you used back on the shelf.", Te),
    ),
    pair(
        "kireru-kiru",
        ("切れる", "きれる", "run out, snap"),
        ("切る", "きる", "cut (something)"),
        ("スマホの電池が[切れました]。", "スマホ の でんち が きれました。", "My phone's battery has run out.", PolitePast),
        ("はさみで紙を[切ります]。", "はさみ で かみ を きります。", "I cut the paper with scissors.", Polite),
    ),
    pair(
        "yakeru-yaku",
        ("焼ける", "やける", "be baked, be grilled"),
        ("焼く", "やく", "bake, grill (something)"),
        ("パンが[焼けました]よ。", "パン が やけました よ。", "The bread is baked.", PolitePast),
        ("魚を[焼いて]います。", "さかな を やいて います。", "I'm grilling fish.", Te),
    ),
    pair(
        "katazuku-katazukeru",
        ("片付く", "かたづく", "be tidied up"),
        ("片付ける", "かたづける", "tidy up, put away"),
        ("部屋がやっと[片付きました]。", "へや が やっと かたづきました。", "The room is tidy at last.", PolitePast),
        ("遊んだ後は、おもちゃを[片付けて]ね。", "あそんだ あと は、おもちゃ を かたづけて ね。", "Put your toys away after you play, OK?", Te),
    ),
    pair(
        "tasukaru-tasukeru",
        ("助かる", "たすかる", "be saved, be a help"),
        ("助ける", "たすける", "help, save (someone)"),
        ("みんなのおかげで、命が[助かりました]。", "みんな の おかげ で、いのち が たすかりました。", "Thanks to everyone, a life was saved.", PolitePast),
        ("困っている人を[助けました]。", "こまって いる ひと を たすけました。", "I helped someone in trouble.", PolitePast),
    ),
];

/// The pair with this id, if this version has it.
pub fn pair_by_id(id: &str) -> Option<&'static Pair> {
    PAIRS.iter().find(|p| p.id == id)
}

impl Verb {
    /// How it changes form. A verb ending in -iru or -eru is a る-verb unless
    /// it is one of the few that aren't.
    pub fn inflector(&self) -> Option<Inflector> {
        const GODAN_IRU_ERU: [&str; 3] = ["はいる", "きる", "へる"];
        let before_ru = self.kana.strip_suffix('る').and_then(|s| s.chars().last());
        let ichidan = before_ru.is_some_and(|c| "いきぎしじちぢにひびぴみりえけげせぜてでねへべぺめれ".contains(c))
            && !GODAN_IRU_ERU.contains(&self.kana);
        Inflector::new(self.written, self.kana, if ichidan { Class::Ichidan } else { Class::Godan })
    }

    /// The particle before it: が or を.
    pub fn particle(&self, pair: &Pair) -> &'static str {
        if std::ptr::eq(self, &pair.transitive) { "を" } else { "が" }
    }
}

impl Pair {
    pub fn verb(&self, transitive: bool) -> &Verb {
        if transitive { &self.transitive } else { &self.intransitive }
    }

    pub fn title(&self) -> String {
        format!("{}・{}", self.intransitive.written, self.transitive.written)
    }
}

impl Example {
    /// The sentence around the gap, and what goes in it.
    pub fn parts(&self) -> Option<(&'static str, &'static str, &'static str)> {
        let (before, rest) = self.japanese.split_once('[')?;
        let (gap, after) = rest.split_once(']')?;
        Some((before, gap, after))
    }

    /// The whole sentence.
    pub fn text(&self) -> String {
        self.japanese.replace(['[', ']'], "")
    }
}

/// One question: an example with a gap, and both verbs in its form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub pair: &'static Pair,
    /// Whether the example is the transitive verb's.
    pub transitive: bool,
    pub before: &'static str,
    pub after: &'static str,
    /// (written, kana) of each choice.
    pub options: [(String, String); 2],
    pub answer: usize,
}

impl Question {
    pub fn example(&self) -> &'static Example {
        &self.pair.examples[usize::from(self.transitive)]
    }
}

/// The question about `pair`'s example for the transitive verb or the
/// other one.
pub fn ask(pair: &'static Pair, transitive: bool, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let example = &pair.examples[usize::from(transitive)];
    let (before, _, after) = example.parts()?;
    let form = |v: &Verb| v.inflector()?.form(example.form).map(|f| (f.written, f.kana));
    let right = form(pair.verb(transitive))?;
    let wrong = form(pair.verb(!transitive))?;
    let answer = rand_below(2);
    let options = if answer == 0 { [right, wrong] } else { [wrong, right] };
    Some(Question { pair, transitive, before, after, options, answer })
}

/// The next question: pairs missed lately or not tried yet more often,
/// never the pair `last` again, and either of its examples.
pub fn question(scores: &Scores, last: Option<&str>, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let pool: Vec<&'static Pair> = PAIRS.iter().filter(|p| Some(p.id) != last).collect();
    let weights: Vec<usize> = pool.iter().map(|p| scores.get(p.id).copied().unwrap_or_default().weight()).collect();
    let pair = pool[score::pick_weighted(&weights, rand_below(weights.iter().sum()))?];
    let transitive = rand_below(2) == 1;
    ask(pair, transitive, rand_below)
}

pub type Scores = BTreeMap<&'static str, Score>;

/// The score of each pair answered so far. `history` is oldest first.
pub fn scores(history: &[ReviewEvent]) -> Scores {
    score::scores(history, |e| e.verb_pair().map(|p| p.id))
}

/// How many pairs are weak, going well, and not tried yet.
pub fn tally(scores: &Scores) -> (usize, usize, usize) {
    let weak = scores.values().filter(|s| s.is_weak()).count();
    (weak, scores.len() - weak, PAIRS.len() - scores.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dict::Dictionary;
    use crate::history::pair_event_id;
    use crate::quiz::QuizMode;

    fn shipped() -> Dictionary {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../public/dict");
        let file = std::fs::read_dir(dir)
            .unwrap()
            .map(|f| f.unwrap().path())
            .find(|p| p.file_name().unwrap().to_string_lossy().starts_with("jmdict"))
            .unwrap();
        Dictionary::parse(&std::fs::read_to_string(file).unwrap()).unwrap()
    }

    #[test]
    fn verbs_are_what_the_dictionary_says() {
        let dict = shipped();
        let mut ids = std::collections::HashSet::new();
        for p in PAIRS {
            assert!(ids.insert(p.id), "{} twice", p.id);
            for (v, transitive) in [(&p.intransitive, false), (&p.transitive, true)] {
                let kind = if transitive { "vt" } else { "vi" };
                let word = dict
                    .words()
                    .iter()
                    .filter(|w| w.readings.iter().any(|r| r == v.kana))
                    .filter(|w| v.written == v.kana || w.written.iter().any(|s| s == v.written))
                    .find(|w| w.pos.iter().any(|p| p == kind))
                    .unwrap_or_else(|| panic!("{} isn't in the dictionary as {kind}", v.written));
                let class = word.pos.iter().find_map(|p| Class::of_pos(p)).unwrap();
                assert_eq!(v.inflector().unwrap().class, class, "{}", v.written);
                assert_eq!(v.particle(p), if transitive { "を" } else { "が" });
            }
        }
        assert!(PAIRS.len() >= 35);
    }

    #[test]
    fn examples_fit() {
        for p in PAIRS {
            for (i, ex) in p.examples.iter().enumerate() {
                let transitive = i == 1;
                let (before, gap, _) = ex.parts().unwrap();
                let v = p.verb(transitive);
                let form = v.inflector().unwrap().form(ex.form).unwrap();
                assert_eq!(gap, form.written, "{}", ex.japanese);
                assert!(ex.reading.replace(' ', "").contains(&form.kana), "{}", ex.reading);
                // The particle right before the verb gives it away.
                let particle = v.particle(p);
                assert!(before.contains(particle), "{}", ex.japanese);
                assert!(crate::furigana::align(&ex.text(), ex.reading).is_some(), "{}", ex.japanese);
                let q = ask(p, transitive, |_| 1).unwrap();
                assert_eq!(q.options[q.answer].0, gap);
                assert_ne!(q.options[0], q.options[1]);
            }
        }
    }

    #[test]
    fn asks_weak_pairs_more_often() {
        let first = PAIRS[0].id;
        let mut s = Scores::new();
        assert_eq!(question(&s, None, |_| 0).unwrap().pair.id, first);
        assert_ne!(question(&s, Some(first), |_| 0).unwrap().pair.id, first);
        s.insert(first, Score { right: 5, total: 5 });
        let n = 6 * (PAIRS.len() - 1) + 1;
        let q = question(&s, None, |k| if k == 2 { 1 } else { assert_eq!(k, n); 0 }).unwrap();
        assert_eq!((q.pair.id, q.transitive), (first, true));
        assert_eq!(question(&s, None, |k| if k == 2 { 0 } else { 1 }).unwrap().pair.id, PAIRS[1].id);
    }

    #[test]
    fn scores_from_history() {
        let ev = |id: String, correct| ReviewEvent { at: 0, id, correct, mode: QuizMode::Choice };
        let h = [ev(pair_event_id(&PAIRS[2]), false), ev(pair_event_id(&PAIRS[2]), true), ev("pair:from-the-future".into(), false)];
        let s = scores(&h);
        assert_eq!(s, Scores::from([(PAIRS[2].id, Score { right: 1, total: 2 })]));
        assert_eq!(tally(&s), (1, 0, PAIRS.len() - 1));
        assert!(!h[0].is_word());
    }
}
