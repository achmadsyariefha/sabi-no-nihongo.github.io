//! Word lists (Phase 25): named groups of words such as "Restaurant" or
//! "Lesson 3", to browse and review one at a time and to share as a file.
//!
//! A word's lists are kept in its tags as `list:<name>`, so they sync, back
//! up and import with the word and the server needs no change. Older app
//! versions show them as ordinary tags.

use crate::model::DailyEntry;

pub const PREFIX: &str = "list:";
/// Longest list name, in characters.
pub const MAX_NAME: usize = 40;

/// The tag that puts a word in list `name`. `None` for an empty name.
pub fn to_tag(name: &str) -> Option<String> {
    let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX_NAME).collect();
    let name = name.trim();
    (!name.is_empty()).then(|| format!("{PREFIX}{name}"))
}

/// The list name in a list tag; `None` for an ordinary tag.
pub fn name_of(tag: &str) -> Option<&str> {
    tag.strip_prefix(PREFIX).filter(|n| !n.trim().is_empty())
}

pub fn is_list_tag(tag: &str) -> bool {
    tag.starts_with(PREFIX)
}

/// Tags that are not list tags.
pub fn plain_tags(tags: &[String]) -> impl Iterator<Item = &String> {
    tags.iter().filter(|t| !is_list_tag(t))
}

/// The lists `entry` is in, in tag order.
pub fn of(entry: &DailyEntry) -> Vec<&str> {
    entry.tags.iter().filter_map(|t| name_of(t)).collect()
}

pub fn contains(entry: &DailyEntry, name: &str) -> bool {
    to_tag(name).is_some_and(|tag| entry.tags.contains(&tag))
}

/// Every list with how many words it holds, by name (case ignored).
pub fn counts(entries: &[DailyEntry]) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for name in entries.iter().flat_map(of) {
        match out.iter_mut().find(|(n, _)| n == name) {
            Some((_, c)) => *c += 1,
            None => out.push((name.to_owned(), 1)),
        }
    }
    out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()).then_with(|| a.0.cmp(&b.0)));
    out
}

/// Puts `tags` in list `name` or takes them out. Returns whether anything changed.
pub fn set(tags: &mut Vec<String>, name: &str, on: bool) -> bool {
    let Some(tag) = to_tag(name) else { return false };
    let at = tags.iter().position(|t| *t == tag);
    match (on, at) {
        (true, None) => {
            tags.push(tag);
            true
        }
        (false, Some(i)) => {
            tags.remove(i);
            true
        }
        _ => false,
    }
}

/// A file-friendly version of a list name, for `sabi-list-<slug>.json`.
pub fn file_slug(name: &str) -> String {
    let slug: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() { "list".to_owned() } else { slug }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EntryDraft;

    fn entry(id: &str, tags: &[&str]) -> DailyEntry {
        let d = EntryDraft { japanese: id.into(), translation: "t".into(), tags: tags.iter().map(|t| (*t).to_owned()).collect(), ..Default::default() };
        d.build(None, || id.into(), "2026-12-01".parse().unwrap(), 0).unwrap()
    }

    #[test]
    fn names_and_tags() {
        assert_eq!(to_tag("  Lesson   3 ").as_deref(), Some("list:Lesson 3"));
        assert_eq!(to_tag("   "), None);
        assert_eq!(to_tag(&"x".repeat(60)).map(|t| t.chars().count()), Some(PREFIX.len() + MAX_NAME));
        assert_eq!(name_of("list:Restaurant"), Some("Restaurant"));
        assert_eq!(name_of("Daily Life"), None);
        assert_eq!(name_of("list: "), None);
        let tags = vec!["Emotion".to_owned(), "list:A".to_owned()];
        assert_eq!(plain_tags(&tags).collect::<Vec<_>>(), ["Emotion"]);
    }

    #[test]
    fn membership_and_counts() {
        let mut tags = vec!["Emotion".to_owned()];
        assert!(set(&mut tags, "Restaurant", true));
        assert!(!set(&mut tags, "Restaurant", true), "already in it");
        assert!(set(&mut tags, "lesson 3", true));
        assert_eq!(tags, ["Emotion", "list:Restaurant", "list:lesson 3"]);
        assert!(set(&mut tags, "Restaurant", false));
        assert_eq!(tags, ["Emotion", "list:lesson 3"]);

        let entries = vec![entry("a", &["list:Restaurant", "Food & Nature"]), entry("b", &["list:Restaurant", "list:apple"]), entry("c", &[])];
        assert_eq!(counts(&entries), [("apple".to_owned(), 1), ("Restaurant".to_owned(), 2)]);
        assert!(contains(&entries[0], "Restaurant"));
        assert!(!contains(&entries[2], "Restaurant"));
        assert_eq!(of(&entries[1]), ["Restaurant", "apple"]);
    }

    #[test]
    fn slugs() {
        assert_eq!(file_slug("Lesson 3: verbs!"), "Lesson-3-verbs");
        assert_eq!(file_slug("レストラン"), "レストラン");
        assert_eq!(file_slug("!!"), "list");
    }
}
