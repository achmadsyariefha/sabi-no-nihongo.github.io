//! Search and filters for the Word Vault.

use crate::kanji::is_kanji;
use crate::model::DailyEntry;

/// What the words of a [`WordGroup`] have in common (Phase 49).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GroupKey {
    /// They are written with this kanji.
    Kanji(char),
    /// Each has kanji, but none that another word here uses.
    Unshared,
    /// They are written without kanji.
    NoKanji,
}

/// Words that belong together in the Vault's **Group by kanji**.
#[derive(Clone, Debug, PartialEq)]
pub struct WordGroup {
    pub key: GroupKey,
    pub words: Vec<DailyEntry>,
}

/// `words` grouped by the kanji they share, the kanji in most words first
/// (then the one met first). A word is in the group of each kanji it shares
/// with another; the rest come last, so every word is somewhere. Words keep
/// their order.
pub fn by_kanji(words: &[DailyEntry]) -> Vec<WordGroup> {
    let mut found: Vec<(char, Vec<usize>)> = Vec::new();
    for (i, w) in words.iter().enumerate() {
        for c in w.japanese.chars().filter(|&c| is_kanji(c)) {
            match found.iter_mut().find(|(k, _)| *k == c) {
                // 人 twice in 人人 is one word.
                Some((_, at)) if at.last() == Some(&i) => {}
                Some((_, at)) => at.push(i),
                None => found.push((c, vec![i])),
            }
        }
    }
    found.retain(|(_, at)| at.len() > 1);
    found.sort_by_key(|(_, at)| std::cmp::Reverse(at.len()));

    let group = |key, at: Vec<usize>| WordGroup { key, words: at.into_iter().map(|i| words[i].clone()).collect() };
    let left: Vec<usize> = (0..words.len()).filter(|i| !found.iter().any(|(_, at)| at.contains(i))).collect();
    let (unshared, plain): (Vec<usize>, Vec<usize>) = left.into_iter().partition(|&i| words[i].japanese.chars().any(is_kanji));
    let mut out: Vec<WordGroup> = found.into_iter().map(|(c, at)| group(GroupKey::Kanji(c), at)).collect();
    out.extend((!unshared.is_empty()).then(|| group(GroupKey::Unshared, unshared)));
    out.extend((!plain.is_empty()).then(|| group(GroupKey::NoKanji, plain)));
    out
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VaultFilter {
    pub query: String,
    pub tag: Option<String>,
    pub favorites_only: bool,
    /// Only words at this JLPT level (5 = N5).
    pub level: Option<u8>,
    /// Only words in this list (Phase 25).
    pub list: Option<String>,
}

impl VaultFilter {
    pub fn is_active(&self) -> bool {
        !self.query.trim().is_empty() || self.tag.is_some() || self.favorites_only || self.level.is_some() || self.list.is_some()
    }

    /// Case-insensitive match on any text field; every filter must match.
    /// `level` is the word's JLPT level, if known.
    pub fn matches(&self, e: &DailyEntry, level: Option<u8>) -> bool {
        if self.favorites_only && !e.is_favorite {
            return false;
        }
        if self.level.is_some() && level != self.level {
            return false;
        }
        if let Some(tag) = &self.tag
            && !e.tags.contains(tag)
        {
            return false;
        }
        if let Some(list) = &self.list
            && !crate::lists::contains(e, list)
        {
            return false;
        }
        let q = self.query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        let ex = e.example_sentence.as_ref();
        [
            Some(e.japanese.as_str()),
            Some(e.reading.as_str()),
            e.romaji.as_deref(),
            Some(e.translation.as_str()),
            e.notes.as_deref(),
            ex.map(|x| x.japanese.as_str()),
            ex.map(|x| x.translation.as_str()),
        ]
        .into_iter()
        .flatten()
        .chain(e.tags.iter().map(String::as_str))
        .any(|field| field.to_lowercase().contains(&q))
    }

    /// `level_of` gives a word's JLPT level, if known.
    pub fn apply<'a>(&self, entries: &'a [DailyEntry], level_of: impl Fn(&DailyEntry) -> Option<u8>) -> Vec<&'a DailyEntry> {
        entries.iter().filter(|e| self.matches(e, if self.level.is_some() { level_of(e) } else { None })).collect()
    }
}

/// Every tag used in the journal, most used first, then alphabetical.
/// Word lists are left out; see [`crate::lists::counts`].
pub fn tag_counts(entries: &[DailyEntry]) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for tag in entries.iter().flat_map(|e| crate::lists::plain_tags(&e.tags)) {
        match counts.iter_mut().find(|(t, _)| t == tag) {
            Some((_, n)) => *n += 1,
            None => counts.push((tag.clone(), 1)),
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EntryDraft;

    fn entry(jp: &str, tr: &str, tags: &[&str], fav: bool) -> DailyEntry {
        let d = EntryDraft {
            japanese: jp.into(),
            translation: tr.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            is_favorite: fav,
            ..Default::default()
        };
        d.build(None, || jp.into(), "2026-11-11".parse().unwrap(), 0).unwrap()
    }

    fn list() -> Vec<DailyEntry> {
        vec![
            entry("木漏れ日", "Sunlight through leaves", &["Poetic", "Food & Nature"], true),
            entry("猫", "Cat", &["Daily Life"], false),
            entry("一期一会", "Once-in-a-lifetime meeting", &["Idiom (四字熟語)"], true),
        ]
    }

    fn ids(f: &VaultFilter) -> Vec<String> {
        f.apply(&list(), |e| (e.japanese == "猫").then_some(5)).into_iter().map(|e| e.japanese.clone()).collect()
    }

    #[test]
    fn empty_filter_matches_all() {
        assert_eq!(ids(&VaultFilter::default()).len(), 3);
        assert!(!VaultFilter::default().is_active());
    }

    #[test]
    fn query_is_case_insensitive_across_fields() {
        let f = |q: &str| VaultFilter { query: q.into(), ..Default::default() };
        assert_eq!(ids(&f("SUNLIGHT")), vec!["木漏れ日"]);
        assert_eq!(ids(&f("猫")), vec!["猫"]);
        assert_eq!(ids(&f("poetic")), vec!["木漏れ日"], "tags are searchable");
    }

    #[test]
    fn tag_and_favorite_filters_combine() {
        let f = VaultFilter { favorites_only: true, ..Default::default() };
        assert_eq!(ids(&f), vec!["木漏れ日", "一期一会"]);
        let f = VaultFilter { tag: Some("Daily Life".into()), favorites_only: true, ..Default::default() };
        assert!(ids(&f).is_empty());
    }

    #[test]
    fn level_filter() {
        let f = VaultFilter { level: Some(5), ..Default::default() };
        assert!(f.is_active());
        assert_eq!(ids(&f), vec!["猫"]);
        assert!(ids(&VaultFilter { level: Some(1), ..Default::default() }).is_empty());
    }

    #[test]
    fn groups_words_by_shared_kanji() {
        let words: Vec<DailyEntry> =
            ["猫", "食べ物", "コーヒー", "日日", "食べる", "買い物", "朝食"].iter().map(|w| entry(w, "x", &[], false)).collect();
        let groups = by_kanji(&words);
        let got: Vec<(GroupKey, Vec<&str>)> =
            groups.iter().map(|g| (g.key, g.words.iter().map(|w| w.japanese.as_str()).collect())).collect();
        assert_eq!(
            got,
            [
                (GroupKey::Kanji('食'), vec!["食べ物", "食べる", "朝食"]),
                (GroupKey::Kanji('物'), vec!["食べ物", "買い物"]),
                (GroupKey::Unshared, vec!["猫", "日日"]),
                (GroupKey::NoKanji, vec!["コーヒー"]),
            ]
        );
        assert!(by_kanji(&[]).is_empty());
    }

    #[test]
    fn tag_counts_sorted_by_use() {
        let mut l = list();
        l.push(entry("犬", "Dog", &["Daily Life"], false));
        let counts = tag_counts(&l);
        assert_eq!(counts[0], ("Daily Life".into(), 2));
        assert_eq!(counts.len(), 4);
    }
}
