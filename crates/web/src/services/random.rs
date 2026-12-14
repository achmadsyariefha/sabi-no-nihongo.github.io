//! Random numbers for the quizzes.

/// A number in `0..n`.
pub fn random_below(n: usize) -> usize {
    (js_sys::Math::random() * n as f64) as usize % n
}
