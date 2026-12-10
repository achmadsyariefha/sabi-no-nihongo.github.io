//! Kana to romaji (Hepburn, without macrons), and typed romaji back to kana.
//!
//! Long vowels stay as written (`とうきょう` → `toukyou`), which is how most
//! learners type them. `ん` before a vowel or `y` becomes `n'` so the result
//! reads back unambiguously (`きんえん` → `kin'en`). Anything that is not kana
//! is copied through unchanged.
//!
//! [`from_romaji`] reads what people type into a search box: Hepburn or
//! kunrei (`shi`/`si`, `tsu`/`tu`), `nn` or `n'` for `ん`, doubled consonants
//! for `っ`, `-` for `ー`, and macrons (`ō` → `おう`).

/// Romaji for a kana string. Katakana is treated like hiragana.
pub fn to_romaji(kana: &str) -> String {
    let chars: Vec<char> = kana.chars().map(to_hiragana_char).collect();
    let mut out = String::with_capacity(kana.len() * 2);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            'っ' => {
                // Doubles the next consonant: きって → kitte, まっちゃ → matcha.
                match chars.get(i + 1).and_then(|&n| syllable(n, chars.get(i + 2).copied())) {
                    Some((next, _)) if next.starts_with("ch") => out.push('t'),
                    Some((next, _)) => {
                        if let Some(first) = next.chars().next().filter(|f| !"aiueon".contains(*f)) {
                            out.push(first);
                        }
                    }
                    None => {}
                }
                i += 1;
            }
            'ん' => {
                out.push('n');
                let next = chars.get(i + 1).and_then(|&n| syllable(n, chars.get(i + 2).copied()));
                if next.is_some_and(|(s, _)| s.starts_with(['a', 'i', 'u', 'e', 'o', 'y'])) {
                    out.push('\'');
                }
                i += 1;
            }
            'ー' => {
                if let Some(v) = out.chars().last().filter(|v| "aiueo".contains(*v)) {
                    out.push(v);
                }
                i += 1;
            }
            _ => match syllable(c, chars.get(i + 1).copied()) {
                Some((s, used)) => {
                    out.push_str(s);
                    i += used;
                }
                None => {
                    out.push(c);
                    i += 1;
                }
            },
        }
    }
    out
}

/// Katakana letters to hiragana; everything else is returned as is.
pub fn to_hiragana(text: &str) -> String {
    text.chars().map(to_hiragana_char).collect()
}

fn to_hiragana_char(c: char) -> char {
    match c {
        'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
        _ => c,
    }
}

/// Romaji for the kana at `c`, using `next` for small-ya/yu/yo digraphs.
/// Returns the romaji and how many characters it consumed.
fn syllable(c: char, next: Option<char>) -> Option<(&'static str, usize)> {
    if let Some(n) = next
        && let Some(d) = digraph(c, n)
    {
        return Some((d, 2));
    }
    single(c).map(|s| (s, 1))
}

fn digraph(c: char, small: char) -> Option<&'static str> {
    let row = match c {
        'き' => ["kya", "kyu", "kyo"],
        'ぎ' => ["gya", "gyu", "gyo"],
        'し' => ["sha", "shu", "sho"],
        'じ' => ["ja", "ju", "jo"],
        'ち' => ["cha", "chu", "cho"],
        'ぢ' => ["ja", "ju", "jo"],
        'に' => ["nya", "nyu", "nyo"],
        'ひ' => ["hya", "hyu", "hyo"],
        'び' => ["bya", "byu", "byo"],
        'ぴ' => ["pya", "pyu", "pyo"],
        'み' => ["mya", "myu", "myo"],
        'り' => ["rya", "ryu", "ryo"],
        _ => return foreign(c, small),
    };
    match small {
        'ゃ' => Some(row[0]),
        'ゅ' => Some(row[1]),
        'ょ' => Some(row[2]),
        _ => foreign(c, small),
    }
}

/// Katakana-style combinations used in loanwords (ティ, ファ, ウェ, …).
fn foreign(c: char, small: char) -> Option<&'static str> {
    Some(match (c, small) {
        ('て', 'ぃ') => "ti",
        ('で', 'ぃ') => "di",
        ('と', 'ぅ') => "tu",
        ('ど', 'ぅ') => "du",
        ('ふ', 'ぁ') => "fa",
        ('ふ', 'ぃ') => "fi",
        ('ふ', 'ぇ') => "fe",
        ('ふ', 'ぉ') => "fo",
        ('う', 'ぃ') => "wi",
        ('う', 'ぇ') => "we",
        ('う', 'ぉ') => "wo",
        ('ゔ', 'ぁ') => "va",
        ('ゔ', 'ぃ') => "vi",
        ('ゔ', 'ぇ') => "ve",
        ('ゔ', 'ぉ') => "vo",
        ('し', 'ぇ') => "she",
        ('じ', 'ぇ') => "je",
        ('ち', 'ぇ') => "che",
        ('つ', 'ぁ') => "tsa",
        ('つ', 'ぇ') => "tse",
        ('つ', 'ぉ') => "tso",
        _ => return None,
    })
}

fn single(c: char) -> Option<&'static str> {
    Some(match c {
        'あ' => "a",
        'い' => "i",
        'う' => "u",
        'え' => "e",
        'お' => "o",
        'か' => "ka",
        'き' => "ki",
        'く' => "ku",
        'け' => "ke",
        'こ' => "ko",
        'が' => "ga",
        'ぎ' => "gi",
        'ぐ' => "gu",
        'げ' => "ge",
        'ご' => "go",
        'さ' => "sa",
        'し' => "shi",
        'す' => "su",
        'せ' => "se",
        'そ' => "so",
        'ざ' => "za",
        'じ' => "ji",
        'ず' => "zu",
        'ぜ' => "ze",
        'ぞ' => "zo",
        'た' => "ta",
        'ち' => "chi",
        'つ' => "tsu",
        'て' => "te",
        'と' => "to",
        'だ' => "da",
        'ぢ' => "ji",
        'づ' => "zu",
        'で' => "de",
        'ど' => "do",
        'な' => "na",
        'に' => "ni",
        'ぬ' => "nu",
        'ね' => "ne",
        'の' => "no",
        'は' => "ha",
        'ひ' => "hi",
        'ふ' => "fu",
        'へ' => "he",
        'ほ' => "ho",
        'ば' => "ba",
        'び' => "bi",
        'ぶ' => "bu",
        'べ' => "be",
        'ぼ' => "bo",
        'ぱ' => "pa",
        'ぴ' => "pi",
        'ぷ' => "pu",
        'ぺ' => "pe",
        'ぽ' => "po",
        'ま' => "ma",
        'み' => "mi",
        'む' => "mu",
        'め' => "me",
        'も' => "mo",
        'や' => "ya",
        'ゆ' => "yu",
        'よ' => "yo",
        'ら' => "ra",
        'り' => "ri",
        'る' => "ru",
        'れ' => "re",
        'ろ' => "ro",
        'わ' => "wa",
        'ゐ' => "i",
        'ゑ' => "e",
        'を' => "o",
        'ゔ' => "vu",
        'ぁ' => "a",
        'ぃ' => "i",
        'ぅ' => "u",
        'ぇ' => "e",
        'ぉ' => "o",
        'ゃ' => "ya",
        'ゅ' => "yu",
        'ょ' => "yo",
        'ゎ' => "wa",
        'ゕ' => "ka",
        'ゖ' => "ke",
        _ => return None,
    })
}

/// Hiragana for typed romaji, or `None` if any part of it isn't romaji
/// (so English words like `eat` are not mistaken for Japanese).
pub fn from_romaji(input: &str) -> Option<String> {
    let mut text = String::with_capacity(input.len());
    for c in input.trim().chars().flat_map(char::to_lowercase) {
        match c {
            // Macrons and circumflexes mark long vowels.
            'ā' | 'â' => text.push_str("aa"),
            'ī' | 'î' => text.push_str("ii"),
            'ū' | 'û' => text.push_str("uu"),
            'ē' | 'ê' => text.push_str("ee"),
            'ō' | 'ô' => text.push_str("ou"),
            _ => text.push(c),
        }
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() || !chars.iter().all(|c| c.is_ascii_lowercase() || matches!(c, '\'' | '-')) {
        return None;
    }
    let vowel = |c: Option<&char>| c.is_some_and(|c| "aiueo".contains(*c));
    let mut out = String::with_capacity(chars.len() * 3);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1);
        match c {
            '-' => {
                out.push('ー');
                i += 1;
                continue;
            }
            // n' and nn are ん; so is n before a consonant or at the end.
            'n' if next == Some(&'\'') => {
                out.push('ん');
                i += 2;
                continue;
            }
            // "kinnen" is きんねん and "konnyaku" こんにゃく (Hepburn); a
            // doubled n before a consonant or at the end is one ん ("honn").
            'n' if next == Some(&'n') => {
                out.push('ん');
                let before_kana = vowel(chars.get(i + 2)) || chars.get(i + 2) == Some(&'y');
                i += if before_kana { 1 } else { 2 };
                continue;
            }
            'n' if !vowel(next) && next != Some(&'y') => {
                out.push('ん');
                i += 1;
                continue;
            }
            '\'' => return None,
            // A doubled consonant (or "tch") is a small っ.
            _ if c != 'n' && !vowel(Some(&c)) && (next == Some(&c) || (c == 't' && next == Some(&'c'))) => {
                out.push('っ');
                i += 1;
                continue;
            }
            _ => {}
        }
        let (kana, used) = (1..=3)
            .rev()
            .filter(|&n| i + n <= chars.len())
            .find_map(|n| ROMAJI.iter().find(|(r, _)| r.len() == n && r.chars().eq(chars[i..i + n].iter().copied())))
            .map(|(r, k)| (*k, r.len()))?;
        out.push_str(kana);
        i += used;
    }
    Some(out)
}

/// Romaji spellings and their kana, for [`from_romaji`].
const ROMAJI: &[(&str, &str)] = &[
    ("a", "あ"), ("i", "い"), ("u", "う"), ("e", "え"), ("o", "お"),
    ("ka", "か"), ("ki", "き"), ("ku", "く"), ("ke", "け"), ("ko", "こ"),
    ("kya", "きゃ"), ("kyu", "きゅ"), ("kyo", "きょ"),
    ("ga", "が"), ("gi", "ぎ"), ("gu", "ぐ"), ("ge", "げ"), ("go", "ご"),
    ("gya", "ぎゃ"), ("gyu", "ぎゅ"), ("gyo", "ぎょ"),
    ("sa", "さ"), ("shi", "し"), ("si", "し"), ("su", "す"), ("se", "せ"), ("so", "そ"),
    ("sha", "しゃ"), ("shu", "しゅ"), ("sho", "しょ"), ("she", "しぇ"),
    ("sya", "しゃ"), ("syu", "しゅ"), ("syo", "しょ"),
    ("za", "ざ"), ("ji", "じ"), ("zi", "じ"), ("zu", "ず"), ("ze", "ぜ"), ("zo", "ぞ"),
    ("ja", "じゃ"), ("ju", "じゅ"), ("jo", "じょ"), ("je", "じぇ"),
    ("jya", "じゃ"), ("jyu", "じゅ"), ("jyo", "じょ"), ("zya", "じゃ"), ("zyu", "じゅ"), ("zyo", "じょ"),
    ("ta", "た"), ("chi", "ち"), ("ti", "ち"), ("tsu", "つ"), ("tu", "つ"), ("te", "て"), ("to", "と"),
    ("cha", "ちゃ"), ("chu", "ちゅ"), ("cho", "ちょ"), ("che", "ちぇ"),
    ("tya", "ちゃ"), ("tyu", "ちゅ"), ("tyo", "ちょ"),
    ("da", "だ"), ("di", "ぢ"), ("du", "づ"), ("de", "で"), ("do", "ど"),
    ("na", "な"), ("ni", "に"), ("nu", "ぬ"), ("ne", "ね"), ("no", "の"),
    ("nya", "にゃ"), ("nyu", "にゅ"), ("nyo", "にょ"),
    ("ha", "は"), ("hi", "ひ"), ("fu", "ふ"), ("hu", "ふ"), ("he", "へ"), ("ho", "ほ"),
    ("hya", "ひゃ"), ("hyu", "ひゅ"), ("hyo", "ひょ"),
    ("fa", "ふぁ"), ("fi", "ふぃ"), ("fe", "ふぇ"), ("fo", "ふぉ"),
    ("ba", "ば"), ("bi", "び"), ("bu", "ぶ"), ("be", "べ"), ("bo", "ぼ"),
    ("bya", "びゃ"), ("byu", "びゅ"), ("byo", "びょ"),
    ("pa", "ぱ"), ("pi", "ぴ"), ("pu", "ぷ"), ("pe", "ぺ"), ("po", "ぽ"),
    ("pya", "ぴゃ"), ("pyu", "ぴゅ"), ("pyo", "ぴょ"),
    ("ma", "ま"), ("mi", "み"), ("mu", "む"), ("me", "め"), ("mo", "も"),
    ("mya", "みゃ"), ("myu", "みゅ"), ("myo", "みょ"),
    ("ya", "や"), ("yu", "ゆ"), ("yo", "よ"),
    ("ra", "ら"), ("ri", "り"), ("ru", "る"), ("re", "れ"), ("ro", "ろ"),
    ("rya", "りゃ"), ("ryu", "りゅ"), ("ryo", "りょ"),
    ("wa", "わ"), ("wo", "を"),
    ("va", "ゔぁ"), ("vi", "ゔぃ"), ("vu", "ゔ"), ("ve", "ゔぇ"), ("vo", "ゔぉ"),
];

/// Writes each long mark `ー` as the vowel before it (`こーひー` → `こおひい`),
/// so `koohii` and `コーヒー` meet in search. Other text is kept.
pub fn fold_long_vowels(hiragana: &str) -> String {
    let mut out = String::with_capacity(hiragana.len());
    let mut last_vowel = None;
    for c in hiragana.chars() {
        if c == 'ー' {
            if let Some(v) = last_vowel {
                out.push(v);
                continue;
            }
        } else {
            last_vowel = vowel_kana(c);
        }
        out.push(c);
    }
    out
}

/// The plain vowel a kana ends in: か → あ, しゃ's ゃ → あ.
fn vowel_kana(c: char) -> Option<char> {
    let romaji = to_romaji(&c.to_string());
    match romaji.chars().last()? {
        'a' => Some('あ'),
        'i' => Some('い'),
        'u' => Some('う'),
        'e' => Some('え'),
        'o' => Some('お'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_syllables() {
        assert_eq!(to_romaji("こもれび"), "komorebi");
        assert_eq!(to_romaji("たべる"), "taberu");
        assert_eq!(to_romaji("ふじさん"), "fujisan");
        assert_eq!(to_romaji("つづく"), "tsuzuku");
    }

    #[test]
    fn digraphs_and_long_vowels() {
        assert_eq!(to_romaji("とうきょう"), "toukyou");
        assert_eq!(to_romaji("しゃしん"), "shashin");
        assert_eq!(to_romaji("じゅぎょう"), "jugyou");
        assert_eq!(to_romaji("りょこう"), "ryokou");
    }

    #[test]
    fn small_tsu_doubles_the_consonant() {
        assert_eq!(to_romaji("きって"), "kitte");
        assert_eq!(to_romaji("まっちゃ"), "matcha");
        assert_eq!(to_romaji("いっしょ"), "issho");
        assert_eq!(to_romaji("ちょっと"), "chotto");
    }

    #[test]
    fn n_before_vowels_is_marked() {
        assert_eq!(to_romaji("きんえん"), "kin'en");
        assert_eq!(to_romaji("こんや"), "kon'ya");
        assert_eq!(to_romaji("しんぶん"), "shinbun");
    }

    #[test]
    fn katakana_and_long_mark() {
        assert_eq!(to_romaji("コーヒー"), "koohii");
        assert_eq!(to_romaji("パーティー"), "paatii");
        assert_eq!(to_romaji("ファイル"), "fairu");
        assert_eq!(to_romaji("シーディープレーヤー"), "shiidiipureeyaa");
    }

    #[test]
    fn other_text_passes_through() {
        assert_eq!(to_romaji("ＣＤ"), "ＣＤ");
        assert_eq!(to_romaji("ね、ねこ"), "ne、neko");
    }

    #[test]
    fn hiragana_conversion() {
        assert_eq!(to_hiragana("カタカナ abc"), "かたかな abc");
        assert_eq!(to_hiragana("ヴ"), "ゔ");
    }

    #[test]
    fn reads_typed_romaji() {
        for (typed, kana) in [
            ("taberu", "たべる"),
            ("Taberu ", "たべる"),
            ("toukyou", "とうきょう"),
            ("tōkyō", "とうきょう"),
            ("tôkyô", "とうきょう"),
            ("shinbun", "しんぶん"),
            ("sinbun", "しんぶん"),
            ("kon'ya", "こんや"),
            ("konnyaku", "こんにゃく"),
            ("onna", "おんな"),
            ("kinnen", "きんねん"),
            ("kin'en", "きんえん"),
            ("hon", "ほん"),
            ("honn", "ほん"),
            ("kitte", "きって"),
            ("matcha", "まっちゃ"),
            ("chotto", "ちょっと"),
            ("tsuzuku", "つずく"),
            ("tuduku", "つづく"),
            ("jugyou", "じゅぎょう"),
            ("ko-hi-", "こーひー"),
            ("fairu", "ふぁいる"),
        ] {
            assert_eq!(from_romaji(typed).as_deref(), Some(kana), "{typed}");
        }
    }

    #[test]
    fn english_and_odd_text_is_not_romaji() {
        for typed in ["eat", "cat", "x", "to eat", "", "brr", "q", "1ban", "'a"] {
            assert_eq!(from_romaji(typed), None, "{typed}");
        }
    }

    #[test]
    fn romaji_round_trips() {
        for kana in ["こもれび", "しゃしん", "きんえん", "こんや", "いっしょ", "まっちゃ", "ふじさん", "じゅぎょう"] {
            assert_eq!(from_romaji(&to_romaji(kana)).as_deref(), Some(kana), "{kana}");
        }
    }

    #[test]
    fn long_marks_fold_into_vowels() {
        assert_eq!(fold_long_vowels("こーひー"), "こおひい");
        assert_eq!(fold_long_vowels("ぱーてぃー"), "ぱあてぃい");
        assert_eq!(fold_long_vowels("しゃー"), "しゃあ");
        assert_eq!(fold_long_vowels("ー"), "ー");
        assert_eq!(fold_long_vowels("たべる"), "たべる");
    }
}
