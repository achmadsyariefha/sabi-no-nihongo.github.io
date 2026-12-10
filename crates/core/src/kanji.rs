//! Kanji details (KANJIDIC2): strokes, school grade, readings, meanings.
//!
//! The web app ships a compact list built by `crates/dict-build`, one kanji
//! per line, tab-separated:
//!
//! ```text
//! kanji  strokes  grade  frequency  on readings  kun readings  meanings
//! 食     9        2      328        ショク;ジキ   く.う;た.べる  eat;food
//! ```
//!
//! Empty columns mean "not known". Lines starting with `#` are comments; the
//! first one names the format version.

/// First line of every kanji list this module can read.
pub const HEADER: &str = "# sabi-kanji 1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kanji {
    pub literal: char,
    pub strokes: u8,
    /// KANJIDIC grade: 1–6 elementary school, 8 the rest of the jōyō list,
    /// 9–10 jinmeiyō (used in names).
    pub grade: Option<u8>,
    /// Rank among the 2,500 most used kanji in newspapers (1 = most used).
    pub frequency: Option<u16>,
    /// On'yomi (Chinese-derived) readings, in katakana.
    pub on: Vec<String>,
    /// Kun'yomi (native) readings, in hiragana; `.` marks where okurigana start.
    pub kun: Vec<String>,
    pub meanings: Vec<String>,
}

impl Kanji {
    /// Who learns it: `"grade 2"`, `"secondary school"`, `"names"`.
    pub fn grade_label(&self) -> Option<String> {
        match self.grade? {
            g @ 1..=6 => Some(format!("grade {g}")),
            8 => Some("secondary school".to_owned()),
            9 | 10 => Some("names".to_owned()),
            _ => None,
        }
    }

    /// One line in the format above.
    pub fn to_line(&self) -> String {
        let opt = |n: Option<String>| n.unwrap_or_default();
        [
            self.literal.to_string(),
            self.strokes.to_string(),
            opt(self.grade.map(|g| g.to_string())),
            opt(self.frequency.map(|f| f.to_string())),
            self.on.join(";"),
            self.kun.join(";"),
            self.meanings.join(";"),
        ]
        .join("\t")
    }

    fn from_line(line: &str) -> Option<Kanji> {
        let cols: Vec<&str> = line.split('\t').collect();
        let [literal, strokes, grade, frequency, on, kun, meanings] = cols.as_slice() else { return None };
        let mut chars = literal.chars();
        let literal = chars.next().filter(|_| chars.next().is_none())?;
        let list = |s: &str| s.split(';').filter(|x| !x.is_empty()).map(str::to_owned).collect::<Vec<_>>();
        Some(Kanji {
            literal,
            strokes: strokes.parse().ok()?,
            grade: grade.parse().ok(),
            frequency: frequency.parse().ok(),
            on: list(on),
            kun: list(kun),
            meanings: list(meanings),
        })
    }
}

/// Whether `c` is a kanji (CJK unified ideograph).
pub fn is_kanji(c: char) -> bool {
    matches!(c, '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{2FFFF}')
}

#[derive(Debug, Default)]
pub struct KanjiList {
    /// Sorted by literal.
    kanji: Vec<Kanji>,
}

impl KanjiList {
    /// Reads a kanji list. Fails if the header is missing or nothing is found.
    pub fn parse(text: &str) -> Result<KanjiList, String> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.lines().next().map(str::trim_end) != Some(HEADER) {
            return Err("This is not a Sabi no Nihongo kanji list.".to_owned());
        }
        let kanji: Vec<Kanji> =
            text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(Kanji::from_line).collect();
        if kanji.is_empty() {
            return Err("The kanji list is empty.".to_owned());
        }
        Ok(KanjiList::from_kanji(kanji))
    }

    pub fn from_kanji(mut kanji: Vec<Kanji>) -> KanjiList {
        kanji.sort_by_key(|k| k.literal);
        kanji.dedup_by_key(|k| k.literal);
        KanjiList { kanji }
    }

    pub fn len(&self) -> usize {
        self.kanji.len()
    }

    pub fn is_empty(&self) -> bool {
        self.kanji.is_empty()
    }

    pub fn get(&self, c: char) -> Option<&Kanji> {
        self.kanji.binary_search_by_key(&c, |k| k.literal).ok().map(|i| &self.kanji[i])
    }

    /// The kanji in `text` that the list knows, each once, in order.
    pub fn in_text(&self, text: &str) -> Vec<&Kanji> {
        let mut out: Vec<&Kanji> = Vec::new();
        for c in text.chars().filter(|&c| is_kanji(c)) {
            if let Some(k) = self.get(c)
                && !out.iter().any(|o| o.literal == c)
            {
                out.push(k);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# sabi-kanji 1
# a comment
食\t9\t2\t328\tショク;ジキ\tく.う;た.べる\teat;food
物\t8\t3\t215\tブツ;モツ\tもの\tthing;object
彅\t11\t\t\t\tなぎ\t
";

    #[test]
    fn parses_and_finds_kanji() {
        let list = KanjiList::parse(SAMPLE).unwrap();
        assert_eq!(list.len(), 3);
        let eat = list.get('食').unwrap();
        assert_eq!((eat.strokes, eat.grade, eat.frequency), (9, Some(2), Some(328)));
        assert_eq!(eat.on, ["ショク", "ジキ"]);
        assert_eq!(eat.kun, ["く.う", "た.べる"]);
        assert_eq!(eat.meanings, ["eat", "food"]);
        let rare = list.get('彅').unwrap();
        assert_eq!((rare.grade, rare.frequency, rare.meanings.len()), (None, None, 0));
        assert!(list.get('犬').is_none());
    }

    #[test]
    fn line_round_trip() {
        let list = KanjiList::parse(SAMPLE).unwrap();
        for k in &list.kanji {
            assert_eq!(Kanji::from_line(&k.to_line()).as_ref(), Some(k));
        }
    }

    #[test]
    fn kanji_in_text_once_each_in_order() {
        let list = KanjiList::parse(SAMPLE).unwrap();
        let found: String = list.in_text("食べ物と食物と犬").iter().map(|k| k.literal).collect();
        assert_eq!(found, "食物");
        assert!(list.in_text("たべる").is_empty());
    }

    #[test]
    fn grade_labels() {
        let mut k = KanjiList::parse(SAMPLE).unwrap().get('食').unwrap().clone();
        assert_eq!(k.grade_label().as_deref(), Some("grade 2"));
        k.grade = Some(8);
        assert_eq!(k.grade_label().as_deref(), Some("secondary school"));
        k.grade = Some(9);
        assert_eq!(k.grade_label().as_deref(), Some("names"));
        k.grade = None;
        assert_eq!(k.grade_label(), None);
    }

    #[test]
    fn rejects_other_files() {
        assert!(KanjiList::parse("# sabi-dict 1\n食\t9").is_err());
        assert!(KanjiList::parse("# sabi-kanji 1\n").is_err());
        assert!(is_kanji('食') && !is_kanji('た') && !is_kanji('タ') && !is_kanji('a'));
    }
}
