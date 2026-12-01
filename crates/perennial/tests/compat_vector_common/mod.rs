//! Helpers shared by the vector test files.
#![allow(dead_code, unused_imports, unused_macros)]

pub mod ops;

use std::panic::{catch_unwind, AssertUnwindSafe};

pub use perennial::generic::vector::GenericVector;
pub use perennial::shared_ptr::{ArcK, RcK, SharedPointerKind};

/// A vector of `i32` holding `xs`, built by pushing to the back.
pub fn v<P: SharedPointerKind>(xs: &[i32]) -> GenericVector<i32, P> {
    xs.iter().copied().collect()
}

/// The elements as a `Vec`.
pub fn to_vec<A: Clone, P: SharedPointerKind>(v: &GenericVector<A, P>) -> Vec<A> {
    v.iter().cloned().collect()
}

/// The panic message of `f`, or "no panic".
pub fn panic_msg<R>(f: impl FnOnce() -> R) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(_) => "no panic".to_string(),
        Err(e) => e
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_else(|| "non-string panic".to_string()),
    }
}

/// The same `0..n` contents in differently shaped vectors: pushed back, pushed front,
/// concatenated from uneven pieces, and cut out of a larger vector.
pub fn shapes<P: SharedPointerKind>(n: i32) -> Vec<GenericVector<i32, P>> {
    let back: GenericVector<i32, P> = (0..n).collect();
    let mut front = GenericVector::new();
    for i in (0..n).rev() {
        front.push_front(i);
    }
    let mut glued = GenericVector::new();
    let mut at = 0;
    let mut step = 1;
    while at < n {
        let end = (at + step).min(n);
        glued.append((at..end).collect());
        at = end;
        step = step * 3 + 7;
    }
    let mut cut: GenericVector<i32, P> = (-500..n + 500).collect();
    cut = cut.skip(500);
    cut.truncate(n as usize);
    for s in [&back, &front, &glued, &cut] {
        s.assert_invariants();
    }
    vec![back, front, glued, cut]
}

/// Runs a generic test body for both pointer kinds.
#[macro_export]
macro_rules! both {
    ($($name:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                bodies::$name::<RcK>();
                bodies::$name::<ArcK>();
            }
        )*
    };
}
