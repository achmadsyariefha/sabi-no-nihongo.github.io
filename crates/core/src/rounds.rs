//! Rounds of a study quiz: a set number of questions, then what
//! went wrong, to go over again. Nothing here is saved; each answer is in
//! the review history already.

/// A round in progress. `Q` is a question, with all that's needed to ask it
/// again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Round<Q> {
    pub right: usize,
    pub answered: usize,
    /// What was missed, in order, each once.
    pub missed: Vec<Q>,
    /// What to ask, if this round goes over missed questions.
    again: Option<Vec<Q>>,
}

impl<Q> Default for Round<Q> {
    fn default() -> Self {
        Self { right: 0, answered: 0, missed: Vec::new(), again: None }
    }
}

impl<Q: Clone + PartialEq> Round<Q> {
    /// A round of the questions missed in this one.
    pub fn of_missed(&self) -> Self {
        Self { again: (!self.missed.is_empty()).then(|| self.missed.clone()), ..Self::default() }
    }

    /// A round of just these questions, in order (Phase 43).
    pub fn of(questions: Vec<Q>) -> Self {
        Self { again: (!questions.is_empty()).then_some(questions), ..Self::default() }
    }

    /// The question to ask now, if it was decided beforehand.
    pub fn planned(&self) -> Option<&Q> {
        self.again.as_ref()?.get(self.answered)
    }

    pub fn answer(&mut self, question: Q, right: bool) {
        self.answered += 1;
        if right {
            self.right += 1;
        } else if !self.missed.contains(&question) {
            self.missed.push(question);
        }
    }

    /// How many questions it has, given the length chosen (`None` for
    /// endless). Never fewer than were answered, should the length be
    /// shortened on the way.
    pub fn size(&self, chosen: Option<usize>) -> Option<usize> {
        Some(self.again.as_ref().map(Vec::len).or(chosen)?.max(self.answered))
    }

    pub fn is_over(&self, chosen: Option<usize>) -> bool {
        self.size(chosen).is_some_and(|n| self.answered >= n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ends_after_its_questions() {
        let mut r = Round::default();
        for q in ["a", "b", "a"] {
            assert!(!r.is_over(Some(3)));
            assert_eq!(r.planned(), None);
            r.answer(q, q == "b");
        }
        assert!(r.is_over(Some(3)));
        assert!(r.is_over(Some(2)), "shortened on the way");
        assert_eq!(r.size(Some(2)), Some(3));
        assert!(!r.is_over(Some(10)) && !r.is_over(None));
        assert_eq!((r.right, r.answered, r.missed), (1, 3, vec!["a"]));
    }

    #[test]
    fn goes_over_what_was_missed() {
        let mut r = Round::default();
        for (q, right) in [("a", false), ("b", true), ("c", false)] {
            r.answer(q, right);
        }
        let mut again = r.of_missed();
        assert_eq!(again.size(None), Some(2), "even when endless");
        assert_eq!(again.planned(), Some(&"a"));
        again.answer("a", true);
        assert_eq!(again.planned(), Some(&"c"));
        assert!(!again.is_over(Some(1)));
        again.answer("c", false);
        assert!(again.is_over(Some(10)));
        assert_eq!(again.planned(), None);
        assert_eq!(again.of_missed().size(Some(10)), Some(1));
        assert_eq!(Round::<&str>::default().of_missed(), Round::default(), "nothing missed");
    }
}
