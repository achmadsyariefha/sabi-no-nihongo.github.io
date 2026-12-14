//! Offline dictionary lookup (JMdict common words).
//!
//! The web app ships a compact word list built by `crates/dict-build`. One
//! word per line, tab-separated:
//!
//! ```text
//! written forms  readings  part-of-speech codes  senses
//! 食べる;喰べる    たべる     v1,vt                 to eat|to live on (e.g. a salary);to live off
//! ```
//!
//! Forms and the glosses of one sense are separated by `;`, senses by `|`.
//! A `uk` code means the word is usually written in kana. Lines starting with
//! `#` are comments; the first one names the format version.

use crate::deinflect::{deinflect, kinds_of};
use crate::romaji::{fold_long_vowels, from_romaji, to_hiragana};

/// First line of every word list this module can read.
pub const HEADER: &str = "# sabi-dict 1";

/// Most results [`Dictionary::search`] returns by default.
pub const DEFAULT_LIMIT: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Word {
    /// Kanji spellings, most common first. Empty for kana-only words.
    pub written: Vec<String>,
    /// Kana readings, most common first. Never empty.
    pub readings: Vec<String>,
    /// JMdict part-of-speech codes of the first sense, e.g. `v1`, `adj-na`.
    pub pos: Vec<String>,
    /// Usually written in kana alone, even when it has kanji spellings.
    pub usually_kana: bool,
    /// Meanings: one list of English glosses per sense.
    pub senses: Vec<Vec<String>>,
}

impl Word {
    /// How the word is normally written.
    pub fn headword(&self) -> &str {
        match self.written.first() {
            Some(w) if !self.usually_kana => w,
            _ => self.reading(),
        }
    }

    pub fn reading(&self) -> &str {
        self.readings.first().map(String::as_str).unwrap_or_default()
    }

    /// Kanji spelling shown next to a kana headword, e.g. `(為る)` for `する`.
    pub fn kanji_hint(&self) -> Option<&str> {
        self.usually_kana.then(|| self.written.first().map(String::as_str)).flatten()
    }

    /// A new journal entry for this word: headword, reading, romaji and the
    /// first sense. Not starred.
    pub fn to_draft(&self) -> crate::EntryDraft {
        crate::EntryDraft {
            japanese: self.headword().to_owned(),
            reading: self.reading().to_owned(),
            romaji: crate::romaji::to_romaji(self.reading()),
            translation: self.meaning(),
            // Not starred, so without the default "Favorite" tag either.
            is_favorite: false,
            tags: Vec::new(),
            ..Default::default()
        }
    }

    /// A short translation for the journal: the first sense's glosses.
    pub fn meaning(&self) -> String {
        self.senses.first().map(|s| s.join("; ")).unwrap_or_default()
    }

    /// Readable part of speech, e.g. `"godan verb, transitive"`.
    pub fn pos_label(&self) -> String {
        let mut labels: Vec<&str> = Vec::new();
        for code in &self.pos {
            if let Some(label) = pos_label(code)
                && !labels.contains(&label)
            {
                labels.push(label);
            }
        }
        labels.join(", ")
    }

    /// The line this word is stored as in a word list.
    pub fn to_line(&self) -> String {
        let mut pos = self.pos.clone();
        if self.usually_kana {
            pos.push("uk".to_owned());
        }
        let senses: Vec<String> = self.senses.iter().map(|s| s.join(";")).collect();
        [self.written.join(";"), self.readings.join(";"), pos.join(","), senses.join("|")].join("\t")
    }

    fn from_line(line: &str) -> Option<Word> {
        let mut cols = line.split('\t');
        let (written, readings, pos, senses) = (cols.next()?, cols.next()?, cols.next()?, cols.next()?);
        let list = |s: &str, sep: char| -> Vec<String> {
            s.split(sep).filter(|p| !p.is_empty()).map(str::to_owned).collect()
        };
        let mut pos = list(pos, ',');
        let usually_kana = pos.iter().any(|p| p == "uk");
        pos.retain(|p| p != "uk");
        let word = Word {
            written: list(written, ';'),
            readings: list(readings, ';'),
            pos,
            usually_kana,
            senses: senses.split('|').map(|s| list(s, ';')).filter(|s| !s.is_empty()).collect(),
        };
        (!word.readings.is_empty() && !word.senses.is_empty()).then_some(word)
    }
}

fn pos_label(code: &str) -> Option<&'static str> {
    Some(match code {
        "n" | "n-pr" => "noun",
        "n-adv" => "adverbial noun",
        "n-t" => "noun (time)",
        "n-pref" | "pref" => "prefix",
        "n-suf" | "suf" => "suffix",
        "pn" => "pronoun",
        "v1" | "v1-s" => "ichidan verb",
        "vk" => "kuru verb",
        "vs" | "vs-s" | "vs-i" => "suru verb",
        "vz" => "zuru verb",
        "vt" => "transitive",
        "vi" => "intransitive",
        "adj-i" | "adj-ix" => "i-adjective",
        "adj-na" => "na-adjective",
        "adj-no" => "no-adjective",
        "adj-pn" => "pre-noun adjectival",
        "adj-f" => "noun or verb acting prenominally",
        "adj-t" => "taru adjective",
        "adv" | "adv-to" => "adverb",
        "aux" | "aux-v" | "aux-adj" => "auxiliary",
        "conj" => "conjunction",
        "cop" => "copula",
        "ctr" => "counter",
        "exp" => "expression",
        "int" => "interjection",
        "num" => "numeric",
        "prt" => "particle",
        c if c.starts_with("v5") => "godan verb",
        _ => return None,
    })
}

/// A search result: the word, and how the query led to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit<'a> {
    pub word: &'a Word,
    /// Inflections undone to reach the word, from its dictionary form
    /// outward (`食べなかった` → `["negative", "past"]`). Empty if the query
    /// matched the word as it is.
    pub inflection: Vec<&'static str>,
    /// Found by reading the query as romaji (`taberu` → `たべる`).
    pub from_romaji: bool,
}

/// What a query matched before it is turned into [`Hit`]s.
struct Found {
    rank: Rank,
    word: u32,
    inflection: Vec<&'static str>,
    from_romaji: bool,
}

/// The form keys are stored and looked up in: hiragana, long marks written
/// as vowels (`コーヒー` → `こおひい`), and ぢ/づ as じ/ず, so romaji and
/// careless spelling still meet the word.
pub fn search_key(text: &str) -> String {
    fold_long_vowels(&to_hiragana(text)).replace('ぢ', "じ").replace('づ', "ず")
}

#[derive(Debug, Default)]
pub struct Dictionary {
    words: Vec<Word>,
    /// Every written form and reading (as hiragana), sorted, for exact and
    /// prefix search. Each key points at a word and says whether it is the
    /// word's main form.
    keys: Vec<Key>,
    /// Every gloss split into lowercase words, for English search.
    glosses: Vec<GlossKey>,
}

#[derive(Debug)]
struct GlossKey {
    word: u32,
    sense: u8,
    /// Position of the gloss within its sense.
    position: u8,
    words: Vec<String>,
}

#[derive(Debug)]
struct Key {
    text: String,
    word: u32,
    primary: bool,
}

impl Dictionary {
    /// Reads a word list. Fails if the header is missing or no word is found.
    pub fn parse(text: &str) -> Result<Dictionary, String> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.lines().next().map(str::trim_end) != Some(HEADER) {
            return Err("This is not a Sabi no Nihongo word list.".to_owned());
        }
        let words: Vec<Word> =
            text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(Word::from_line).collect();
        if words.is_empty() {
            return Err("The word list is empty.".to_owned());
        }
        Ok(Dictionary::from_words(words))
    }

    pub fn from_words(words: Vec<Word>) -> Dictionary {
        let mut keys = Vec::new();
        let mut glosses = Vec::new();
        for (i, w) in words.iter().enumerate() {
            let i = i as u32;
            let mut seen: Vec<String> = Vec::new();
            let forms = w.written.iter().enumerate().chain(w.readings.iter().enumerate());
            for (pos, form) in forms {
                let text = search_key(form);
                if !seen.contains(&text) {
                    keys.push(Key { text: text.clone(), word: i, primary: pos == 0 });
                    seen.push(text);
                }
            }
            for (s, sense) in w.senses.iter().enumerate() {
                for (g, gloss) in sense.iter().enumerate() {
                    let words = english_words(gloss);
                    glosses.push(GlossKey { word: i, sense: small(s), position: small(g), words });
                }
            }
        }
        keys.sort_by(|a, b| a.text.cmp(&b.text).then(a.word.cmp(&b.word)));
        Dictionary { words, keys, glosses }
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Every word, in file order.
    pub fn words(&self) -> &[Word] {
        &self.words
    }

    /// Words matching `query`, best first. See [`Dictionary::lookup`].
    pub fn search(&self, query: &str, limit: usize) -> Vec<&Word> {
        self.lookup(query, limit).into_iter().map(|h| h.word).collect()
    }

    /// Words matching `query`, best first, with how each was found.
    ///
    /// Japanese (kanji or kana, katakana and hiragana alike) matches written
    /// forms and readings: exact matches first, then the dictionary forms of
    /// an inflected word (`食べた` → `食べる`), then words starting with the
    /// query. Latin text searches the English meanings and, if it reads as
    /// romaji, the Japanese too: whole English meanings first, then the
    /// romaji word, then partial English matches.
    pub fn lookup(&self, query: &str, limit: usize) -> Vec<Hit<'_>> {
        let query = query.trim();
        if query.is_empty() || limit == 0 {
            return Vec::new();
        }
        let mut found = Vec::new();
        // Latin letters (with macrons for romaji), no kana or kanji.
        if query.chars().all(|c| (c as u32) < 0x3000) {
            // English first: "go" is 行く before 碁. Group: whole English
            // meaning 0, romaji exact 1, romaji inflected 2, partial English 3,
            // romaji prefix 4.
            for mut f in self.search_english(query) {
                f.rank.0[0] = if f.rank.0[0] == 0 { 0 } else { 3 };
                found.push(f);
            }
            if let Some(kana) = from_romaji(query) {
                for mut f in self.search_japanese(&kana) {
                    f.rank.0[0] = [1, 2, 4][f.rank.0[0] as usize];
                    f.from_romaji = true;
                    found.push(f);
                }
            }
        } else {
            found = self.search_japanese(query);
        }
        found.sort_by_key(|f| f.rank);

        let mut seen = Vec::new();
        let mut out = Vec::new();
        for f in found {
            if seen.contains(&f.word) {
                continue;
            }
            seen.push(f.word);
            out.push(Hit { word: &self.words[f.word as usize], inflection: f.inflection, from_romaji: f.from_romaji });
            if out.len() == limit {
                break;
            }
        }
        out
    }

    /// Tier 0: the query is a form of the word. Tier 1: an inflected form of
    /// it. Tier 2: the word starts with the query.
    fn search_japanese(&self, query: &str) -> Vec<Found> {
        let q = search_key(query);
        let as_typed = |word: &Word, typed: &str| word.written.iter().chain(&word.readings).any(|f| f == typed);
        let mut hits = Vec::new();

        let start = self.keys.partition_point(|k| k.text.as_str() < q.as_str());
        // Enough prefix matches to rank; the list is sorted, so stop early.
        for key in self.keys[start..].iter().take_while(|k| k.text.starts_with(&q)).take(400) {
            let word = &self.words[key.word as usize];
            let exact = key.text == q;
            // みず should find 水 before the loanword ミズ: prefer forms
            // spelled exactly as typed.
            let rank = [
                if exact { 0 } else { 2 },
                u8::from(!(exact && as_typed(word, query))),
                u8::from(!key.primary),
                small(key.text.chars().count()),
                0,
                0,
            ];
            hits.push(Found { rank: (rank, key.word), word: key.word, inflection: Vec::new(), from_romaji: false });
        }

        for cand in deinflect(&to_hiragana(query)) {
            let text = search_key(&cand.text);
            let start = self.keys.partition_point(|k| k.text.as_str() < text.as_str());
            for key in self.keys[start..].iter().take_while(|k| k.text == text) {
                let word = &self.words[key.word as usize];
                if kinds_of(&word.pos) & cand.kinds == 0 {
                    continue;
                }
                let rank = [
                    1,
                    u8::from(!as_typed(word, &cand.text)),
                    u8::from(!key.primary),
                    small(cand.reasons.len()),
                    small(key.text.chars().count()),
                    0,
                ];
                hits.push(Found {
                    rank: (rank, key.word),
                    word: key.word,
                    inflection: cand.reasons.clone(),
                    from_romaji: false,
                });
            }
        }
        hits
    }

    fn search_english(&self, query: &str) -> Vec<Found> {
        let q = english_words(query);
        let q: &[String] = match q.first().map(String::as_str) {
            // "to eat" finds "to eat", and so does "eat".
            Some("to") if q.len() > 1 => &q[1..],
            _ => &q,
        };
        if q.is_empty() {
            return Vec::new();
        }
        let mut hits = Vec::new();
        for g in &self.glosses {
            let core = match g.words.first().map(String::as_str) {
                Some("to") if g.words.len() > 1 => &g.words[1..],
                _ => &g.words[..],
            };
            let quality = if core == q {
                0
            } else if core.starts_with(q) {
                1
            } else if core.windows(q.len()).any(|w| w == q) {
                2
            } else {
                continue;
            };
            // The data has no word frequencies, so rank by how central the
            // meaning is (earlier senses and glosses first), then native
            // words over katakana loanwords, then words with more senses
            // (everyday words have many), then senses that mean little else.
            let word = &self.words[g.word as usize];
            let sense_size = word.senses.get(g.sense as usize).map_or(0, Vec::len);
            let rank = [
                quality,
                g.sense,
                g.position,
                u8::from(is_katakana(word.headword())),
                u8::MAX - small(word.senses.len()),
                small(sense_size),
            ];
            hits.push(Found { rank: (rank, g.word), word: g.word, inflection: Vec::new(), from_romaji: false });
        }
        hits
    }
}


/// Sort key for search hits: lower is better; the word index breaks ties.
type Rank = ([u8; 6], u32);

fn small(n: usize) -> u8 {
    n.min(u8::MAX as usize) as u8
}

fn is_katakana(text: &str) -> bool {
    text.chars().all(|c| matches!(c, 'ァ'..='ヺ' | 'ー' | '・'))
}

/// Lowercase words of an English gloss, with parenthesized notes removed:
/// `"to live on (e.g. a salary)"` → `["to", "live", "on"]`.
fn english_words(text: &str) -> Vec<String> {
    let mut depth = 0u32;
    let mut plain = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    plain
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# sabi-dict 1
# a comment
食べる;喰べる\tたべる\tv1,vt\tto eat|to live on (e.g. a salary);to live off
食べ物\tたべもの\tn\tfood
為る\tする\tvs-i,uk\tto do;to carry out|to make
コーヒー;珈琲\tコーヒー\tn\tcoffee
ご飯;御飯\tごはん;ごめし\tn\tcooked rice|meal
飯\tめし\tn\tcooked rice|meal;food
晩御飯;晩ご飯\tばんごはん\tn\tdinner;evening meal
";

    fn dict() -> Dictionary {
        Dictionary::parse(SAMPLE).unwrap()
    }

    fn heads(words: Vec<&Word>) -> Vec<&str> {
        words.into_iter().map(Word::headword).collect()
    }

    #[test]
    fn parses_words_and_skips_comments() {
        let d = dict();
        assert_eq!(d.len(), 7);
        let eat = d.search("食べる", 1)[0];
        assert_eq!(eat.written, ["食べる", "喰べる"]);
        assert_eq!(eat.readings, ["たべる"]);
        assert_eq!(eat.senses, vec![vec!["to eat"], vec!["to live on (e.g. a salary)", "to live off"]]);
        assert_eq!(eat.meaning(), "to eat");
        assert_eq!(eat.pos_label(), "ichidan verb, transitive");
    }

    #[test]
    fn rejects_other_files() {
        assert!(Dictionary::parse("hello").is_err());
        assert!(Dictionary::parse("# sabi-dict 1\n").is_err());
        assert!(Dictionary::parse("\u{feff}# sabi-dict 1\n食\tしょく\tn\tfood").is_ok());
    }

    #[test]
    fn line_round_trip() {
        let d = dict();
        let suru = d.search("する", 1)[0];
        assert_eq!(suru.to_line(), "為る\tする\tvs-i,uk\tto do;to carry out|to make");
        assert_eq!(Word::from_line(&suru.to_line()).as_ref(), Some(suru));
    }

    #[test]
    fn kana_words_use_their_reading_as_headword() {
        let suru = dict().search("する", 1)[0].clone();
        assert_eq!(suru.headword(), "する");
        assert_eq!(suru.kanji_hint(), Some("為る"));
        assert_eq!(suru.pos_label(), "suru verb");
    }

    #[test]
    fn exact_matches_come_before_prefix_matches() {
        assert_eq!(heads(dict().search("たべ", 8)), ["食べる", "食べ物"]);
        assert_eq!(heads(dict().search("たべもの", 8)), ["食べ物"]);
        assert_eq!(heads(dict().search("食べ", 8)), ["食べる", "食べ物"]);
        assert_eq!(heads(dict().search("ご飯", 8)), ["ご飯"]);
    }

    #[test]
    fn katakana_and_hiragana_match_each_other() {
        assert_eq!(heads(dict().search("こーひー", 8)), ["コーヒー"]);
        assert_eq!(heads(dict().search("ゴハン", 8)), ["ご飯"]);
        assert_eq!(heads(dict().search("ごめし", 8)), ["ご飯"]);
    }

    #[test]
    fn english_search_ranks_whole_meanings_first() {
        assert_eq!(heads(dict().search("eat", 8)), ["食べる"]);
        assert_eq!(heads(dict().search("to eat", 8)), ["食べる"]);
        assert_eq!(heads(dict().search("Live on", 8)), ["食べる"]);
        // "meal" is the whole meaning of ご飯's 2nd sense and 飯's 2nd;
        // 晩御飯 only contains it.
        assert_eq!(heads(dict().search("meal", 8)), ["ご飯", "飯", "晩御飯"]);
        assert_eq!(heads(dict().search("rice", 8)), ["ご飯", "飯"]);
        assert!(dict().search("salary", 8).is_empty(), "notes in parentheses are not searched");
    }

    /// The word list the web app ships, from `public/dict`.
    fn shipped() -> Dictionary {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../public/dict");
        let file = std::fs::read_dir(&dir)
            .expect("public/dict exists")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .find(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("jmdict-") && n.ends_with(".tsv")))
            .expect("a word list in public/dict");
        Dictionary::parse(&std::fs::read_to_string(file).unwrap()).unwrap()
    }

    #[test]
    fn shipped_word_list_finds_everyday_words() {
        let d = shipped();
        assert!(d.len() > 20_000);
        let eat = d.search("食べる", 1)[0];
        assert_eq!((eat.headword(), eat.reading(), eat.meaning().as_str()), ("食べる", "たべる", "to eat"));
        assert_eq!(d.search("たべる", 1)[0].headword(), "食べる");
        assert_eq!(d.search("ねこ", 1)[0].headword(), "猫");
        assert_eq!(d.search("コーヒー", 1)[0].headword(), "コーヒー");
        assert!(heads(d.search("cat", 8)).contains(&"猫"));
        assert!(heads(d.search("to eat", 8)).contains(&"食べる"));
        let suru = d.search("する", 1)[0];
        assert_eq!(suru.headword(), "する", "usually written in kana");
    }

    /// The top hit's headword and inflection for a query.
    fn top(d: &Dictionary, query: &str) -> (String, Vec<&'static str>, bool) {
        let hit = d.lookup(query, 1).into_iter().next().unwrap_or_else(|| panic!("no hit for {query}"));
        (hit.word.headword().to_owned(), hit.inflection, hit.from_romaji)
    }

    #[test]
    fn shipped_word_list_finds_inflected_words() {
        let d = shipped();
        for (query, head, reasons) in [
            ("食べた", "食べる", vec!["past"]),
            ("たべなかった", "食べる", vec!["negative", "past"]),
            ("食べています", "食べる", vec!["te-form", "ongoing (ている)", "polite"]),
            ("書けない", "書く", vec!["potential", "negative"]),
            ("飲みました", "飲む", vec!["polite", "past"]),
            ("行った", "行く", vec!["past"]),
            ("来た", "来る", vec!["past"]),
            ("しました", "する", vec!["polite", "past"]),
            ("勉強した", "勉強", vec!["past"]),
            ("高かった", "高い", vec!["past"]),
            ("おいしくない", "おいしい", vec!["negative"]),
            ("静かな", "静か", vec!["before a noun"]),
        ] {
            let (h, r, _) = top(&d, query);
            assert_eq!((h.as_str(), r), (head, reasons), "{query}");
        }
    }

    #[test]
    fn exact_words_beat_inflected_readings() {
        let d = shipped();
        // きた is 北 (north) as typed, and also the past of 来る.
        let heads: Vec<String> = d.lookup("きた", 8).iter().map(|h| h.word.headword().to_owned()).collect();
        assert_eq!(heads[0], "北");
        assert!(heads.iter().any(|h| h == "来る"), "{heads:?}");
    }

    #[test]
    fn shipped_word_list_reads_romaji() {
        let d = shipped();
        assert_eq!(top(&d, "taberu"), ("食べる".to_owned(), vec![], true));
        assert_eq!(top(&d, "tabeta"), ("食べる".to_owned(), vec!["past"], true));
        assert_eq!(top(&d, "neko").0, "猫");
        assert_eq!(top(&d, "koohii").0, "コーヒー");
        assert_eq!(top(&d, "tōkyō").0, "東京");
        assert_eq!(top(&d, "tsuzuku").0, "続く", "ず and づ meet");
        // English still comes first when the query is a whole English word:
        // "go" is 行く or 参る, not 碁 or 五 read as romaji.
        let go = d.lookup("go", 3);
        assert!(go.iter().all(|h| !h.from_romaji), "{go:?}");
        assert!(go.iter().any(|h| h.word.headword() == "行く"));
        assert_eq!(top(&d, "cat").0, "猫");
    }

    #[test]
    fn limit_and_empty_queries() {
        assert_eq!(dict().search("た", 1).len(), 1);
        assert!(dict().search("  ", 8).is_empty());
        assert!(dict().search("zzz", 8).is_empty());
        assert!(dict().search("た", 0).is_empty());
    }
}
