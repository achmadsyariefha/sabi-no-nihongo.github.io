//! Grammar notes (Phases 27 and 31): a built-in set of N5 and N4 grammar points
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
    Point {
        id: "passive",
        title: "〜られる・〜れる",
        meaning: "be done (by someone)",
        level: 4,
        pattern: "食べる → 食べられる; 飲む → 飲まれる; する → される; 来る → 来られる（こられる）",
        explanation: "Something is done to the subject, and the doer takes に. It is also used for things that upset you: 雨に降られた, \"I got rained on\".",
        examples: &[
            ex("先生に褒められました。", "せんせい に ほめられました。", "I was praised by the teacher."),
            ex("弟にケーキを食べられた。", "おとうと に ケーキ を たべられた。", "My little brother ate my cake (and I'm not happy)."),
        ],
    },
    Point {
        id: "causative",
        title: "〜させる・〜せる",
        meaning: "make or let someone do",
        level: 4,
        pattern: "食べる → 食べさせる; 飲む → 飲ませる; する → させる; 来る → 来させる（こさせる）",
        explanation: "The person made or allowed to act takes に or を. Context tells \"make\" from \"let\". 〜させてください politely asks to be allowed to do something.",
        examples: &[
            ex("母は子供に野菜を食べさせます。", "はは は こども に やさい を たべさせます。", "The mother makes her child eat vegetables."),
            ex("私に払わせてください。", "わたし に はらわせて ください。", "Please let me pay."),
        ],
    },
    Point {
        id: "volitional",
        title: "〜よう・〜おう",
        meaning: "let's (casual); I think I'll",
        level: 4,
        pattern: "食べる → 食べよう; 飲む → 飲もう; する → しよう; 来る → 来よう（こよう）",
        explanation: "The casual form of 〜ましょう. With と思う or と思っている, it says what you are thinking of doing.",
        examples: &[
            ex("もう遅いから、帰ろう。", "もう おそい から、かえろう。", "It's late, so let's go home."),
            ex("来年、日本へ行こうと思っています。", "らいねん、にほん へ いこう と おもって います。", "I'm thinking of going to Japan next year."),
        ],
    },
    Point {
        id: "ba",
        title: "〜ば",
        meaning: "if",
        level: 4,
        pattern: "食べる → 食べれば; 飲む → 飲めば; する → すれば; 高い → 高ければ; ない → なければ",
        explanation: "The first part is the condition for the second. 〜ばいい gives or asks for advice, as in どうすればいいですか, \"What should I do?\"",
        examples: &[
            ex("薬を飲めば、治ります。", "くすり を のめば、なおります。", "If you take medicine, you'll get better."),
            ex("天気がよければ、散歩しましょう。", "てんき が よければ、さんぽ しましょう。", "If the weather is nice, let's go for a walk."),
        ],
    },
    Point {
        id: "to-if",
        title: "〜と",
        meaning: "if, when (it always happens)",
        level: 4,
        pattern: "verb dictionary form / ない-form + と; noun / な-adjective + だと",
        explanation: "When the first thing happens, the second always follows: facts, machines, directions. The second part can't be a request, a wish or a plan; use 〜たら for those.",
        examples: &[
            ex("春になると、桜が咲きます。", "はる に なる と、さくら が さきます。", "When spring comes, the cherry trees bloom."),
            ex("このボタンを押すと、ドアが開きます。", "この ボタン を おす と、ドア が あきます。", "When you press this button, the door opens."),
        ],
    },
    Point {
        id: "nara",
        title: "〜なら",
        meaning: "if it's…, if you mean…",
        level: 4,
        pattern: "noun / な-adjective + なら; verb / い-adjective casual form + なら",
        explanation: "Picks up what someone said, or what is the case, and gives advice or an opinion about it. The advice can be about something to do first, which 〜たら can't say.",
        examples: &[
            ex("京都に行くなら、秋がいいですよ。", "きょうと に いく なら、あき が いい です よ。", "If you're going to Kyoto, autumn is best."),
            ex("寿司なら、あの店がおいしいです。", "すし なら、あの みせ が おいしい です。", "If it's sushi you want, that place is good."),
        ],
    },
    Point {
        id: "te-shimau",
        title: "〜てしまう",
        meaning: "finish completely; end up doing",
        level: 4,
        pattern: "verb て-form + しまう; casual: 〜ちゃう, 〜じゃう",
        explanation: "Says something is done completely, or that it happened and you regret it.",
        examples: &[
            ex("宿題を全部やってしまいました。", "しゅくだい を ぜんぶ やって しまいました。", "I finished all my homework."),
            ex("財布を忘れてしまった。", "さいふ を わすれて しまった。", "I went and forgot my wallet."),
        ],
    },
    Point {
        id: "te-oku",
        title: "〜ておく",
        meaning: "do in advance; leave as it is",
        level: 4,
        pattern: "verb て-form + おく; casual: 〜とく",
        explanation: "Do something now so that it's ready for later, or leave something the way it is.",
        examples: &[
            ex("パーティーの前に、飲み物を買っておきます。", "パーティー の まえ に、のみもの を かって おきます。", "I'll buy drinks ahead of the party."),
            ex("窓を開けておいてください。", "まど を あけて おいて ください。", "Please leave the window open."),
        ],
    },
    Point {
        id: "te-aru",
        title: "〜てある",
        meaning: "has been done (and stays that way)",
        level: 4,
        pattern: "verb て-form + ある",
        explanation: "Someone did it on purpose, and the result is still there. Used with verbs that take an object, which usually takes が here. Compare 窓が開いている, which doesn't say that anyone opened it.",
        examples: &[
            ex("壁に絵がかけてあります。", "かべ に え が かけて あります。", "A picture has been hung on the wall."),
            ex("名前が書いてある。", "なまえ が かいて ある。", "A name is written on it."),
        ],
    },
    Point {
        id: "te-kuru",
        title: "〜てくる・〜ていく",
        meaning: "go and do; a change up to now, or from now on",
        level: 4,
        pattern: "verb て-form + くる / いく",
        explanation: "〜てくる is doing something and coming back, or a change that has come up to now. 〜ていく is doing something and then leaving, or a change that goes on from now.",
        examples: &[
            ex("ちょっと飲み物を買ってきます。", "ちょっと のみもの を かって きます。", "I'm just going to buy a drink (and come back)."),
            ex("寒くなってきましたね。", "さむく なって きました ね。", "It's been getting colder, hasn't it?"),
        ],
    },
    Point {
        id: "te-ageru",
        title: "〜てあげる",
        meaning: "do something for someone",
        level: 4,
        pattern: "person に + verb て-form + あげる",
        explanation: "You, or someone on your side, do a favour for another person. It can sound as if you expect thanks, so don't say it to a superior.",
        examples: &[
            ex("妹に本を読んであげました。", "いもうと に ほん を よんで あげました。", "I read a book to my little sister."),
            ex("友達に写真を送ってあげた。", "ともだち に しゃしん を おくって あげた。", "I sent my friend the photo."),
        ],
    },
    Point {
        id: "te-kureru",
        title: "〜てくれる",
        meaning: "someone does something for me",
        level: 4,
        pattern: "person が + verb て-form + くれる",
        explanation: "Someone does a favour for you or your side. 〜てくれませんか asks for one politely.",
        examples: &[
            ex("友達が手伝ってくれました。", "ともだち が てつだって くれました。", "A friend helped me."),
            ex("窓を閉めてくれませんか。", "まど を しめて くれません か。", "Could you close the window for me?"),
        ],
    },
    Point {
        id: "te-morau",
        title: "〜てもらう",
        meaning: "have someone do, get someone to do",
        level: 4,
        pattern: "person に + verb て-form + もらう",
        explanation: "You receive the favour, often because you asked for it. The person who does it takes に here, but が with 〜てくれる.",
        examples: &[
            ex("先生に作文を直してもらいました。", "せんせい に さくぶん を なおして もらいました。", "I had my teacher correct my essay."),
            ex("兄に駅まで送ってもらった。", "あに に えき まで おくって もらった。", "I got my big brother to take me to the station."),
        ],
    },
    Point {
        id: "sou-looks",
        title: "〜そうだ (looks)",
        meaning: "looks like, about to",
        level: 4,
        pattern: "おいしい → おいしそう; いい → よさそう; 元気 → 元気そう; 降る → 降りそう",
        explanation: "What you judge from how something looks, or what seems about to happen. Before a noun it becomes 〜そうな.",
        examples: &[
            ex("このケーキはおいしそうです。", "この ケーキ は おいし そう です。", "This cake looks delicious."),
            ex("雨が降りそうだ。", "あめ が ふり そう だ。", "It looks like it's going to rain."),
        ],
    },
    Point {
        id: "sou-hearsay",
        title: "〜そうだ (I hear)",
        meaning: "I hear that, they say",
        level: 4,
        pattern: "casual form + そうだ; noun / な-adjective + だそうだ",
        explanation: "Passes on what you heard or read. The casual form stays whole: おいしいそうだ is \"I hear it's delicious\", but おいしそうだ is \"it looks delicious\".",
        examples: &[
            ex("明日は雨だそうです。", "あした は あめ だ そう です。", "I hear it will rain tomorrow."),
            ex("彼は来月結婚するそうだ。", "かれ は らいげつ けっこん する そう だ。", "I hear he is getting married next month."),
        ],
    },
    Point {
        id: "you-da",
        title: "〜ようだ・〜みたいだ",
        meaning: "seems; is like",
        level: 4,
        pattern: "casual form + ようだ / みたいだ; noun + のようだ / みたいだ",
        explanation: "Your judgement from what you notice, or a comparison with something else. みたい is the casual one, and needs no の after a noun.",
        examples: &[
            ex("誰もいないようです。", "だれ も いない よう です。", "There doesn't seem to be anyone here."),
            ex("まるで夢のようだ。", "まるで ゆめ の よう だ。", "It's just like a dream."),
        ],
    },
    Point {
        id: "hazu",
        title: "〜はずだ",
        meaning: "should be, I expect",
        level: 4,
        pattern: "verb / い-adjective casual form + はずだ; noun + のはずだ; な-adjective + なはずだ",
        explanation: "You expect it, for a reason you know. 〜はずがない means \"there's no way that\". It isn't advice; for that, use 〜ほうがいい.",
        examples: &[
            ex("彼はもう着いたはずです。", "かれ は もう ついた はず です。", "He should have arrived by now."),
            ex("今日、店は休みのはずだ。", "きょう、みせ は やすみ の はず だ。", "The shop should be closed today."),
        ],
    },
    Point {
        id: "kamoshirenai",
        title: "〜かもしれない",
        meaning: "might, maybe",
        level: 4,
        pattern: "casual form + かもしれない; noun / な-adjective + かもしれない (no だ)",
        explanation: "It's possible, but you aren't sure. Friends shorten it to 〜かも.",
        examples: &[
            ex("明日は雪かもしれません。", "あした は ゆき かも しれません。", "It might snow tomorrow."),
            ex("道を間違えたかもしれない。", "みち を まちがえた かも しれない。", "I might have taken the wrong road."),
        ],
    },
    Point {
        id: "deshou",
        title: "〜でしょう・〜だろう",
        meaning: "probably",
        level: 4,
        pattern: "casual form / noun / な-adjective + でしょう (polite) or だろう (casual)",
        explanation: "A fairly sure guess, common in weather forecasts. Said with a rising tone, it asks the listener to agree.",
        examples: &[
            ex("明日は晴れるでしょう。", "あした は はれる でしょう。", "It will probably be sunny tomorrow."),
            ex("彼は来ないだろう。", "かれ は こない だろう。", "He probably won't come."),
        ],
    },
    Point {
        id: "node",
        title: "〜ので",
        meaning: "because, so (gentle)",
        level: 4,
        pattern: "verb / い-adjective + ので; noun / な-adjective + なので",
        explanation: "Gives a reason more gently than 〜から, so it suits apologies and requests.",
        examples: &[
            ex("熱があるので、休みます。", "ねつ が ある ので、やすみます。", "I have a fever, so I'll take the day off."),
            ex("日曜日なので、銀行は閉まっています。", "にちようび な ので、ぎんこう は しまって います。", "It's Sunday, so the bank is closed."),
        ],
    },
    Point {
        id: "noni",
        title: "〜のに",
        meaning: "even though",
        level: 4,
        pattern: "verb / い-adjective casual form + のに; noun / な-adjective + なのに",
        explanation: "The result isn't what you'd expect, often with surprise or a complaint. For a plain \"but\", use が or けど.",
        examples: &[
            ex("薬を飲んだのに、治りません。", "くすり を のんだ のに、なおりません。", "Even though I took medicine, I'm not getting better."),
            ex("冬なのに、暖かい。", "ふゆ な のに、あたたかい。", "It's warm even though it's winter."),
        ],
    },
    Point {
        id: "temo",
        title: "〜ても",
        meaning: "even if",
        level: 4,
        pattern: "verb て-form + も; 高い → 高くても; noun / な-adjective + でも",
        explanation: "The second part holds whatever the first one is. With a question word it means \"no matter\", as in 何を食べても, \"no matter what I eat\".",
        examples: &[
            ex("雨が降っても、行きます。", "あめ が ふって も、いきます。", "I'll go even if it rains."),
            ex("高くても、買いたい。", "たかくて も、かいたい。", "Even if it's expensive, I want to buy it."),
        ],
    },
    Point {
        id: "you-ni-naru",
        title: "〜ようになる",
        meaning: "come to, become able to",
        level: 4,
        pattern: "verb dictionary form / potential form + ようになる",
        explanation: "A gradual change in what you do or can do. For adjectives and nouns, use 〜くなる and 〜になる.",
        examples: &[
            ex("日本語が話せるようになりました。", "にほんご が はなせる よう に なりました。", "I've become able to speak Japanese."),
            ex("毎朝走るようになった。", "まいあさ はしる よう に なった。", "I've come to run every morning."),
        ],
    },
    Point {
        id: "koto-ga-aru",
        title: "〜たことがある",
        meaning: "have done (before)",
        level: 4,
        pattern: "verb た-form + ことがある",
        explanation: "An experience at some time in your life. With the dictionary form, 〜ことがある means \"sometimes\" instead.",
        examples: &[
            ex("富士山に登ったことがあります。", "ふじさん に のぼった こと が あります。", "I have climbed Mount Fuji."),
            ex("寿司を食べたことがない。", "すし を たべた こと が ない。", "I've never eaten sushi."),
        ],
    },
    Point {
        id: "koto-ni-suru",
        title: "〜ことにする",
        meaning: "decide to",
        level: 4,
        pattern: "verb dictionary form / ない-form + ことにする",
        explanation: "Your own decision. For things decided by others or by circumstances, use 〜ことになる.",
        examples: &[
            ex("毎日運動することにしました。", "まいにち うんどう する こと に しました。", "I've decided to exercise every day."),
            ex("お酒を飲まないことにした。", "おさけ を のまない こと に した。", "I've decided not to drink alcohol."),
        ],
    },
    Point {
        id: "tame-ni",
        title: "〜ために",
        meaning: "in order to; for",
        level: 4,
        pattern: "verb dictionary form + ために; noun + のために",
        explanation: "A goal you are working towards, or someone or something you do it for. After a past form it means \"because of\".",
        examples: &[
            ex("家を買うために、貯金しています。", "いえ を かう ために、ちょきん して います。", "I'm saving up to buy a house."),
            ex("健康のために、毎日歩きます。", "けんこう の ために、まいにち あるきます。", "I walk every day for my health."),
        ],
    },
    Point {
        id: "sugiru",
        title: "〜すぎる",
        meaning: "too much",
        level: 4,
        pattern: "食べる → 食べすぎる; 高い → 高すぎる; 静か → 静かすぎる; いい → よすぎる",
        explanation: "More than is good. The result changes like a る-verb: 食べすぎた, 食べすぎて.",
        examples: &[
            ex("昨日、食べすぎました。", "きのう、たべ すぎました。", "I ate too much yesterday."),
            ex("この靴は大きすぎる。", "この くつ は おおき すぎる。", "These shoes are too big."),
        ],
    },
    Point {
        id: "yasui-nikui",
        title: "〜やすい・〜にくい",
        meaning: "easy to, hard to",
        level: 4,
        pattern: "verb ます-form without ます + やすい / にくい",
        explanation: "Says how easy or hard something is to do. Both change like い-adjectives: 読みやすくない, 読みやすかった.",
        examples: &[
            ex("この本は読みやすいです。", "この ほん は よみ やすい です。", "This book is easy to read."),
            ex("この漢字は覚えにくい。", "この かんじ は おぼえ にくい。", "This kanji is hard to remember."),
        ],
    },
    Point {
        id: "tari",
        title: "〜たり",
        meaning: "do things like",
        level: 4,
        pattern: "verb た-form + り, verb た-form + りする",
        explanation: "Gives a few examples of what you do, in no special order, while 〜て lists steps in order. The last verb takes り too, then する.",
        examples: &[
            ex("週末は本を読んだり、映画を見たりします。", "しゅうまつ は ほん を よんだり、えいが を みたり します。", "At weekends I do things like read books and watch films."),
            ex("子供が泣いたり笑ったりしている。", "こども が ないたり わらったり して いる。", "The child is crying one moment and laughing the next."),
        ],
    },
    Point {
        id: "shi",
        title: "〜し",
        meaning: "and what's more; for one thing",
        level: 4,
        pattern: "verb / い-adjective casual form + し; noun / な-adjective + だし",
        explanation: "Piles up facts or reasons. A single し hints that there are other reasons too.",
        examples: &[
            ex("この店は安いし、おいしい。", "この みせ は やすい し、おいしい。", "This place is cheap, and it's good too."),
            ex("今日は日曜日だし、ゆっくりしよう。", "きょう は にちようび だ し、ゆっくり しよう。", "It's Sunday, after all, so let's take it easy."),
        ],
    },
];

/// The levels that have points, easiest first.
pub const LEVELS: [u8; 2] = [5, 4];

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
