//! Grammar notes (Phase 27): a small built-in set of beginner grammar points
//! with example sentences, and links from your words to them.
//!
//! The notes and examples are written for this app. A word's links are kept
//! in its tags as `grammar:<id>`, like word lists, so they sync and back up
//! with the word and the server needs no change. Ids must never change.

use crate::model::DailyEntry;

pub const PREFIX: &str = "grammar:";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Example {
    pub japanese: &'static str,
    pub reading: &'static str,
    pub english: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    /// Stable id, kept in tags.
    pub id: &'static str,
    pub title: &'static str,
    /// What it does, in a few words.
    pub meaning: &'static str,
    /// Roughly which JLPT level teaches it (5 = N5).
    pub level: u8,
    /// How to build it.
    pub pattern: &'static str,
    pub explanation: &'static str,
    pub examples: &'static [Example],
}

const fn ex(japanese: &'static str, reading: &'static str, english: &'static str) -> Example {
    Example { japanese, reading, english }
}

/// Every point, in a sensible order to learn them.
pub const POINTS: &[Point] = &[
    Point {
        id: "desu",
        title: "です・だ",
        meaning: "is, am, are",
        level: 5,
        pattern: "noun / な-adjective + です (polite) or だ (casual)",
        explanation: "Says what something is. です is polite; だ is its casual form. After an い-adjective, です only adds politeness, and だ can't be used.",
        examples: &[
            ex("私は学生です。", "わたし は がくせい です。", "I am a student."),
            ex("ここは静かだ。", "ここ は しずか だ。", "It's quiet here."),
        ],
    },
    Point {
        id: "wa",
        title: "は",
        meaning: "topic: \"as for…\"",
        level: 5,
        pattern: "topic + は + comment",
        explanation: "Marks what the sentence is about, usually something both people already know. It is written は but said \"wa\". It can also set one thing against another.",
        examples: &[
            ex("今日は寒いです。", "きょう は さむい です。", "It's cold today."),
            ex("魚は食べますが、肉は食べません。", "さかな は たべます が、にく は たべません。", "I eat fish, but I don't eat meat."),
        ],
    },
    Point {
        id: "ga",
        title: "が",
        meaning: "subject: who or what does it",
        level: 5,
        pattern: "subject + が + verb / adjective",
        explanation: "Points out who or what does or is something, often as new information. Question words like 誰 and 何 take が, never は. It also marks what you like, want or can do, as in 犬が好き.",
        examples: &[
            ex("誰が来ましたか。", "だれ が きました か。", "Who came?"),
            ex("私は犬が好きです。", "わたし は いぬ が すき です。", "I like dogs."),
        ],
    },
    Point {
        id: "wo",
        title: "を",
        meaning: "object of the action",
        level: 5,
        pattern: "object + を + verb",
        explanation: "Marks what the action is done to. It is said \"o\". With verbs of moving, it marks the place you move through, as in 公園を歩く.",
        examples: &[
            ex("毎朝、コーヒーを飲みます。", "まいあさ、コーヒー を のみます。", "I drink coffee every morning."),
            ex("公園を歩きました。", "こうえん を あるきました。", "I walked through the park."),
        ],
    },
    Point {
        id: "ni",
        title: "に",
        meaning: "to, at, in (a goal, a time, where something is)",
        level: 5,
        pattern: "place / time / person + に",
        explanation: "Marks a point: where you are going, the time something happens, where something is, or who receives something. Words like 今日 and 明日 don't take に.",
        examples: &[
            ex("七時に起きます。", "しちじ に おきます。", "I get up at seven."),
            ex("友達に手紙を書きました。", "ともだち に てがみ を かきました。", "I wrote a letter to a friend."),
        ],
    },
    Point {
        id: "de",
        title: "で",
        meaning: "at, by, with (where or how you do it)",
        level: 5,
        pattern: "place / tool / means + で + action",
        explanation: "Marks the place where an action happens, or the tool or transport used for it. Compare に, which marks where something simply is.",
        examples: &[
            ex("図書館で勉強します。", "としょかん で べんきょう します。", "I study at the library."),
            ex("電車で行きましょう。", "でんしゃ で いきましょう。", "Let's go by train."),
        ],
    },
    Point {
        id: "to",
        title: "と",
        meaning: "and, with",
        level: 5,
        pattern: "noun + と + noun; person + と + verb",
        explanation: "Joins nouns into a complete list, or says who you do something with. It doesn't join sentences or adjectives; use the て-form for that.",
        examples: &[
            ex("パンと卵を買いました。", "パン と たまご を かいました。", "I bought bread and eggs."),
            ex("母と話しました。", "はは と はなしました。", "I talked with my mother."),
        ],
    },
    Point {
        id: "mo",
        title: "も",
        meaning: "also, too; (not) either",
        level: 5,
        pattern: "noun + も",
        explanation: "Adds one more thing to what was said. It takes the place of は, が or を. With a question word and a negative verb it means \"nothing\" or \"nobody\", as in 何も.",
        examples: &[
            ex("私も行きます。", "わたし も いきます。", "I'm going too."),
            ex("何も食べませんでした。", "なにも たべません でした。", "I didn't eat anything."),
        ],
    },
    Point {
        id: "no",
        title: "の",
        meaning: "'s, of",
        level: 5,
        pattern: "noun + の + noun",
        explanation: "Links two nouns. The first one describes the second: its owner, kind, place or material.",
        examples: &[
            ex("これは妹の本です。", "これ は いもうと の ほん です。", "This is my little sister's book."),
            ex("日本の夏は暑いです。", "にほん の なつ は あつい です。", "Summer in Japan is hot."),
        ],
    },
    Point {
        id: "aru-iru",
        title: "ある・いる",
        meaning: "there is, to have",
        level: 5,
        pattern: "place に thing が ある / person, animal が いる",
        explanation: "Says that something exists or is somewhere. Use いる for people and animals, and ある for things, plants and events.",
        examples: &[
            ex("机の上に本があります。", "つくえ の うえ に ほん が あります。", "There is a book on the desk."),
            ex("庭に猫がいます。", "にわ に ねこ が います。", "There is a cat in the garden."),
        ],
    },
    Point {
        id: "masu",
        title: "〜ます",
        meaning: "polite verbs",
        level: 5,
        pattern: "食べる → 食べます; 飲む → 飲みます; する → します; 来る → 来ます",
        explanation: "The polite form of a verb, for things you do regularly or will do. る-verbs drop る. う-verbs change their last sound to the い row. The others: 〜ません (don't), 〜ました (did), 〜ませんでした (didn't).",
        examples: &[
            ex("毎日、日本語を勉強します。", "まいにち、にほんご を べんきょう します。", "I study Japanese every day."),
            ex("明日は働きません。", "あした は はたらきません。", "I won't work tomorrow."),
        ],
    },
    Point {
        id: "nai-form",
        title: "〜ない",
        meaning: "don't, doesn't, won't (casual)",
        level: 5,
        pattern: "食べる → 食べない; 飲む → 飲まない; 買う → 買わない; する → しない; 来る → 来ない（こない）",
        explanation: "The casual negative. る-verbs swap る for ない. う-verbs change their last sound to the あ row (う becomes わ). ある simply becomes ない.",
        examples: &[
            ex("今日は学校に行かない。", "きょう は がっこう に いかない。", "I'm not going to school today."),
            ex("お金がない。", "おかね が ない。", "I have no money."),
        ],
    },
    Point {
        id: "te-form",
        title: "〜て",
        meaning: "and then; joins actions",
        level: 5,
        pattern: "食べる → 食べて; 買う・待つ・乗る → って; 飲む・遊ぶ・死ぬ → んで; 書く → 書いて; 泳ぐ → 泳いで; 話す → 話して; する → して; 来る → 来て",
        explanation: "Links actions in order, and is the base of many other patterns, such as 〜てください and 〜ている. 行く is an exception: 行って.",
        examples: &[
            ex("朝起きて、顔を洗います。", "あさ おきて、かお を あらいます。", "I get up in the morning and wash my face."),
            ex("店に行って、牛乳を買った。", "みせ に いって、ぎゅうにゅう を かった。", "I went to the shop and bought milk."),
        ],
    },
    Point {
        id: "ta-form",
        title: "〜た",
        meaning: "did (casual past)",
        level: 5,
        pattern: "the て-form with て → た and で → だ",
        explanation: "The casual past. If you know the て-form, you know this one: 食べて → 食べた, 飲んで → 飲んだ. Its negative is 〜なかった.",
        examples: &[
            ex("昨日、映画を見た。", "きのう、えいが を みた。", "I watched a film yesterday."),
            ex("もう薬を飲んだ。", "もう くすり を のんだ。", "I've already taken my medicine."),
        ],
    },
    Point {
        id: "te-kudasai",
        title: "〜てください",
        meaning: "please do",
        level: 5,
        pattern: "verb て-form + ください",
        explanation: "A polite request or instruction. To ask someone not to do something, use 〜ないでください.",
        examples: &[
            ex("ゆっくり話してください。", "ゆっくり はなして ください。", "Please speak slowly."),
            ex("ここで写真を撮らないでください。", "ここ で しゃしん を とらないで ください。", "Please don't take photos here."),
        ],
    },
    Point {
        id: "te-iru",
        title: "〜ている",
        meaning: "is doing; is in a state",
        level: 5,
        pattern: "verb て-form + いる / います",
        explanation: "Either an action going on now, a habit, or the result of a change: 結婚している means \"is married\", not \"is getting married\". In speech the い often drops: 食べてる.",
        examples: &[
            ex("弟は寝ています。", "おとうと は ねて います。", "My little brother is sleeping."),
            ex("東京に住んでいます。", "とうきょう に すんで います。", "I live in Tokyo."),
        ],
    },
    Point {
        id: "i-adjectives",
        title: "い-adjectives",
        meaning: "adjectives that end in い and change form",
        level: 5,
        pattern: "高い → 高くない (not), 高かった (was), 高くて (and); いい → よくない, よかった",
        explanation: "These go straight before a noun and change form themselves for negative and past. いい is irregular and changes as よい.",
        examples: &[
            ex("この映画は面白かったです。", "この えいが は おもしろかった です。", "This film was interesting."),
            ex("今日はあまり暑くない。", "きょう は あまり あつくない。", "It's not very hot today."),
        ],
    },
    Point {
        id: "na-adjectives",
        title: "な-adjectives",
        meaning: "adjectives that take な before a noun",
        level: 5,
        pattern: "静か + な + noun; 静かだ, 静かじゃない (not), 静かだった (was)",
        explanation: "These act like nouns: they take だ or です at the end of a sentence, and な before a noun. きれい and 嫌い end in い but belong here.",
        examples: &[
            ex("きれいな花ですね。", "きれい な はな です ね。", "What pretty flowers."),
            ex("昔、ここは有名だった。", "むかし、ここ は ゆうめい だった。", "This place was famous long ago."),
        ],
    },
    Point {
        id: "tai",
        title: "〜たい",
        meaning: "want to do",
        level: 5,
        pattern: "verb ます-form without ます + たい",
        explanation: "Says what you want to do. It changes like an い-adjective: 食べたくない, 食べたかった. For what other people want, use 〜たがっている or 〜たいと言っている.",
        examples: &[
            ex("日本に行きたいです。", "にほん に いきたい です。", "I want to go to Japan."),
            ex("何も食べたくない。", "なにも たべたくない。", "I don't want to eat anything."),
        ],
    },
    Point {
        id: "kara",
        title: "〜から",
        meaning: "because, so",
        level: 5,
        pattern: "reason + から、 result",
        explanation: "Gives your reason. The reason comes first, the opposite of English \"because\". After a noun or な-adjective, add だ or です before it. After a time or place, から means \"from\".",
        examples: &[
            ex("雨だから、家にいます。", "あめ だから、いえ に います。", "It's raining, so I'm staying home."),
            ex("忙しいから、行けません。", "いそがしい から、いけません。", "I can't go because I'm busy."),
        ],
    },
    Point {
        id: "mashou",
        title: "〜ましょう",
        meaning: "let's, shall we",
        level: 5,
        pattern: "verb ます-form without ます + ましょう",
        explanation: "Suggests doing something together. 〜ましょうか offers or asks (\"shall I?\"), and 〜ませんか is a softer invitation.",
        examples: &[
            ex("一緒に帰りましょう。", "いっしょ に かえりましょう。", "Let's go home together."),
            ex("窓を開けましょうか。", "まど を あけましょう か。", "Shall I open the window?"),
        ],
    },
    Point {
        id: "te-mo-ii",
        title: "〜てもいい",
        meaning: "may, it's OK to",
        level: 5,
        pattern: "verb て-form + もいい",
        explanation: "Gives permission, or asks for it with か. The opposite, \"must not\", is 〜てはいけない.",
        examples: &[
            ex("ここに座ってもいいですか。", "ここ に すわって も いい です か。", "May I sit here?"),
            ex("ここで泳いではいけません。", "ここ で およいで は いけません。", "You must not swim here."),
        ],
    },
    Point {
        id: "hou-ga-ii",
        title: "〜ほうがいい",
        meaning: "had better, should",
        level: 4,
        pattern: "verb た-form / ない-form + ほうがいい",
        explanation: "Advice, and quite direct. Use the た-form for \"should\", even about the future, and the ない-form for \"shouldn't\".",
        examples: &[
            ex("早く寝たほうがいいですよ。", "はやく ねた ほう が いい です よ。", "You should go to bed early."),
            ex("無理をしないほうがいい。", "むり を しない ほう が いい。", "You'd better not push yourself."),
        ],
    },
    Point {
        id: "nakereba-naranai",
        title: "〜なければならない",
        meaning: "must, have to",
        level: 4,
        pattern: "verb ない-form without い + ければならない",
        explanation: "Says something has to be done. In speech it is often shortened to 〜なきゃ or 〜ないと. \"Don't have to\" is 〜なくてもいい.",
        examples: &[
            ex("薬を飲まなければなりません。", "くすり を のまなければ なりません。", "I have to take medicine."),
            ex("明日は早く起きなければならない。", "あした は はやく おきなければ ならない。", "I have to get up early tomorrow."),
        ],
    },
    Point {
        id: "potential",
        title: "〜られる・〜える",
        meaning: "can do",
        level: 4,
        pattern: "食べる → 食べられる; 飲む → 飲める; する → できる; 来る → 来られる（こられる）",
        explanation: "Says you can do something. う-verbs change their last sound to the え row and add る. The object often takes が instead of を. 〜ことができる means the same.",
        examples: &[
            ex("漢字が読めますか。", "かんじ が よめます か。", "Can you read kanji?"),
            ex("辛い物は食べられない。", "からい もの は たべられない。", "I can't eat spicy food."),
        ],
    },
    Point {
        id: "tara",
        title: "〜たら",
        meaning: "if, when",
        level: 4,
        pattern: "verb / adjective / noun past form + ら",
        explanation: "The first part happens, then the second. It covers both \"if\" and \"when\", and is the safest \"if\" to use in conversation.",
        examples: &[
            ex("安かったら、買います。", "やすかったら、かいます。", "If it's cheap, I'll buy it."),
            ex("駅に着いたら、電話してください。", "えき に ついたら、でんわ して ください。", "Please call me when you get to the station."),
        ],
    },
    Point {
        id: "to-omou",
        title: "〜と思う",
        meaning: "I think that",
        level: 4,
        pattern: "casual form + と思う",
        explanation: "Gives your opinion or guess. What you think is in the casual form even when the sentence is polite. Nouns and な-adjectives keep だ.",
        examples: &[
            ex("明日は晴れると思います。", "あした は はれる と おもいます。", "I think it will be sunny tomorrow."),
            ex("彼は先生だと思う。", "かれ は せんせい だ と おもう。", "I think he is a teacher."),
        ],
    },
    Point {
        id: "tsumori",
        title: "〜つもり",
        meaning: "plan to, intend to",
        level: 4,
        pattern: "verb dictionary form / ない-form + つもりだ",
        explanation: "Says what you have made up your mind to do, or not to do.",
        examples: &[
            ex("来年、留学するつもりです。", "らいねん、りゅうがく する つもり です。", "I plan to study abroad next year."),
            ex("もう会わないつもりだ。", "もう あわない つもり だ。", "I don't intend to meet them again."),
        ],
    },
    Point {
        id: "nagara",
        title: "〜ながら",
        meaning: "while doing",
        level: 4,
        pattern: "verb ます-form without ます + ながら",
        explanation: "One person does two things at once. The main action comes last.",
        examples: &[
            ex("音楽を聞きながら勉強する。", "おんがく を きき ながら べんきょう する。", "I study while listening to music."),
            ex("歩きながら話しましょう。", "あるき ながら はなしましょう。", "Let's talk as we walk."),
        ],
    },
    Point {
        id: "te-miru",
        title: "〜てみる",
        meaning: "try doing (and see)",
        level: 4,
        pattern: "verb て-form + みる",
        explanation: "Do something to find out what it is like. It isn't \"try\" in the sense of making an effort. みる is written in kana here.",
        examples: &[
            ex("この服を着てみてもいいですか。", "この ふく を きて みて も いい です か。", "May I try on these clothes?"),
            ex("一度食べてみてください。", "いちど たべて みて ください。", "Please try it once."),
        ],
    },
];

pub fn point(id: &str) -> Option<&'static Point> {
    POINTS.iter().find(|p| p.id == id)
}

pub fn is_grammar_tag(tag: &str) -> bool {
    tag.starts_with(PREFIX)
}

fn to_tag(id: &str) -> String {
    format!("{PREFIX}{id}")
}

/// The points `tags` link to, in the order of [`POINTS`]. Links to points
/// this version doesn't know are skipped.
pub fn linked(tags: &[String]) -> Vec<&'static Point> {
    POINTS.iter().filter(|p| is_linked(tags, p.id)).collect()
}

pub fn is_linked(tags: &[String], id: &str) -> bool {
    tags.iter().any(|t| t.strip_prefix(PREFIX) == Some(id))
}

/// Links a word's tags to point `id`, or unlinks them. Returns whether
/// anything changed; unknown points can't be linked.
pub fn set(tags: &mut Vec<String>, id: &str, on: bool) -> bool {
    let is = is_linked(tags, id);
    if on == is || (on && point(id).is_none()) {
        return false;
    }
    if on {
        tags.push(to_tag(id));
    } else {
        let tag = to_tag(id);
        tags.retain(|t| *t != tag);
    }
    true
}

/// Points that match a search: title, meaning, pattern, id or an example.
pub fn search(query: &str) -> Vec<&'static Point> {
    let q = query.trim().trim_start_matches(['〜', '~']).to_lowercase();
    POINTS
        .iter()
        .filter(|p| {
            [p.title, p.meaning, p.pattern, p.id].into_iter().any(|s| s.to_lowercase().contains(&q))
                || p.examples.iter().any(|e| e.japanese.contains(&q) || e.english.to_lowercase().contains(&q))
        })
        .collect()
}

/// Links the word `word_id` to a point, or unlinks it, and marks it as
/// edited so it syncs. Returns whether anything changed.
pub fn set_word(entries: &mut [DailyEntry], word_id: &str, id: &str, on: bool, now: i64) -> bool {
    let Some(e) = entries.iter_mut().find(|e| e.id == word_id) else { return false };
    let changed = set(&mut e.tags, id, on);
    if changed {
        crate::lists::touch(e, now);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EntryDraft;

    #[test]
    fn notes_are_complete() {
        for (i, p) in POINTS.iter().enumerate() {
            assert!(POINTS[..i].iter().all(|q| q.id != p.id), "{} twice", p.id);
            assert!(p.id.chars().all(|c| c.is_ascii_lowercase() || c == '-'), "{}", p.id);
            assert!(matches!(p.level, 4 | 5), "{}", p.id);
            assert!(![p.title, p.meaning, p.pattern, p.explanation].contains(&""), "{}", p.id);
            assert!(p.examples.len() >= 2, "{}", p.id);
            for e in p.examples {
                assert!(!e.english.is_empty());
                assert!(e.reading.chars().all(|c| matches!(c, ' ' | '、' | '。' | '\u{3041}'..='\u{30ff}')), "kana only: {}", e.reading);
                // Any kana in the sentence must be in its reading, in order.
                let mut rest = e.reading.chars().filter(|c| *c != ' ');
                for k in e.japanese.chars().filter(|c| matches!(c, '\u{3041}'..='\u{30ff}' | '、' | '。')) {
                    assert!(rest.any(|c| c == k), "{} / {}", e.japanese, e.reading);
                }
            }
        }
    }

    #[test]
    fn links_words() {
        let mut tags = vec!["Emotion".to_owned(), "grammar:from-the-future".to_owned()];
        assert!(set(&mut tags, "te-form", true));
        assert!(!set(&mut tags, "te-form", true));
        assert!(!set(&mut tags, "nonsense", true));
        assert!(set(&mut tags, "wa", true));
        assert_eq!(linked(&tags).iter().map(|p| p.id).collect::<Vec<_>>(), ["wa", "te-form"]);
        assert!(set(&mut tags, "wa", false));
        assert_eq!(tags, ["Emotion", "grammar:from-the-future", "grammar:te-form"], "unknown links are kept");
        assert_eq!(crate::lists::plain_tags(&tags).collect::<Vec<_>>(), ["Emotion"]);
        assert!(crate::tags::new_custom_tags(&tags, &["Emotion".to_owned()]).is_empty());

        let d = EntryDraft { japanese: "食べる".into(), translation: "to eat".into(), tags: vec![], ..Default::default() };
        let mut list = vec![d.build(None, || "a".into(), "2026-12-01".parse().unwrap(), 5).unwrap()];
        assert!(set_word(&mut list, "a", "te-form", true, 1));
        assert_eq!(list[0].updated_at, 6);
        assert!(!set_word(&mut list, "a", "te-form", true, 9));
        assert!(!set_word(&mut list, "gone", "te-form", true, 9));
        assert_eq!(list[0].updated_at, 6);
    }

    #[test]
    fn searches() {
        assert_eq!(search("").len(), POINTS.len());
        assert!(search("〜ながら").iter().any(|p| p.id == "nagara"));
        assert!(search("Because").iter().any(|p| p.id == "kara"));
        assert!(search("te-form").iter().any(|p| p.id == "te-form"));
        assert!(search("zzz").is_empty());
    }
}
