//! `iter::unfold`: an iterator driven by a state-transition function.

/// Yields values by applying `f` to an owned state until it returns `None`.
///
/// Each `Some((item, next))` yields `item` and continues from `next`.
///
/// ```
/// let powers: Vec<i32> = perennial::iter::unfold(1, |s| (s <= 20).then_some((s, s * 2))).collect();
/// assert_eq!(powers, [1, 2, 4, 8, 16]);
/// ```
pub fn unfold<F, S, A>(value: S, f: F) -> impl Iterator<Item = A>
where
    F: Fn(S) -> Option<(A, S)>,
{
    let mut state = Some(value);
    core::iter::from_fn(move || {
        let (item, next) = f(state.take()?)?;
        state = Some(next);
        Some(item)
    })
}
