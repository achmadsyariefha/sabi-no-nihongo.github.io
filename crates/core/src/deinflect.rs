//! Finds the dictionary form behind an inflected word: 食べなかった → 食べる.
//!
//! Each rule swaps an ending (`なかった` is not one rule but two: `かった` →
//! `い`, then `ない` → `る`). A rule only applies when the text it works on
//! can be the kind of word it expects: `ない` → `る` needs an adjective-like
//! form, which is what `かった` → `い` produces. Candidates are only guesses;
//! [`crate::dict::Dictionary`] keeps the ones that are real words of the
//! right type.

/// Kinds of word a candidate can be, as bits.
pub mod kind {
    /// Ichidan verb (食べる).
    pub const V1: u16 = 1;
    /// Godan verb (書く).
    pub const V5: u16 = 1 << 1;
    /// 来る.
    pub const VK: u16 = 1 << 2;
    /// する.
    pub const VS: u16 = 1 << 3;
    /// i-adjective (高い), and forms that inflect like one (食べない, 食べたい).
    pub const ADJ_I: u16 = 1 << 4;
    /// Polite ます form.
    pub const MASU: u16 = 1 << 5;
    /// て form.
    pub const TE: u16 = 1 << 6;
    /// Plain past (た form).
    pub const PAST: u16 = 1 << 7;
    /// Noun or na-adjective, before だ, です, な or に.
    pub const NOUN: u16 = 1 << 8;
    /// Noun that takes する (勉強).
    pub const SURU_NOUN: u16 = 1 << 9;
    /// Anything: what the typed text is before any rule.
    pub const ANY: u16 = u16::MAX;
}

use kind::*;

/// A possible dictionary form of the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The guessed dictionary form, in hiragana where the input was kana.
    pub text: String,
    /// Which kinds of word it must be ([`kind`] bits).
    pub kinds: u16,
    /// What was undone, from the dictionary form outward: `["negative", "past"]`.
    pub reasons: Vec<&'static str>,
}

/// The kinds of word a JMdict part-of-speech list allows.
pub fn kinds_of(pos: &[String]) -> u16 {
    pos.iter().fold(0, |acc, p| {
        acc | match p.as_str() {
            "v1" | "v1-s" => V1,
            p if p.starts_with("v5") => V5,
            "vk" => VK,
            "vs-i" | "vs-s" => VS,
            "vs" => SURU_NOUN | NOUN,
            "adj-i" | "adj-ix" => ADJ_I,
            "adj-na" | "adj-no" => NOUN,
            p if p == "n" || p.starts_with("n-") || p == "pn" => NOUN,
            _ => 0,
        }
    })
}

/// Most rules undone in a row; real words rarely stack more.
const MAX_DEPTH: usize = 6;

/// Every way `text` could be an inflected form, without `text` itself.
/// Kana should be hiragana.
pub fn deinflect(text: &str) -> Vec<Candidate> {
    let rules = RULES.get_or_init(rules);
    let mut out: Vec<Candidate> = Vec::new();
    let mut frontier = vec![Candidate { text: text.to_owned(), kinds: ANY, reasons: Vec::new() }];
    for _ in 0..MAX_DEPTH {
        let mut next = Vec::new();
        for cand in &frontier {
            for rule in rules {
                if cand.kinds & rule.kinds_in == 0 || !cand.text.ends_with(rule.from) {
                    continue;
                }
                let stem = &cand.text[..cand.text.len() - rule.from.len()];
                if stem.is_empty() && rule.to.is_empty() {
                    continue;
                }
                let text = format!("{stem}{}", rule.to);
                if text == cand.text {
                    continue;
                }
                let mut reasons = vec![rule.reason];
                reasons.extend(&cand.reasons);
                let found = Candidate { text, kinds: rule.kinds_out, reasons };
                if !out.iter().any(|c| c.text == found.text && c.kinds == found.kinds) {
                    out.push(found.clone());
                    next.push(found);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    out
}

struct Rule {
    from: &'static str,
    to: &'static str,
    /// What the inflected text must be able to be.
    kinds_in: u16,
    /// What the result must be.
    kinds_out: u16,
    reason: &'static str,
}

/// Godan endings by row: dictionary form, i-row, a-row, e-row, o-row, て, た.
const GODAN: &[[&str; 7]] = &[
    ["う", "い", "わ", "え", "お", "って", "った"],
    ["く", "き", "か", "け", "こ", "いて", "いた"],
    ["ぐ", "ぎ", "が", "げ", "ご", "いで", "いだ"],
    ["す", "し", "さ", "せ", "そ", "して", "した"],
    ["つ", "ち", "た", "て", "と", "って", "った"],
    ["ぬ", "に", "な", "ね", "の", "んで", "んだ"],
    ["ぶ", "び", "ば", "べ", "ぼ", "んで", "んだ"],
    ["む", "み", "ま", "め", "も", "んで", "んだ"],
    ["る", "り", "ら", "れ", "ろ", "って", "った"],
];

static RULES: std::sync::OnceLock<Vec<Rule>> = std::sync::OnceLock::new();

/// Godan endings are built from [`GODAN`] once and kept for the whole run.
fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// The rule table: a few hundred entries, built on first use.
fn rules() -> Vec<Rule> {
    let mut r = Vec::with_capacity(320);
    let mut add = |from: &'static str, to: &'static str, kinds_in: u16, kinds_out: u16, reason: &'static str| {
        r.push(Rule { from, to, kinds_in, kinds_out, reason });
    };

    // Forms built on other forms.
    add("ました", "ます", ANY, MASU, "past");
    add("ません", "ます", ANY, MASU, "negative");
    add("ませんでした", "ます", ANY, MASU, "negative past");
    add("ましょう", "ます", ANY, MASU, "let's");
    add("たら", "た", ANY, PAST, "if/when (たら)");
    add("だら", "だ", ANY, PAST, "if/when (たら)");
    add("たり", "た", ANY, PAST, "things like (たり)");
    add("だり", "だ", ANY, PAST, "things like (たり)");
    add("ている", "て", V1, TE, "ongoing (ている)");
    add("でいる", "で", V1, TE, "ongoing (ている)");
    add("てる", "て", V1, TE, "ongoing (ている)");
    add("でる", "で", V1, TE, "ongoing (ている)");
    add("てしまう", "て", V5, TE, "finished (てしまう)");
    add("でしまう", "で", V5, TE, "finished (てしまう)");
    add("ちゃう", "て", V5, TE, "finished (てしまう)");
    add("じゃう", "で", V5, TE, "finished (てしまう)");
    add("てください", "て", ANY, TE, "please (てください)");
    add("でください", "で", ANY, TE, "please (てください)");

    // Ichidan verbs; 来る written with kanji (来た, 来ない) inflects the same.
    let v1 = V1 | VK;
    add("ます", "る", MASU, v1, "polite");
    add("たい", "る", ADJ_I, v1, "want to");
    add("ない", "る", ADJ_I, v1, "negative");
    add("た", "る", PAST, v1, "past");
    add("て", "る", TE, v1, "te-form");
    add("られる", "る", V1, v1, "passive or potential");
    add("れる", "る", V1, v1, "potential");
    add("させる", "る", V1, v1, "causative");
    add("すぎる", "る", V1, v1, "too much");
    add("ろ", "る", ANY, v1, "command");
    add("よう", "る", ANY, v1, "let's / will");
    add("れば", "る", ANY, v1, "if (ば)");
    add("ず", "る", ANY, v1, "without");

    // Godan verbs.
    for row in GODAN {
        let [u, i, a, e, o, te, ta] = *row;
        add(leak(format!("{i}ます")), u, MASU, V5, "polite");
        add(leak(format!("{i}たい")), u, ADJ_I, V5, "want to");
        add(leak(format!("{i}すぎる")), u, V1, V5, "too much");
        add(leak(format!("{a}ない")), u, ADJ_I, V5, "negative");
        add(leak(format!("{a}ず")), u, ANY, V5, "without");
        add(ta, u, PAST, V5, "past");
        add(te, u, TE, V5, "te-form");
        add(leak(format!("{a}れる")), u, V1, V5, "passive");
        add(leak(format!("{a}せる")), u, V1, V5, "causative");
        add(leak(format!("{e}る")), u, V1, V5, "potential");
        add(e, u, ANY, V5, "command");
        add(leak(format!("{o}う")), u, ANY, V5, "let's / will");
        add(leak(format!("{e}ば")), u, ANY, V5, "if (ば)");
    }
    // 行く is the one godan verb with an irregular て and た.
    add("いって", "いく", TE, V5, "te-form");
    add("いった", "いく", PAST, V5, "past");
    add("行って", "行く", TE, V5, "te-form");
    add("行った", "行く", PAST, V5, "past");

    // 来る in kana.
    for (from, kinds_in, reason) in [
        ("きます", MASU, "polite"),
        ("きたい", ADJ_I, "want to"),
        ("こない", ADJ_I, "negative"),
        ("きた", PAST, "past"),
        ("きて", TE, "te-form"),
        ("こられる", V1, "passive or potential"),
        ("こさせる", V1, "causative"),
        ("こい", ANY, "command"),
        ("こよう", ANY, "let's / will"),
        ("くれば", ANY, "if (ば)"),
    ] {
        add(from, "くる", kinds_in, VK, reason);
    }

    // する, and nouns that take it (勉強した → 勉強).
    for (from, kinds_in, reason) in [
        ("します", MASU, "polite"),
        ("したい", ADJ_I, "want to"),
        ("しない", ADJ_I, "negative"),
        ("した", PAST, "past"),
        ("して", TE, "te-form"),
        ("される", V1, "passive"),
        ("させる", V1, "causative"),
        ("できる", V1, "can do"),
        ("しろ", ANY, "command"),
        ("しよう", ANY, "let's / will"),
        ("すれば", ANY, "if (ば)"),
        ("せず", ANY, "without"),
        ("する", ANY, "with する"),
    ] {
        if from != "する" {
            add(from, "する", kinds_in, VS, reason);
        }
        add(from, "", kinds_in, SURU_NOUN, reason);
    }

    // i-adjectives, and forms like 食べない that inflect as one.
    add("かった", "い", PAST, ADJ_I, "past");
    add("くない", "い", ADJ_I, ADJ_I, "negative");
    add("くて", "い", TE, ADJ_I, "te-form");
    add("く", "い", ANY, ADJ_I, "adverb");
    add("ければ", "い", ANY, ADJ_I, "if (ば)");
    add("さ", "い", ANY, ADJ_I, "-ness");
    add("そう", "い", ANY, ADJ_I, "looks");
    add("すぎる", "い", V1, ADJ_I, "too much");
    add("くなる", "い", V5, ADJ_I, "becomes");

    // Nouns and na-adjectives with the copula.
    for (from, reason) in [
        ("だ", "is"),
        ("です", "is (polite)"),
        ("だった", "was"),
        ("でした", "was (polite)"),
        ("じゃない", "is not"),
        ("ではない", "is not"),
        ("じゃなかった", "was not"),
        ("ではなかった", "was not"),
        ("な", "before a noun"),
        ("に", "adverb"),
    ] {
        add(from, "", ANY, NOUN, reason);
    }

    r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `text` can be undone to `base` of kind `kinds`, and how.
    fn finds(text: &str, base: &str, kinds: u16) -> Option<Vec<&'static str>> {
        deinflect(text).into_iter().find(|c| c.text == base && c.kinds & kinds != 0).map(|c| c.reasons)
    }

    #[test]
    fn verbs() {
        assert_eq!(finds("食べた", "食べる", V1), Some(vec!["past"]));
        assert_eq!(finds("たべた", "たべる", V1), Some(vec!["past"]));
        assert_eq!(finds("食べなかった", "食べる", V1), Some(vec!["negative", "past"]));
        assert_eq!(finds("食べています", "食べる", V1), Some(vec!["te-form", "ongoing (ている)", "polite"]));
        assert_eq!(finds("食べさせられなかった", "食べる", V1), Some(vec!["causative", "passive or potential", "negative", "past"]));
        assert_eq!(finds("書いた", "書く", V5), Some(vec!["past"]));
        assert_eq!(finds("書けない", "書く", V5), Some(vec!["potential", "negative"]));
        assert_eq!(finds("飲みました", "飲む", V5), Some(vec!["polite", "past"]));
        assert_eq!(finds("読んで", "読む", V5), Some(vec!["te-form"]));
        assert_eq!(finds("泳いだ", "泳ぐ", V5), Some(vec!["past"]));
        assert_eq!(finds("話そう", "話す", V5), Some(vec!["let's / will"]));
        assert_eq!(finds("行った", "行く", V5), Some(vec!["past"]));
        assert_eq!(finds("買ってしまった", "買う", V5), Some(vec!["te-form", "finished (てしまう)", "past"]));
        assert_eq!(finds("飲みたくない", "飲む", V5), Some(vec!["want to", "negative"]));
    }

    #[test]
    fn irregular_verbs_and_suru_nouns() {
        assert_eq!(finds("きた", "くる", VK), Some(vec!["past"]));
        assert_eq!(finds("来た", "来る", VK), Some(vec!["past"]));
        assert_eq!(finds("こない", "くる", VK), Some(vec!["negative"]));
        assert_eq!(finds("しました", "する", VS), Some(vec!["polite", "past"]));
        assert_eq!(finds("勉強した", "勉強", SURU_NOUN), Some(vec!["past"]));
        assert_eq!(finds("勉強する", "勉強", SURU_NOUN), Some(vec!["with する"]));
    }

    #[test]
    fn adjectives_and_copula() {
        assert_eq!(finds("高かった", "高い", ADJ_I), Some(vec!["past"]));
        assert_eq!(finds("高くない", "高い", ADJ_I), Some(vec!["negative"]));
        assert_eq!(finds("高くなかった", "高い", ADJ_I), Some(vec!["negative", "past"]));
        assert_eq!(finds("おいしそう", "おいしい", ADJ_I), Some(vec!["looks"]));
        assert_eq!(finds("静かな", "静か", NOUN), Some(vec!["before a noun"]));
        assert_eq!(finds("学生でした", "学生", NOUN), Some(vec!["was (polite)"]));
    }

    #[test]
    fn rules_check_the_kind_of_word() {
        // 食べた is not "食べ" + godan た; only the ichidan reading exists.
        assert!(deinflect("食べた").iter().all(|c| c.text != "食べつ"));
        // ない → る needs an adjective-like form; a bare た form isn't one.
        assert_eq!(finds("たべた", "たべなる", V1), None);
        assert!(deinflect("").is_empty());
    }

    #[test]
    fn reads_part_of_speech_codes() {
        let pos = |codes: &[&str]| kinds_of(&codes.iter().map(|c| c.to_string()).collect::<Vec<_>>());
        assert_eq!(pos(&["v1", "vt"]), V1);
        assert_eq!(pos(&["v5k-s", "vi"]), V5);
        assert_eq!(pos(&["n", "vs", "vt"]), NOUN | SURU_NOUN);
        assert_eq!(pos(&["adj-i"]), ADJ_I);
        assert_eq!(pos(&["adj-na", "n"]), NOUN);
        assert_eq!(pos(&["exp"]), 0);
    }
}
