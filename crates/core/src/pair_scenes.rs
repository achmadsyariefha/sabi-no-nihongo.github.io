//! Verb pairs in context (Phase 54): a situation, and two ways to put it.
//! The quiz in [`crate::verb_pairs`] gives the particle away and asks for
//! the verb. Here both go together (ドアが開きました / ドアを開けました),
//! and what you mean decides: that something happened, or that someone did
//! it.

use crate::conjugate::Form;
use crate::score;
use crate::verb_pairs::{self, Pair, Scores};

/// What to say with one verb of the pair, and when.
#[derive(Debug, PartialEq, Eq)]
pub struct Side {
    /// The situation. It never names the answer's English.
    pub about: &'static str,
    /// The answer in English, shown afterwards.
    pub english: &'static str,
    /// How things are (〜ています) rather than what happened (〜ました).
    pub state: bool,
}

/// Something both verbs of a pair can be about.
#[derive(Debug, PartialEq, Eq)]
pub struct Scene {
    /// The pair's id.
    pub pair: &'static str,
    /// Written, and in kana.
    pub noun: (&'static str, &'static str),
    /// Said with the intransitive verb.
    pub by_itself: Side,
    /// Said with the transitive verb.
    pub done: Side,
}

/// One for each pair, in the order of [`verb_pairs::PAIRS`].
pub const SCENES: &[Scene] = &[
    Scene {
        pair: "aku-akeru",
        noun: ("ドア", "ドア"),
        by_itself: Side { about: "You are alone in the room, and the door swings open by itself.", english: "The door opened.", state: false },
        done: Side { about: "Someone asks how the cat got out. You were the one at the door.", english: "I opened the door.", state: false },
    },
    Scene {
        pair: "shimaru-shimeru",
        noun: ("店", "みせ"),
        by_itself: Side { about: "You get there just too late, with nobody left inside. Tell your friend on the phone.", english: "The shop has closed.", state: false },
        done: Side { about: "You run the shop. A friend asks why you are home early today.", english: "I closed the shop.", state: false },
    },
    Scene {
        pair: "hajimaru-hajimeru",
        noun: ("会議", "かいぎ"),
        by_itself: Side { about: "You are in the corridor and hear the meeting room go quiet. Tell the person beside you.", english: "The meeting has started.", state: false },
        done: Side { about: "You are in charge, and you didn't wait for the people who were late. Tell your boss.", english: "I started the meeting.", state: false },
    },
    Scene {
        pair: "owaru-oeru",
        noun: ("仕事", "しごと"),
        by_itself: Side { about: "It's six o'clock, and the working day is over.", english: "Work is over.", state: false },
        done: Side { about: "You stayed late and got through everything on your desk. Report it.", english: "I finished the work.", state: false },
    },
    Scene {
        pair: "tsuku-tsukeru",
        noun: ("電気", "でんき"),
        by_itself: Side { about: "You come home and see from the street that your window is bright.", english: "The light is on.", state: true },
        done: Side { about: "It was getting dark, so you pressed the switch.", english: "I turned on the light.", state: false },
    },
    Scene {
        pair: "kieru-kesu",
        noun: ("火", "ひ"),
        by_itself: Side { about: "You were enjoying the candle, and then the wind came in.", english: "The flame went out.", state: false },
        done: Side { about: "You have finished cooking. Tell your family you saw to the stove.", english: "I put out the flame.", state: false },
    },
    Scene {
        pair: "hairu-ireru",
        noun: ("氷", "こおり"),
        by_itself: Side { about: "You look into your glass and say what you see.", english: "There is ice in it.", state: true },
        done: Side { about: "Your drink was warm, so you did something about it.", english: "I put ice in it.", state: false },
    },
    Scene {
        pair: "deru-dasu",
        noun: ("宿題", "しゅくだい"),
        by_itself: Side { about: "The lesson ends with work for everyone to do at home.", english: "We were given homework.", state: false },
        done: Side { about: "Your teacher can't find your work, but you gave it to her on Monday.", english: "I handed in my homework.", state: false },
    },
    Scene {
        pair: "ochiru-otosu",
        noun: ("財布", "さいふ"),
        by_itself: Side { about: "You see a wallet on the ground, with nobody near it.", english: "There is a wallet on the ground.", state: true },
        done: Side { about: "You are at the police box, because yours is gone.", english: "I dropped my wallet.", state: false },
    },
    Scene {
        pair: "okiru-okosu",
        noun: ("子ども", "こども"),
        by_itself: Side { about: "You hear small feet upstairs. Tell your partner it's no use being quiet now.", english: "The children woke up.", state: false },
        done: Side { about: "It was time for school and they were fast asleep, so you went in.", english: "I woke the children.", state: false },
    },
    Scene {
        pair: "kowareru-kowasu",
        noun: ("カメラ", "カメラ"),
        by_itself: Side { about: "You did nothing unusual, but it won't turn on any more.", english: "The camera broke.", state: false },
        done: Side { about: "You sat on your friend's camera. Own up.", english: "I broke the camera.", state: false },
    },
    Scene {
        pair: "tomaru-tomeru",
        noun: ("車", "くるま"),
        by_itself: Side { about: "You are watching the road. The engine of the one in front has died.", english: "The car stopped.", state: false },
        done: Side { about: "You left yours behind the station and walked. Say what you did there.", english: "I parked the car.", state: false },
    },
    Scene {
        pair: "kawaru-kaeru",
        noun: ("予定", "よてい"),
        by_itself: Side { about: "The typhoon came, so everything is on another day now.", english: "The plan has changed.", state: false },
        done: Side { about: "You didn't like it, so you made a new one. Tell the group it was you.", english: "I changed the plan.", state: false },
    },
    Scene {
        pair: "kimaru-kimeru",
        noun: ("場所", "ばしょ"),
        by_itself: Side { about: "Everyone has talked for an hour, and at last there is an answer.", english: "The place has been decided.", state: false },
        done: Side { about: "They left it up to you where to meet. Tell them your choice is made.", english: "I decided on the place.", state: false },
    },
    Scene {
        pair: "atsumaru-atsumeru",
        noun: ("お金", "おかね"),
        by_itself: Side { about: "People were kind, and there is more in the box than anyone hoped.", english: "The money came in.", state: false },
        done: Side { about: "You went from door to door with a box for the school.", english: "I collected money.", state: false },
    },
    Scene {
        pair: "agaru-ageru",
        noun: ("値段", "ねだん"),
        by_itself: Side { about: "You are a customer, and your usual bread costs more today.", english: "The price has gone up.", state: false },
        done: Side { about: "You own the bakery. Say what you did when flour became dear.", english: "I raised the price.", state: false },
    },
    Scene {
        pair: "sagaru-sageru",
        noun: ("温度", "おんど"),
        by_itself: Side { about: "The sun has set, and you look at the thermometer outside.", english: "The temperature has dropped.", state: false },
        done: Side { about: "The room was too hot, so you pressed a button on the air conditioner.", english: "I lowered the temperature.", state: false },
    },
    Scene {
        pair: "mitsukaru-mitsukeru",
        noun: ("鍵", "かぎ"),
        by_itself: Side { about: "You had given up, but the station rang: somebody handed it in. Give your family the news.", english: "The key turned up.", state: false },
        done: Side { about: "Your friend had lost it. You searched the whole park, and you are proud.", english: "I found the key.", state: false },
    },
    Scene {
        pair: "tsuzuku-tsuzukeru",
        noun: ("話", "はなし"),
        by_itself: Side { about: "The speaker began two hours ago, and you are still in your seat.", english: "The talk is still going on.", state: true },
        done: Side { about: "The phone rang while you were speaking. Say what you did after the call.", english: "I went on talking.", state: false },
    },
    Scene {
        pair: "naoru-naosu",
        noun: ("自転車", "じてんしゃ"),
        by_itself: Side { about: "The repair shop rings: you can ride again.", english: "The bicycle is fixed.", state: false },
        done: Side { about: "You spent Sunday in the garage with your tools.", english: "I fixed the bicycle.", state: false },
    },
    Scene {
        pair: "nokoru-nokosu",
        noun: ("ご飯", "ごはん"),
        by_itself: Side { about: "Everyone is full, and you look into the pot.", english: "There is rice left.", state: true },
        done: Side { about: "It was too much for you. Say sorry to the cook.", english: "I left some rice.", state: false },
    },
    Scene {
        pair: "wareru-waru",
        noun: ("お皿", "おさら"),
        by_itself: Side { about: "There was an earthquake, and you tell someone about your kitchen.", english: "A plate broke.", state: false },
        done: Side { about: "You were washing up and weren't careful. Own up.", english: "I broke a plate.", state: false },
    },
    Scene {
        pair: "yogoreru-yogosu",
        noun: ("服", "ふく"),
        by_itself: Side { about: "A car went through a puddle right beside you.", english: "My clothes got dirty.", state: false },
        done: Side { about: "You borrowed them from your sister and spilled coffee. Own up.", english: "I got the clothes dirty.", state: false },
    },
    Scene {
        pair: "taoreru-taosu",
        noun: ("自転車", "じてんしゃ"),
        by_itself: Side { about: "It was windy all night. You look out of the window in the morning.", english: "The bicycle has fallen over.", state: true },
        done: Side { about: "You walked into somebody's. Tell the owner it was you.", english: "I knocked the bicycle over.", state: false },
    },
    Scene {
        pair: "todoku-todokeru",
        noun: ("荷物", "にもつ"),
        by_itself: Side { about: "The doorbell rang, and what you ordered is here.", english: "The parcel has arrived.", state: false },
        done: Side { about: "You are the courier. Report to your office.", english: "I delivered the parcel.", state: false },
    },
    Scene {
        pair: "narabu-naraberu",
        noun: ("椅子", "いす"),
        by_itself: Side { about: "You walk into the hall and describe it: neat rows, all empty.", english: "The chairs are in rows.", state: true },
        done: Side { about: "The concert is tonight. Say how you got the hall ready.", english: "I set out the chairs.", state: false },
    },
    Scene {
        pair: "fueru-fuyasu",
        noun: ("仕事", "しごと"),
        by_itself: Side { about: "Two people left the office, and now you are always busy.", english: "My work has increased.", state: false },
        done: Side { about: "You wanted to earn more, so you asked for extra days.", english: "I took on more work.", state: false },
    },
    Scene {
        pair: "heru-herasu",
        noun: ("体重", "たいじゅう"),
        by_itself: Side { about: "You were ill for a week, and then you stepped on the scales.", english: "My weight has gone down.", state: false },
        done: Side { about: "You wanted to be lighter, so you ran every morning.", english: "I brought my weight down.", state: false },
    },
    Scene {
        pair: "waku-wakasu",
        noun: ("お湯", "おゆ"),
        by_itself: Side { about: "The kettle is whistling in the kitchen.", english: "The water has boiled.", state: false },
        done: Side { about: "Guests were coming, so you put the kettle on.", english: "I boiled water.", state: false },
    },
    Scene {
        pair: "kawaku-kawakasu",
        noun: ("髪", "かみ"),
        by_itself: Side { about: "You sat in the sun after your swim, and now it isn't wet any more.", english: "My hair dried.", state: false },
        done: Side { about: "You were in a hurry after your bath, so you used a hairdryer.", english: "I dried my hair.", state: false },
    },
    Scene {
        pair: "hieru-hiyasu",
        noun: ("ビール", "ビール"),
        by_itself: Side { about: "You open the fridge and touch a bottle.", english: "The beer is cold.", state: true },
        done: Side { about: "Friends are coming tonight. Say what you did about the drinks this morning.", english: "I chilled the beer.", state: false },
    },
    Scene {
        pair: "sodatsu-sodateru",
        noun: ("トマト", "トマト"),
        by_itself: Side { about: "There was plenty of sun and rain this year. You look at the garden.", english: "The tomatoes grew.", state: false },
        done: Side { about: "Someone asks which shop they are from. They are your own work.", english: "I grew the tomatoes.", state: false },
    },
    Scene {
        pair: "tsutawaru-tsutaeru",
        noun: ("気持ち", "きもち"),
        by_itself: Side { about: "You couldn't find the words, but your friend understood.", english: "My feelings got across.", state: false },
        done: Side { about: "You were shy for a year, but today you said it.", english: "I told them how I feel.", state: false },
    },
    Scene {
        pair: "mawaru-mawasu",
        noun: ("鍵", "かぎ"),
        by_itself: Side { about: "It was stuck in the lock, and then suddenly it wasn't.", english: "The key turned.", state: false },
        done: Side { about: "Explain step by step how you got in: first you put it in the lock, and then?", english: "I turned the key.", state: false },
    },
    Scene {
        pair: "modoru-modosu",
        noun: ("本", "ほん"),
        by_itself: Side { about: "It was missing from the library. Today it is there, and nobody knows why.", english: "The book is back.", state: false },
        done: Side { about: "You had finished reading, so you went to the shelf.", english: "I put the book back.", state: false },
    },
    Scene {
        pair: "kireru-kiru",
        noun: ("電話", "でんわ"),
        by_itself: Side { about: "You were in the middle of a sentence, and the line went dead.", english: "The call was cut off.", state: false },
        done: Side { about: "You had said goodbye, so you pressed the red button.", english: "I hung up.", state: false },
    },
    Scene {
        pair: "yakeru-yaku",
        noun: ("パン", "パン"),
        by_itself: Side { about: "You are only a guest. The oven bell rings, and the kitchen smells good.", english: "The bread is baked.", state: false },
        done: Side { about: "You got up early to make something for your friends.", english: "I baked bread.", state: false },
    },
    Scene {
        pair: "katazuku-katazukeru",
        noun: ("部屋", "へや"),
        by_itself: Side { about: "You come home, and there is nothing on the floor any more.", english: "The room is tidy.", state: false },
        done: Side { about: "Your mother asks what you did all morning.", english: "I tidied the room.", state: false },
    },
    Scene {
        pair: "tasukaru-tasukeru",
        noun: ("犬", "いぬ"),
        by_itself: Side { about: "It fell in the river, but it's safe now. Give everyone the good news.", english: "The dog was saved.", state: false },
        done: Side { about: "It fell in the river, and you jumped in.", english: "I saved the dog.", state: false },
    },
];

pub fn scene_of(pair: &Pair) -> Option<&'static Scene> {
    SCENES.iter().find(|s| s.pair == pair.id)
}

/// `ドアが開きました。` and its kana, words apart.
pub type Phrase = (String, String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub pair: &'static Pair,
    /// Whether the transitive verb is right.
    pub transitive: bool,
    pub about: &'static str,
    pub english: &'static str,
    pub options: [Phrase; 2],
    pub answer: usize,
}

impl Question {
    /// What decides it, shown after answering.
    pub fn why(&self) -> &'static str {
        if self.transitive {
            "You say what someone did, so を and the verb for doing it."
        } else {
            "You say what happened or how it is, not who did it, so が and the verb for what happens by itself."
        }
    }
}

/// `noun` with one of the pair's verbs.
fn phrase(scene: &Scene, pair: &Pair, transitive: bool, state: bool) -> Option<Phrase> {
    let verb = pair.verb(transitive);
    let form = verb.inflector()?.form(if state { Form::Te } else { Form::PolitePast })?;
    let particle = verb.particle(pair);
    let (written, kana) = scene.noun;
    let end = if state { ("います。", " います。") } else { ("。", "。") };
    Some((format!("{written}{particle}{}{}", form.written, end.0), format!("{kana} {particle} {}{}", form.kana, end.1)))
}

/// The question where `pair`'s transitive verb, or the other, is right.
pub fn ask(pair: &'static Pair, transitive: bool, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let scene = scene_of(pair)?;
    let side = if transitive { &scene.done } else { &scene.by_itself };
    let right = phrase(scene, pair, transitive, side.state)?;
    let wrong = phrase(scene, pair, !transitive, side.state)?;
    let answer = rand_below(2);
    let options = if answer == 0 { [right, wrong] } else { [wrong, right] };
    Some(Question { pair, transitive, about: side.about, english: side.english, options, answer })
}

/// The next question, its pair picked as in the other quiz (their scores are
/// shared).
pub fn question(scores: &Scores, last: Option<&str>, mut rand_below: impl FnMut(usize) -> usize) -> Option<Question> {
    let pool: Vec<&'static Pair> = verb_pairs::PAIRS.iter().filter(|p| Some(p.id) != last).collect();
    let weights: Vec<usize> = pool.iter().map(|p| scores.get(p.id).copied().unwrap_or_default().weight()).collect();
    let pair = pool[score::pick_weighted(&weights, rand_below(weights.iter().sum()))?];
    let transitive = rand_below(2) == 1;
    ask(pair, transitive, rand_below)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::Score;
    use crate::verb_pairs::{PAIRS, pair_by_id};

    #[test]
    fn every_pair_has_a_scene() {
        assert_eq!(SCENES.iter().map(|s| s.pair).collect::<Vec<_>>(), PAIRS.iter().map(|p| p.id).collect::<Vec<_>>());
        for p in PAIRS {
            for transitive in [false, true] {
                let q = ask(p, transitive, |_| 1).unwrap();
                assert_ne!(q.options[0], q.options[1]);
                let (text, reading) = &q.options[q.answer];
                assert!(text.contains(if transitive { "を" } else { "が" }), "{text}");
                for (text, reading) in &q.options {
                    assert!(crate::furigana::align(text, reading).is_some(), "{text} {reading}");
                }
                assert!(!reading.chars().any(crate::kanji::is_kanji), "{reading}");
                assert!(q.about.ends_with(['.', '?']) && q.english.ends_with('.'), "{q:?}");
                assert!(!q.about.contains(q.english.trim_end_matches('.')), "{} gives it away", q.about);
            }
        }
    }

    #[test]
    fn asks_what_you_mean() {
        let door = pair_by_id("aku-akeru").unwrap();
        let q = ask(door, true, |_| 0).unwrap();
        assert_eq!(q.options, [
            ("ドアを開けました。".to_owned(), "ドア を あけました。".to_owned()),
            ("ドアが開きました。".to_owned(), "ドア が あきました。".to_owned()),
        ]);
        assert!(q.why().contains('を'));
        let light = ask(pair_by_id("tsuku-tsukeru").unwrap(), false, |_| 0).unwrap();
        assert_eq!(light.options[0].0, "電気がついています。", "how things are");
        assert_eq!(light.options[1].0, "電気をつけています。");
    }

    #[test]
    fn weak_pairs_come_first() {
        let mut s = Scores::new();
        let first = PAIRS[0].id;
        assert_eq!(question(&s, None, |_| 0).unwrap().pair.id, first);
        assert_ne!(question(&s, Some(first), |_| 0).unwrap().pair.id, first);
        s.insert(first, Score { right: 5, total: 5 });
        assert_eq!(question(&s, None, |k| if k == 2 { 0 } else { 1 }).unwrap().pair.id, PAIRS[1].id);
    }
}
