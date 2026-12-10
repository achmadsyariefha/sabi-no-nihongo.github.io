//! Kana to romaji (Hepburn, without macrons).
//!
//! Long vowels stay as written (`とうきょう` → `toukyou`), which is how most
//! learners type them. `ん` before a vowel or `y` becomes `n'` so the result
//! reads back unambiguously (`きんえん` → `kin'en`). Anything that is not kana
//! is copied through unchanged.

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
}
