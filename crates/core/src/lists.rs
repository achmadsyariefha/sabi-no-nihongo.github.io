//! Word lists (Phase 25): named groups of words such as "Restaurant" or
//! "Lesson 3", to browse and review one at a time and to share as a file.
//!
//! A word's lists are kept in its tags as `list:<name>`, so they sync, back
//! up and import with the word and the server needs no change. Older app
//! versions show them as ordinary tags.

use std::collections::BTreeSet;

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

/// Tags that are neither lists nor grammar links (Phase 27).
pub fn plain_tags(tags: &[String]) -> impl Iterator<Item = &String> {
    tags.iter().filter(|t| !crate::tags::is_special(t))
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

/// `name` as a list stores it (spaces collapsed, cut to [`MAX_NAME`]).
pub fn clean_name(name: &str) -> Option<String> {
    to_tag(name).and_then(|t| name_of(&t).map(str::to_owned))
}

/// Marks `entry` as edited, so sync sends it and lists redraw it.
pub(crate) fn touch(entry: &mut DailyEntry, now: i64) {
    entry.updated_at = now.max(entry.updated_at + 1);
}

/// Renames a list on every word in it (Phase 26). If `to` already exists the
/// two lists are merged. Returns how many words changed.
pub fn rename(entries: &mut [DailyEntry], from: &str, to: &str, now: i64) -> usize {
    let (Some(old), Some(new)) = (to_tag(from), to_tag(to)) else { return 0 };
    if old == new {
        return 0;
    }
    let mut changed = 0;
    for e in entries.iter_mut() {
        let Some(i) = e.tags.iter().position(|t| *t == old) else { continue };
        if e.tags.contains(&new) {
            e.tags.remove(i);
        } else {
            e.tags[i] = new.clone();
        }
        touch(e, now);
        changed += 1;
    }
    changed
}

/// Deletes a list: takes every word out of it and keeps the words. Returns
/// how many words changed.
pub fn delete(entries: &mut [DailyEntry], name: &str, now: i64) -> usize {
    set_where(entries, name, false, now, |_| true)
}

/// Puts the words with these ids in list `name`, or takes them out. Words
/// already as asked are left alone. Returns how many words changed.
pub fn set_many(entries: &mut [DailyEntry], ids: &BTreeSet<String>, name: &str, on: bool, now: i64) -> usize {
    set_where(entries, name, on, now, |e| ids.contains(&e.id))
}

fn set_where(entries: &mut [DailyEntry], name: &str, on: bool, now: i64, pick: impl Fn(&DailyEntry) -> bool) -> usize {
    let mut changed = 0;
    for e in entries.iter_mut().filter(|e| pick(e)) {
        if set(&mut e.tags, name, on) {
            touch(e, now);
            changed += 1;
        }
    }
    changed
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
    fn rename_merge_and_delete() {
        let mut list = vec![entry("a", &["list:Food", "Emotion"]), entry("b", &["list:Food", "list:Cafe"]), entry("c", &["list:Cafe"])];
        assert_eq!(rename(&mut list, "Food", "  Eating   out ", 100), 2);
        assert_eq!(list[0].tags, ["list:Eating out", "Emotion"], "keeps its place");
        assert_eq!((list[0].updated_at, list[2].updated_at), (100, 0), "only changed words are marked edited");
        assert_eq!(rename(&mut list, "Eating out", "Eating out", 200), 0);
        assert_eq!(rename(&mut list, "Eating out", "  ", 200), 0, "no empty names");
        assert_eq!(rename(&mut list, "Cafe", "Eating out", 50), 2, "merges");
        assert_eq!(list[1].tags, ["list:Eating out"], "in the merged list once");
        assert_eq!(list[1].updated_at, 101, "always later than before, even if the clock went back");
        assert_eq!(counts(&list), [("Eating out".to_owned(), 3)]);

        assert_eq!(delete(&mut list, "Eating out", 300), 3);
        assert_eq!(list.len(), 3, "the words stay");
        assert_eq!(list[0].tags, ["Emotion"]);
        assert!(counts(&list).is_empty());
    }

    #[test]
    fn many_words_at_once() {
        let mut list = vec![entry("a", &["list:Food"]), entry("b", &[]), entry("c", &[])];
        let ids: BTreeSet<String> = ["a", "b", "gone"].map(String::from).into();
        assert_eq!(set_many(&mut list, &ids, " Food ", true, 10), 1, "a is in it already");
        assert_eq!((list[0].updated_at, list[1].updated_at, list[2].updated_at), (0, 10, 0));
        assert_eq!(counts(&list), [("Food".to_owned(), 2)]);
        assert_eq!(set_many(&mut list, &ids, "", true, 20), 0);
        assert_eq!(set_many(&mut list, &ids, "Food", false, 20), 2);
        assert!(counts(&list).is_empty());
        assert_eq!(clean_name("  Lesson   3 ").as_deref(), Some("Lesson 3"));
    }

    #[test]
    fn slugs() {
        assert_eq!(file_slug("Lesson 3: verbs!"), "Lesson-3-verbs");
        assert_eq!(file_slug("レストラン"), "レストラン");
        assert_eq!(file_slug("!!"), "list");
    }
}
