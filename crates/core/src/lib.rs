//! Core logic for Sabi no Nihongo.
//!
//! This crate never touches the browser. Anything that needs `window`,
//! storage, or the current time lives in `sabi-web` and passes values in.

pub mod activity;
pub mod backup;
pub mod building;
pub mod calendar;
pub mod conjugate;
pub mod counting;
pub mod date;
pub mod deinflect;
pub mod dict;
pub mod examples;
pub mod jlpt;
pub mod export;
pub mod furigana;
pub mod form_cards;
pub mod giving;
pub mod grammar;
pub mod grammar_quiz;
pub mod group_practice;
pub mod history;
pub mod import;
pub mod kanji;
pub mod keigo;
pub mod listening;
pub mod lists;
pub mod mistakes;
pub mod mixed;
pub mod model;
pub mod numbers;
pub mod pair_scenes;
pub mod particles;
pub mod proverbs;
pub mod quiz;
pub mod reminder;
pub mod review;
pub mod romaji;
pub mod rounds;
pub mod score;
pub mod sentence;
pub mod srs;
pub mod stats;
pub mod sync;
pub mod settings;
pub mod similar_kanji;
pub mod streak;
pub mod tags;
pub mod vault;
pub mod weekly;
pub mod verb_pairs;

pub use date::DateKey;
pub use model::{DailyEntry, DailyLimit, EntryDraft};
pub use streak::StreakStats;
