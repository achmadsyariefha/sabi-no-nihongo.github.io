//! How well a quiz is going, worked out from the review history: shared by
//! the grammar quiz (Phase 29) and the word forms quiz (Phase 32).

use std::collections::BTreeMap;

use crate::history::ReviewEvent;

/// Answers that count toward a score, newest first.
pub const RECENT: u32 = 5;

/// How many of the last [`RECENT`] answers were right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub right: u32,
    pub total: u32,
}

impl Score {
    /// Worth going over again: under 80% right.
    pub fn is_weak(self) -> bool {
        self.right * 5 < self.total * 4
    }

    /// How often to ask: from 1 for five right of five, up to 6 for none.
    pub fn weight(self) -> usize {
        (RECENT + 1 - self.right) as usize
    }
}

/// The score of everything answered so far. `about` says what an answer was
/// about, if it belongs to this quiz; `history` is oldest first.
pub fn scores<K: Ord>(history: &[ReviewEvent], about: impl Fn(&ReviewEvent) -> Option<K>) -> BTreeMap<K, Score> {
    let mut out: BTreeMap<K, Score> = BTreeMap::new();
    for e in history.iter().rev() {
        let Some(k) = about(e) else { continue };
        let s = out.entry(k).or_default();
        if s.total < RECENT {
            s.total += 1;
            s.right += u32::from(e.correct);
        }
    }
    out
}

/// Which of `weights` the number `at` falls on, for `at` under their sum.
pub fn pick_weighted(weights: &[usize], mut at: usize) -> Option<usize> {
    weights.iter().position(|&w| {
        let here = at < w;
        at = at.saturating_sub(w);
        here
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_by_weight() {
        let picked: Vec<_> = (0..6).map(|at| pick_weighted(&[2, 1, 3], at)).collect();
        assert_eq!(picked, [Some(0), Some(0), Some(1), Some(2), Some(2), Some(2)]);
        assert_eq!(pick_weighted(&[2, 1], 3), None);
        assert_eq!(pick_weighted(&[], 0), None);
    }

    #[test]
    fn weights_fall_as_answers_get_right() {
        assert_eq!(Score::default().weight(), 6);
        assert_eq!(Score { right: 5, total: 5 }.weight(), 1);
    }
}
