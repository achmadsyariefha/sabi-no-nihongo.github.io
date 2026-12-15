//! Verb and adjective forms (Phase 28): 食べる → 食べます, 食べない, 食べて…
//!
//! The opposite of [`crate::deinflect`]. Word classes come from the
//! dictionary, so only words found there get forms. Classes the rules don't
//! cover (愛する, 信ずる and other literary types) get none rather than
//! wrong ones.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::dict::{Dictionary, Word};
use crate::history::ReviewEvent;
use crate::model::DailyEntry;
use crate::romaji::to_hiragana;
use crate::score::{self, Score};

/// How a word conjugates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Class {
    /// る-verb (食べる).
    Ichidan,
    /// くれる: a る-verb with the command くれ.
    Kureru,
    /// う-verb (書く).
    Godan,
    /// 行く: て and た are irregular.
    Iku,
    /// ある: its negative is ない.
    Aru,
    /// くださる, なさる…: polite います, command い.
    Honorific,
    /// 問う: 問うて, 問うた.
    Tou,
    /// する.
    Suru,
    /// A noun that takes する (勉強).
    SuruNoun,
    /// 来る.
    Kuru,
    /// い-adjective (高い).
    AdjI,
    /// いい, which changes as よい.
    Ii,
    /// な-adjective (静か).
    AdjNa,
}

impl Class {
    pub(crate) fn of_pos(code: &str) -> Option<Class> {
        Some(match code {
            "v1" => Class::Ichidan,
            "v1-s" => Class::Kureru,
            "v5k-s" => Class::Iku,
            "v5r-i" => Class::Aru,
            "v5aru" => Class::Honorific,
            "v5u-s" => Class::Tou,
            "v5u" | "v5k" | "v5g" | "v5s" | "v5t" | "v5n" | "v5b" | "v5m" | "v5r" => Class::Godan,
            "vs-i" => Class::Suru,
            "vs" => Class::SuruNoun,
            "vk" => Class::Kuru,
            "adj-i" => Class::AdjI,
            "adj-ix" => Class::Ii,
            "adj-na" => Class::AdjNa,
            _ => return None,
        })
    }

    /// Its name for the learner.
    pub fn label(self) -> &'static str {
        match self {
            Class::Ichidan | Class::Kureru => "る-verb",
            Class::Godan | Class::Iku | Class::Aru | Class::Honorific | Class::Tou => "う-verb",
            Class::Suru | Class::SuruNoun => "する verb",
            Class::Kuru => "来る verb",
            Class::AdjI | Class::Ii => "い-adjective",
            Class::AdjNa => "な-adjective",
        }
    }

    /// Whether some forms break the usual pattern.
    pub fn is_irregular(self) -> bool {
        !matches!(self, Class::Ichidan | Class::Godan | Class::AdjI | Class::AdjNa)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Form {
    Polite,
    PoliteNegative,
    PolitePast,
    PoliteNegativePast,
    Negative,
    Past,
    NegativePast,
    Te,
    Want,
    Potential,
    Passive,
    Causative,
    Volitional,
    Ba,
    Tara,
    Command,
    Adverb,
    BeforeNoun,
}

impl Form {
    /// Every form, in the order they are shown.
    pub const ALL: [Form; 18] = [
        Form::Polite,
        Form::PoliteNegative,
        Form::PolitePast,
        Form::PoliteNegativePast,
        Form::Negative,
        Form::Past,
        Form::NegativePast,
        Form::Te,
        Form::Want,
        Form::Potential,
        Form::Passive,
        Form::Causative,
        Form::Volitional,
        Form::Ba,
        Form::Tara,
        Form::Command,
        Form::Adverb,
        Form::BeforeNoun,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Form::Polite => "Polite",
            Form::PoliteNegative => "Polite negative",
            Form::PolitePast => "Polite past",
            Form::PoliteNegativePast => "Polite negative past",
            Form::Negative => "Negative",
            Form::Past => "Past",
            Form::NegativePast => "Negative past",
            Form::Te => "て-form",
            Form::Want => "Want to",
            Form::Potential => "Can do",
            Form::Passive => "Passive",
            Form::Causative => "Causative",
            Form::Volitional => "Let's (casual)",
            Form::Ba => "If (ば)",
            Form::Tara => "If, when (たら)",
            Form::Command => "Command",
            Form::Adverb => "Adverb",
            Form::BeforeNoun => "Before a noun",
        }
    }

    /// The name answers are kept under in the review history (Phase 32).
    /// Saved, so never change one.
    pub fn id(self) -> &'static str {
        match self {
            Form::Polite => "polite",
            Form::PoliteNegative => "polite-negative",
            Form::PolitePast => "polite-past",
            Form::PoliteNegativePast => "polite-negative-past",
            Form::Negative => "negative",
            Form::Past => "past",
            Form::NegativePast => "negative-past",
            Form::Te => "te",
            Form::Want => "want",
            Form::Potential => "potential",
            Form::Passive => "passive",
            Form::Causative => "causative",
            Form::Volitional => "volitional",
            Form::Ba => "ba",
            Form::Tara => "tara",
            Form::Command => "command",
            Form::Adverb => "adverb",
            Form::BeforeNoun => "before-noun",
        }
    }

    pub fn from_id(id: &str) -> Option<Form> {
        Form::ALL.into_iter().find(|f| f.id() == id)
    }

    /// Taught first; the quiz starts with these.
    pub fn is_basic(self) -> bool {
        matches!(
            self,
            Form::Polite
                | Form::PoliteNegative
                | Form::PolitePast
                | Form::PoliteNegativePast
                | Form::Negative
                | Form::Past
                | Form::NegativePast
                | Form::Te
        )
    }
}

/// One form of a word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inflected {
    pub form: Form,
    /// As the word is written: 食べない.
    pub written: String,
    /// In kana: たべない.
    pub kana: String,
}

/// A word that conjugates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inflector {
    /// Dictionary form as written, without する for nouns that take it.
    written: String,
    kana: String,
    pub class: Class,
}

/// Verbs for things nobody decides to do, or that already mean "can": forms
/// such as "let's" or "can do" aren't said of them.
const NOT_BY_CHOICE: &[&str] =
    &["わかる", "できる", "みえる", "きこえる", "いる/要", "ある", "ふる/降", "はれる/晴", "くもる", "おわる/終", "はじまる", "しまる/閉", "あく"];

impl Inflector {
    /// `None` if the spelling doesn't fit the class.
    pub(crate) fn new(written: &str, kana: &str, class: Class) -> Option<Inflector> {
        let w = Inflector { written: written.to_owned(), kana: to_hiragana(kana), class };
        // Every class has a past.
        (w.inflect(&w.written, Form::Past).is_some() && w.inflect(&w.kana, Form::Past).is_some()).then_some(w)
    }

    /// The dictionary form: 食べる, 勉強する, 静か.
    pub fn written(&self) -> String {
        format!("{}{}", self.written, self.suru())
    }

    pub fn kana(&self) -> String {
        format!("{}{}", self.kana, self.suru())
    }

    fn suru(&self) -> &'static str {
        if self.class == Class::SuruNoun { "する" } else { "" }
    }

    fn by_choice(&self) -> bool {
        // いる (to need) written in kana.
        let need = self.class == Class::Godan && self.written == "いる";
        !need && !NOT_BY_CHOICE.iter().any(|w| match w.split_once('/') {
            Some((kana, kanji)) => self.kana == kana && self.written.starts_with(kanji),
            None => self.kana == *w,
        })
    }

    /// The word in `form`, or `None` if it has no such form.
    pub fn form(&self, form: Form) -> Option<Inflected> {
        use Form::*;
        if matches!(form, Want | Potential | Passive | Causative | Volitional | Command) && !self.by_choice() {
            return None;
        }
        Some(Inflected { form, written: self.inflect(&self.written, form)?, kana: self.inflect(&self.kana, form)? })
    }

    /// Every form the word has.
    pub fn forms(&self) -> Vec<Inflected> {
        Form::ALL.into_iter().filter_map(|f| self.form(f)).collect()
    }

    /// Whether `typed` (kana, romaji or as written) is the word in `form`.
    /// `None` if nothing readable was typed or there is no such form.
    pub fn check(&self, form: Form, typed: &str) -> Option<bool> {
        let right = self.form(form)?;
        let typed = typed.trim();
        if typed.is_empty() {
            return None;
        }
        if typed == right.written {
            return Some(true);
        }
        let key = crate::quiz::typed_key(typed)?;
        Some(
            key == crate::quiz::kana_key(&right.kana)
                || self.also_right(form, &right.written).iter().any(|w| w == typed)
                || self.also_right(form, &right.kana).iter().any(|k| crate::quiz::kana_key(k) == key),
        )
    }

    /// Other ways to say an adjective's negative `right`: 高くありません for
    /// 高くないです, and 静かではない for 静かじゃない, whose は is "wa" in
    /// romaji.
    fn also_right(&self, form: Form, right: &str) -> Vec<String> {
        use Form::{Negative, NegativePast, PoliteNegative, PoliteNegativePast};
        if !matches!(self.class, Class::AdjI | Class::Ii | Class::AdjNa) || !matches!(form, Negative | NegativePast | PoliteNegative | PoliteNegativePast) {
            return Vec::new();
        }
        let mut out = vec![right.to_owned()];
        for (casual, formal) in [("ないです", "ありません"), ("なかったです", "ありませんでした")] {
            if let Some(stem) = right.strip_suffix(casual) {
                out.push(format!("{stem}{formal}"));
            }
        }
        if self.class == Class::AdjNa {
            for said in out.clone() {
                if let Some((stem, end)) = said.rsplit_once("じゃ") {
                    out.extend([format!("{stem}では{end}"), format!("{stem}でわ{end}")]);
                }
            }
        }
        out
    }

    /// `base` (the word as written, or in kana) in `form`.
    fn inflect(&self, base: &str, form: Form) -> Option<String> {
        use Form::*;
        // Stems: before ます/たい, before ない, before れる/せる, before て/た.
        let (stem, i, a, te) = match self.class {
            Class::AdjNa => return na_adjective(base, form),
            Class::AdjI => return i_adjective(base, base.strip_suffix('い')?, form),
            Class::Ii => {
                let stem = match base.strip_suffix("いい").or_else(|| base.strip_suffix("よい")) {
                    Some(before) => format!("{before}よ"),
                    None => base.strip_suffix('い')?.to_owned(),
                };
                return i_adjective(base, &stem, form);
            }
            Class::Ichidan | Class::Kureru => {
                let stem = base.strip_suffix('る')?;
                return Some(match form {
                    Potential | Passive => format!("{stem}られる"),
                    Causative => format!("{stem}させる"),
                    Volitional => format!("{stem}よう"),
                    Ba => format!("{stem}れば"),
                    Command if self.class == Class::Kureru => stem.to_owned(),
                    Command => format!("{stem}ろ"),
                    _ => return shared(stem, "", "", "て", form),
                });
            }
            Class::Suru | Class::SuruNoun => {
                let stem = match self.class {
                    Class::SuruNoun => base,
                    _ => base.strip_suffix("する").or_else(|| base.strip_suffix("為る"))?,
                };
                return Some(match form {
                    Potential => format!("{stem}できる"),
                    Passive => format!("{stem}される"),
                    Causative => format!("{stem}させる"),
                    Volitional => format!("{stem}しよう"),
                    Ba => format!("{stem}すれば"),
                    Command => format!("{stem}しろ"),
                    _ => return shared(stem, "し", "し", "して", form),
                });
            }
            Class::Kuru => {
                // 来 is read き, こ or く; written out, it stays the same.
                let (stem, ki, ko, ku) = match base.strip_suffix("来る") {
                    Some(before) => (before, "来", "来", "来"),
                    None => (base.strip_suffix("くる")?, "き", "こ", "く"),
                };
                return Some(match form {
                    Potential | Passive => format!("{stem}{ko}られる"),
                    Causative => format!("{stem}{ko}させる"),
                    Volitional => format!("{stem}{ko}よう"),
                    Ba => format!("{stem}{ku}れば"),
                    Command => format!("{stem}{ko}い"),
                    _ => return shared(stem, ki, ko, &format!("{ki}て"), form),
                });
            }
            Class::Godan | Class::Iku | Class::Aru | Class::Honorific | Class::Tou => {
                let [_, i, a, e, o, te] = *GODAN.iter().find(|row| base.ends_with(row[0]))?;
                let stem = &base[..base.len() - "う".len()];
                match (self.class, form) {
                    (Class::Aru, Negative | NegativePast) => {
                        let before = ["ある", "有る", "在る"].iter().find_map(|s| base.strip_suffix(s))?;
                        return Some(format!("{before}{}", if form == Negative { "ない" } else { "なかった" }));
                    }
                    (Class::Aru | Class::Honorific, Potential | Passive | Causative | Volitional | Want) => return None,
                    (Class::Aru, Command) => return None,
                    (Class::Honorific, Command) => return Some(format!("{stem}い")),
                    (_, Potential) => return Some(format!("{stem}{e}る")),
                    (_, Passive) => return Some(format!("{stem}{a}れる")),
                    (_, Causative) => return Some(format!("{stem}{a}せる")),
                    (_, Volitional) => return Some(format!("{stem}{o}う")),
                    (_, Ba) => return Some(format!("{stem}{e}ば")),
                    (_, Command) => return Some(format!("{stem}{e}")),
                    _ => {}
                }
                match self.class {
                    Class::Honorific => (stem, "い", a, te),
                    Class::Tou => (stem, i, a, "うて"),
                    Class::Iku => match base.strip_suffix("ゆく") {
                        // ゆく borrows its て and た from いく.
                        Some(before) if matches!(form, Te | Past | Tara) => (before, i, a, "いって"),
                        _ => (stem, i, a, "って"),
                    },
                    _ => (stem, i, a, te),
                }
            }
        };
        shared(stem, i, a, te, form)
    }
}

/// う-verb endings by row: dictionary form, い-row, あ-row, え-row, お-row, て.
const GODAN: &[[&str; 6]] = &[
    ["う", "い", "わ", "え", "お", "って"],
    ["く", "き", "か", "け", "こ", "いて"],
    ["ぐ", "ぎ", "が", "げ", "ご", "いで"],
    ["す", "し", "さ", "せ", "そ", "して"],
    ["つ", "ち", "た", "て", "と", "って"],
    ["ぬ", "に", "な", "ね", "の", "んで"],
    ["ぶ", "び", "ば", "べ", "ぼ", "んで"],
    ["む", "み", "ま", "め", "も", "んで"],
    ["る", "り", "ら", "れ", "ろ", "って"],
];

/// The forms every verb builds the same way from its stems.
fn shared(stem: &str, i: &str, a: &str, te: &str, form: Form) -> Option<String> {
    let ta = if let Some(t) = te.strip_suffix('て') { format!("{t}た") } else { format!("{}だ", te.strip_suffix('で')?) };
    Some(match form {
        Form::Polite => format!("{stem}{i}ます"),
        Form::PoliteNegative => format!("{stem}{i}ません"),
        Form::PolitePast => format!("{stem}{i}ました"),
        Form::PoliteNegativePast => format!("{stem}{i}ませんでした"),
        Form::Want => format!("{stem}{i}たい"),
        Form::Negative => format!("{stem}{a}ない"),
        Form::NegativePast => format!("{stem}{a}なかった"),
        Form::Past => format!("{stem}{ta}"),
        Form::Tara => format!("{stem}{ta}ら"),
        Form::Te => format!("{stem}{te}"),
        _ => return None,
    })
}

fn i_adjective(base: &str, stem: &str, form: Form) -> Option<String> {
    Some(match form {
        Form::Polite => format!("{base}です"),
        Form::PoliteNegative => format!("{stem}くないです"),
        Form::PolitePast => format!("{stem}かったです"),
        Form::PoliteNegativePast => format!("{stem}くなかったです"),
        Form::Negative => format!("{stem}くない"),
        Form::Past => format!("{stem}かった"),
        Form::NegativePast => format!("{stem}くなかった"),
        Form::Te => format!("{stem}くて"),
        Form::Ba => format!("{stem}ければ"),
        Form::Tara => format!("{stem}かったら"),
        Form::Adverb => format!("{stem}く"),
        _ => return None,
    })
}

fn na_adjective(base: &str, form: Form) -> Option<String> {
    let end = match form {
        Form::Polite => "です",
        Form::PoliteNegative => "じゃないです",
        Form::PolitePast => "でした",
        Form::PoliteNegativePast => "じゃなかったです",
        Form::Negative => "じゃない",
        Form::Past => "だった",
        Form::NegativePast => "じゃなかった",
        Form::Te => "で",
        Form::Ba => "なら",
        Form::Tara => "だったら",
        Form::Adverb => "に",
        Form::BeforeNoun => "な",
        _ => return None,
    };
    Some(format!("{base}{end}"))
}

/// A saved word that conjugates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YourWord {
    pub id: String,
    pub meaning: String,
    pub word: Inflector,
}

/// Your verbs and adjectives, in the order of `entries`. A word counts when
/// its spelling and reading are in the dictionary; 勉強する is looked up as
/// 勉強. Words saved twice are listed once.
pub fn your_words(entries: &[DailyEntry], dict: &Dictionary) -> Vec<YourWord> {
    fn without_suru(text: &str) -> Option<&str> {
        text.strip_suffix("する").filter(|t| !t.is_empty())
    }
    let mut by_form: HashMap<&str, Vec<&Word>> = HashMap::new();
    for e in entries {
        let jp = e.japanese.trim();
        by_form.entry(jp).or_default();
        if let Some(noun) = without_suru(jp) {
            by_form.entry(noun).or_default();
        }
    }
    for w in dict.words() {
        for f in w.written.iter().chain(&w.readings) {
            if let Some(found) = by_form.get_mut(f.as_str())
                && !found.last().is_some_and(|l| std::ptr::eq(*l, w))
            {
                found.push(w);
            }
        }
    }
    let mut seen = HashSet::new();
    entries
        .iter()
        .filter_map(|e| {
            let jp = e.japanese.trim();
            let readings: Vec<String> =
                e.reading.split(['、', ',', '，', ';', '；', '/', '／']).map(|r| to_hiragana(r.trim())).filter(|r| !r.is_empty()).collect();
            let word = match pick(jp, &readings, &e.translation, &by_form[jp]) {
                Some((class, kana)) => Inflector::new(jp, &kana, class?),
                None => {
                    let noun = without_suru(jp)?;
                    let readings: Vec<String> = readings.iter().filter_map(|r| without_suru(r)).map(str::to_owned).collect();
                    let takes_suru: Vec<&Word> = by_form[noun].iter().copied().filter(|w| w.pos.iter().any(|p| p == "vs")).collect();
                    let (_, kana) = pick(noun, &readings, &e.translation, &takes_suru)?;
                    Inflector::new(noun, &kana, Class::SuruNoun)
                }
            }?;
            seen.insert((word.written(), word.kana(), word.class)).then(|| YourWord { id: e.id.clone(), meaning: e.translation.clone(), word })
        })
        .collect()
}

/// The dictionary word a saved word most likely is: its reading must match
/// if it has one; a shared meaning decides between words spelled the same,
/// then being usually written that way. Returns its class and reading.
fn pick(jp: &str, readings: &[String], meaning: &str, found: &[&Word]) -> Option<(Option<Class>, String)> {
    let parts: Vec<String> = meaning.split([';', ',', '/', '、']).map(|p| p.trim().to_lowercase()).filter(|p| !p.is_empty()).collect();
    let mut best: Option<(u8, &Word, String)> = None;
    for w in found {
        let Some(kana) = (if readings.is_empty() {
            Some(w.readings.iter().find(|r| *r == jp).map_or(w.reading(), String::as_str))
        } else {
            w.readings.iter().map(String::as_str).find(|r| readings.contains(&to_hiragana(r)))
        }) else {
            continue;
        };
        let same_meaning = w.senses.iter().flatten().any(|g| {
            let g = g.to_lowercase();
            parts.iter().any(|p| *p == g || g.strip_prefix("to ") == Some(p))
        });
        let score = u8::from(same_meaning) * 2 + u8::from(w.headword() == jp);
        if best.as_ref().is_none_or(|(s, ..)| score > *s) {
            best = Some((score, w, kana.to_owned()));
        }
    }
    best.map(|(_, w, kana)| (w.pos.iter().find_map(|p| Class::of_pos(p)), kana))
}

/// The score of every form answered so far, across all words. `history` is
/// oldest first.
pub fn scores(history: &[ReviewEvent]) -> BTreeMap<Form, Score> {
    score::scores(history, ReviewEvent::form)
}

/// A word (as its place in `words`) and the form to put it in. Any word is
/// as likely as another, but not the one at `last` again unless it is the
/// only one; of its forms, those not tried or missed lately come up more
/// often. `rand_below(n)` must return a number in `0..n`.
pub fn question(
    words: &[YourWord],
    scores: &BTreeMap<Form, Score>,
    basic_only: bool,
    last: Option<usize>,
    mut rand_below: impl FnMut(usize) -> usize,
) -> Option<(usize, Form)> {
    let mut pool: Vec<usize> = (0..words.len()).collect();
    if pool.len() > 1 {
        pool.retain(|i| Some(*i) != last);
    }
    if pool.is_empty() {
        return None;
    }
    let i = pool[rand_below(pool.len())];
    let forms: Vec<Form> = words[i].word.forms().into_iter().map(|f| f.form).filter(|f| !basic_only || f.is_basic()).collect();
    if forms.is_empty() {
        return None;
    }
    let weights: Vec<usize> = forms.iter().map(|f| scores.get(f).copied().unwrap_or_default().weight()).collect();
    Some((i, forms[score::pick_weighted(&weights, rand_below(weights.iter().sum()))?]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deinflect::{deinflect, kinds_of};
    use crate::model::EntryDraft;

    fn all(written: &str, kana: &str, class: Class) -> String {
        Inflector::new(written, kana, class).unwrap().forms().into_iter().map(|f| f.written).collect::<Vec<_>>().join(" ")
    }

    fn one(written: &str, kana: &str, class: Class, form: Form) -> Option<(String, String)> {
        Inflector::new(written, kana, class).unwrap().form(form).map(|f| (f.written, f.kana))
    }

    fn entry(id: &str, jp: &str, rd: &str, en: &str) -> DailyEntry {
        let d = EntryDraft { japanese: jp.into(), reading: rd.into(), translation: en.into(), ..Default::default() };
        d.build(None, || id.into(), "2026-12-01".parse().unwrap(), 1).unwrap()
    }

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
    fn verbs() {
        assert_eq!(
            all("食べる", "たべる", Class::Ichidan),
            "食べます 食べません 食べました 食べませんでした 食べない 食べた 食べなかった 食べて 食べたい 食べられる 食べられる 食べさせる 食べよう 食べれば 食べたら 食べろ"
        );
        assert_eq!(
            all("飲む", "のむ", Class::Godan),
            "飲みます 飲みません 飲みました 飲みませんでした 飲まない 飲んだ 飲まなかった 飲んで 飲みたい 飲める 飲まれる 飲ませる 飲もう 飲めば 飲んだら 飲め"
        );
        let past = |w: &str, k: &str| one(w, k, Class::Godan, Form::Past).unwrap().0;
        assert_eq!(
            [past("買う", "かう"), past("書く", "かく"), past("泳ぐ", "およぐ"), past("話す", "はなす"), past("待つ", "まつ")],
            ["買った", "書いた", "泳いだ", "話した", "待った"]
        );
        assert_eq!(one("買う", "かう", Class::Godan, Form::Negative).unwrap().0, "買わない");
    }

    #[test]
    fn irregular_verbs() {
        assert_eq!(
            all("勉強", "べんきょう", Class::SuruNoun),
            "勉強します 勉強しません 勉強しました 勉強しませんでした 勉強しない 勉強した 勉強しなかった 勉強して 勉強したい 勉強できる 勉強される 勉強させる 勉強しよう 勉強すれば 勉強したら 勉強しろ"
        );
        let kuru = Inflector::new("来る", "くる", Class::Kuru).unwrap();
        assert_eq!(
            kuru.forms().into_iter().map(|f| format!("{}={}", f.written, f.kana)).collect::<Vec<_>>().join(" "),
            "来ます=きます 来ません=きません 来ました=きました 来ませんでした=きませんでした 来ない=こない 来た=きた 来なかった=こなかった 来て=きて 来たい=きたい \
             来られる=こられる 来られる=こられる 来させる=こさせる 来よう=こよう 来れば=くれば 来たら=きたら 来い=こい"
        );
        assert_eq!(one("行く", "いく", Class::Iku, Form::Te).unwrap(), ("行って".into(), "いって".into()));
        assert_eq!(one("ゆく", "ゆく", Class::Iku, Form::Past).unwrap().0, "いった");
        assert_eq!(all("ある", "ある", Class::Aru), "あります ありません ありました ありませんでした ない あった なかった あって あれば あったら");
        assert_eq!(one("下さる", "くださる", Class::Honorific, Form::Polite).unwrap().0, "下さいます");
        assert_eq!(one("くれる", "くれる", Class::Kureru, Form::Command).unwrap().0, "くれ");
        assert_eq!(one("問う", "とう", Class::Tou, Form::Past).unwrap().0, "問うた");
        assert_eq!(one("分かる", "わかる", Class::Godan, Form::Potential), None);
        assert!(one("居る", "いる", Class::Ichidan, Form::Volitional).is_some());
        assert_eq!(Inflector::new("食べ", "たべ", Class::Ichidan), None);
    }

    #[test]
    fn adjectives() {
        assert_eq!(all("高い", "たかい", Class::AdjI), "高いです 高くないです 高かったです 高くなかったです 高くない 高かった 高くなかった 高くて 高ければ 高かったら 高く");
        assert_eq!(all("いい", "いい", Class::Ii), "いいです よくないです よかったです よくなかったです よくない よかった よくなかった よくて よければ よかったら よく");
        assert_eq!(one("良い", "よい", Class::Ii, Form::Past).unwrap(), ("良かった".into(), "よかった".into()));
        assert_eq!(one("かっこいい", "かっこいい", Class::Ii, Form::Negative).unwrap().0, "かっこよくない");
        assert_eq!(all("静か", "しずか", Class::AdjNa), "静かです 静かじゃないです 静かでした 静かじゃなかったです 静かじゃない 静かだった 静かじゃなかった 静かで 静かなら 静かだったら 静かに 静かな");
    }

    /// Conjugates every word in the shipped dictionary and undoes each form
    /// with the separately written rules of `deinflect`.
    #[test]
    fn agrees_with_deinflect() {
        let mut checked = 0;
        for w in shipped().words() {
            let Some((pos, class)) = w.pos.iter().find_map(|p| Class::of_pos(p).map(|c| (p.clone(), c))) else { continue };
            let Some(word) = Inflector::new(w.headword(), w.reading(), class) else {
                panic!("{} doesn't fit {class:?}", w.headword());
            };
            let kana = to_hiragana(w.reading());
            let kinds = kinds_of(&[pos]);
            for f in word.forms() {
                let exempt = match class {
                    Class::Ii | Class::Aru | Class::Honorific | Class::Kureru | Class::Tou => true,
                    Class::AdjI => matches!(f.form, Form::Polite | Form::PoliteNegative | Form::PolitePast | Form::PoliteNegativePast),
                    Class::AdjNa => matches!(f.form, Form::Te | Form::Ba),
                    _ => false,
                };
                if exempt {
                    continue;
                }
                checked += 1;
                assert!(
                    deinflect(&f.kana).iter().any(|c| c.text == kana && c.kinds & kinds != 0),
                    "{} {:?} {}",
                    w.headword(),
                    f.form,
                    f.kana
                );
            }
        }
        assert!(checked > 20_000, "{checked}");
    }

    #[test]
    fn finds_your_words() {
        let dict = shipped();
        let list = [
            entry("a", "食べる", "たべる", "to eat"),
            entry("b", "猫", "ねこ", "cat"),
            entry("c", "勉強する", "べんきょうする", "to study"),
            entry("d", "きれい", "", "pretty"),
            entry("e", "帰る", "かえる", "to go home"),
            entry("f", "変える", "かえる", "to change"),
            entry("g", "いる", "いる", "to need"),
            entry("h", "いる", "", "to be; to exist"),
            entry("i", "食べる", "タベル", "to eat"),
            entry("j", "架空語する", "", "made up"),
            entry("k", "いい", "いい", "good"),
            entry("l", "電話", "でんわ", "telephone call"),
        ];
        let found = your_words(&list, &dict);
        let got: Vec<_> = found.iter().map(|y| (y.id.as_str(), y.word.written(), y.word.class)).collect();
        let want = [
            ("a", "食べる", Class::Ichidan),
            ("c", "勉強する", Class::SuruNoun),
            ("d", "きれい", Class::AdjNa),
            ("e", "帰る", Class::Godan),
            ("f", "変える", Class::Ichidan),
            ("g", "いる", Class::Godan),
            ("h", "いる", Class::Ichidan),
            ("k", "いい", Class::Ii),
            ("l", "電話する", Class::SuruNoun),
        ];
        assert_eq!(got, want.map(|(i, w, c)| (i, w.to_owned(), c)));
    }

    #[test]
    fn checks_answers() {
        let eat = Inflector::new("食べる", "たべる", Class::Ichidan).unwrap();
        for good in ["たべなかった", "tabenakatta", " 食べなかった ", "タベナカッタ"] {
            assert_eq!(eat.check(Form::NegativePast, good), Some(true), "{good}");
        }
        assert_eq!(eat.check(Form::NegativePast, "たべない"), Some(false));
        assert_eq!(eat.check(Form::NegativePast, " "), None);
        assert_eq!(eat.check(Form::NegativePast, "xq"), None);
        assert_eq!(eat.check(Form::Adverb, "たべく"), None);
        let quiet = Inflector::new("静か", "しずか", Class::AdjNa).unwrap();
        for good in ["しずかじゃない", "shizuka dewa nai", "静かではない"] {
            assert_eq!(quiet.check(Form::Negative, good), Some(true), "{good}");
        }
        assert_eq!(quiet.check(Form::Negative, "しずかじゃないです"), Some(false), "that is the polite form");
        for good in ["しずかじゃなかったです", "静かではありませんでした", "shizuka ja arimasen deshita", "shizuka dewa nakatta desu"] {
            assert_eq!(quiet.check(Form::PoliteNegativePast, good), Some(true), "{good}");
        }
        assert_eq!(quiet.check(Form::PolitePast, "shizuka deshita"), Some(true));
        let high = Inflector::new("高い", "たかい", Class::AdjI).unwrap();
        for good in ["たかくないです", "高くありません", "takaku arimasen"] {
            assert_eq!(high.check(Form::PoliteNegative, good), Some(true), "{good}");
        }
        assert_eq!(high.check(Form::PolitePast, "takakatta desu"), Some(true));
        assert_eq!(high.check(Form::PolitePast, "たかいでした"), Some(false));
        assert_eq!(eat.check(Form::PoliteNegativePast, "tabemasen deshita"), Some(true));
    }

    #[test]
    fn asks_questions() {
        let none = BTreeMap::new();
        let dict = shipped();
        let words = your_words(&[entry("a", "食べる", "たべる", "to eat"), entry("b", "高い", "たかい", "high")], &dict);
        assert_eq!(question(&[], &none, true, None, |_| 0), None);
        assert_eq!(question(&words, &none, true, Some(0), |_| 0), Some((1, Form::Polite)));
        assert_eq!(question(&words[..1], &none, true, Some(0), |n| n - 1), Some((0, Form::Te)));
        assert_eq!(question(&words[..1], &none, false, None, |n| n - 1), Some((0, Form::Command)));

        // Of eight basic forms, one that always goes right comes up 1 in 43.
        let known = BTreeMap::from([(Form::Polite, Score { right: 5, total: 5 })]);
        let nth = |at: usize| {
            question(&words[..1], &known, true, None, |n| if n == 1 { 0 } else { assert_eq!(n, 43); at }).unwrap().1
        };
        assert_eq!((nth(0), nth(1), nth(6), nth(7)), (Form::Polite, Form::PoliteNegative, Form::PoliteNegative, Form::PolitePast));
    }

    #[test]
    fn scores_each_form() {
        for f in Form::ALL {
            assert_eq!(Form::from_id(f.id()), Some(f));
        }
        assert_eq!(Form::ALL.iter().map(|f| f.id()).collect::<HashSet<_>>().len(), Form::ALL.len());
        let ev = |id: &str, correct| ReviewEvent { at: 0, id: id.into(), correct, mode: Default::default() };
        let te = crate::history::form_event_id(Form::Te);
        let s = scores(&[ev(&te, false), ev(&te, true), ev("form:later", true), ev("word", true), ev("grammar:te-form", true)]);
        assert_eq!(s, BTreeMap::from([(Form::Te, Score { right: 1, total: 2 })]));
    }
}
