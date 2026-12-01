//! Set algebra on maps. Both operands are consumed. A small operand is folded
//! into a large one entry by entry, keeping the large one's structure; operands
//! of similar size are merged in one ascending pass and rebuilt bottom-up.

use alloc::vec::Vec;
use core::cmp::Ordering;

use super::build::from_sorted;
use super::GenericOrdMap;
use crate::shared_ptr::SharedPointerKind;

/// How many times larger one operand must be before it is edited in place.
pub(crate) const FOLD_RATIO: usize = 8;

/// One key's presence in a merge of two maps.
pub(crate) enum Merged<K, V, B> {
    /// Only in the left map.
    Left(K, V),
    /// Only in the right map.
    Right(K, B),
    /// In both maps (left key, left value, right key, right value).
    Both(K, V, K, B),
}

impl<K: Ord + Clone, V: Clone, P: SharedPointerKind> GenericOrdMap<K, V, P> {
    /// Merges two maps in ascending order; `f` decides each key's fate.
    pub(crate) fn merge<B, C, F>(
        self,
        other: GenericOrdMap<K, B, P>,
        mut f: F,
    ) -> GenericOrdMap<K, C, P>
    where
        B: Clone,
        F: FnMut(Merged<K, V, B>) -> Option<(K, C)>,
    {
        let mut out = Vec::with_capacity(self.len().max(other.len()));
        let (mut a, mut b) = (self.into_iter().peekable(), other.into_iter().peekable());
        loop {
            let order = match (a.peek(), b.peek()) {
                (Some(x), Some(y)) => x.0.cmp(&y.0),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => break,
            };
            let step = match order {
                Ordering::Less => a.next().map(|(k, v)| Merged::Left(k, v)),
                Ordering::Greater => b.next().map(|(k, v)| Merged::Right(k, v)),
                Ordering::Equal => a
                    .next()
                    .zip(b.next())
                    .map(|((k, v), (k2, w))| Merged::Both(k, v, k2, w)),
            };
            out.extend(step.and_then(&mut f));
        }
        GenericOrdMap::from_root(from_sorted::<K, C, P>(out))
    }

    /// Entries from both maps; for a key in both, `self`'s value wins.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        self.union_with_key(other, |_, v, _| v)
    }

    /// Entries from both maps; a key in both gets `f(self_value, other_value)`.
    #[must_use]
    pub fn union_with<F: FnMut(V, V) -> V>(self, other: Self, mut f: F) -> Self {
        self.union_with_key(other, |_, a, b| f(a, b))
    }

    /// Entries from both maps; a key in both gets `f(&key, self_value, other_value)`.
    #[must_use]
    pub fn union_with_key<F: FnMut(&K, V, V) -> V>(mut self, mut other: Self, mut f: F) -> Self {
        if other.len().saturating_mul(FOLD_RATIO) <= self.len() {
            for (k, b) in other {
                let v = match self.remove_with_key(&k) {
                    Some((k0, a)) => {
                        let v = f(&k, a, b);
                        drop(k);
                        (k0, v)
                    }
                    None => (k, b),
                };
                self.insert_entry(v.0, v.1);
            }
            return self;
        }
        if self.len().saturating_mul(FOLD_RATIO) <= other.len() {
            for (k, a) in self {
                let v = match other.remove(&k) {
                    Some(b) => f(&k, a, b),
                    None => a,
                };
                other.insert_entry(k, v);
            }
            return other;
        }
        self.merge(other, |m| match m {
            Merged::Left(k, v) | Merged::Right(k, v) => Some((k, v)),
            Merged::Both(k, a, k2, b) => {
                drop(k2);
                let v = f(&k, a, b);
                Some((k, v))
            }
        })
    }

    /// The union of all the maps; for a key in several, the leftmost value wins.
    #[must_use]
    pub fn unions<I: IntoIterator<Item = Self>>(i: I) -> Self {
        i.into_iter().fold(Self::new(), Self::union)
    }

    /// The union of all the maps, folding values left to right with `f`.
    #[must_use]
    pub fn unions_with<I, F>(i: I, f: F) -> Self
    where
        I: IntoIterator<Item = Self>,
        F: Fn(V, V) -> V,
    {
        i.into_iter()
            .fold(Self::new(), |acc, m| acc.union_with(m, &f))
    }

    /// The union of all the maps, folding values left to right with `f`.
    #[must_use]
    pub fn unions_with_key<I, F>(i: I, f: F) -> Self
    where
        I: IntoIterator<Item = Self>,
        F: Fn(&K, V, V) -> V,
    {
        i.into_iter()
            .fold(Self::new(), |acc, m| acc.union_with_key(m, &f))
    }

    /// The symmetric difference (an alias kept from im).
    #[deprecated(
        since = "0.1.0",
        note = "use symmetric_difference or relative_complement"
    )]
    #[must_use]
    pub fn difference(self, other: Self) -> Self {
        self.symmetric_difference(other)
    }

    /// Entries whose key is in exactly one of the maps.
    #[must_use]
    pub fn symmetric_difference(self, other: Self) -> Self {
        self.symmetric_difference_with_key(other, |_, _, _| None)
    }

    /// The symmetric difference with `f` (an alias kept from im).
    #[deprecated(since = "0.1.0", note = "use symmetric_difference_with")]
    #[must_use]
    pub fn difference_with<F: FnMut(V, V) -> Option<V>>(self, other: Self, f: F) -> Self {
        self.symmetric_difference_with(other, f)
    }

    /// Keys in exactly one map are kept; a key in both keeps `f(a, b)` if `Some`.
    #[must_use]
    pub fn symmetric_difference_with<F: FnMut(V, V) -> Option<V>>(
        self,
        other: Self,
        mut f: F,
    ) -> Self {
        self.symmetric_difference_with_key(other, |_, a, b| f(a, b))
    }

    /// The symmetric difference with `f` (an alias kept from im).
    #[deprecated(since = "0.1.0", note = "use symmetric_difference_with_key")]
    #[must_use]
    pub fn difference_with_key<F: FnMut(&K, V, V) -> Option<V>>(self, other: Self, f: F) -> Self {
        self.symmetric_difference_with_key(other, f)
    }

    /// Keys in exactly one map are kept; a key in both keeps `f(&k, a, b)` if `Some`.
    #[must_use]
    pub fn symmetric_difference_with_key<F>(self, other: Self, mut f: F) -> Self
    where
        F: FnMut(&K, V, V) -> Option<V>,
    {
        self.merge(other, |m| match m {
            Merged::Left(k, v) | Merged::Right(k, v) => Some((k, v)),
            Merged::Both(k, a, k2, b) => {
                drop(k2);
                f(&k, a, b).map(|v| (k, v))
            }
        })
    }

    /// Entries of `self` whose key is not in `other`.
    #[must_use]
    pub fn relative_complement(mut self, other: Self) -> Self {
        if other.len().saturating_mul(FOLD_RATIO) <= self.len() {
            for (k, _) in other.iter() {
                self.remove(k);
            }
            drop(other);
            return self;
        }
        self.merge(other, |m| match m {
            Merged::Left(k, v) => Some((k, v)),
            _ => None,
        })
    }

    /// Entries of `self` whose key is also in `other`.
    #[must_use]
    pub fn intersection(self, other: Self) -> Self {
        self.intersection_with_key(other, |_, a, _| a)
    }

    /// Keys in both maps, with values `f(self_value, other_value)`.
    #[must_use]
    pub fn intersection_with<B, C, F>(
        self,
        other: GenericOrdMap<K, B, P>,
        mut f: F,
    ) -> GenericOrdMap<K, C, P>
    where
        B: Clone,
        C: Clone,
        F: FnMut(V, B) -> C,
    {
        self.intersection_with_key(other, |_, a, b| f(a, b))
    }

    /// Keys in both maps, with values `f(&key, self_value, other_value)`.
    #[must_use]
    pub fn intersection_with_key<B, C, F>(
        self,
        other: GenericOrdMap<K, B, P>,
        mut f: F,
    ) -> GenericOrdMap<K, C, P>
    where
        B: Clone,
        C: Clone,
        F: FnMut(&K, V, B) -> C,
    {
        self.merge(other, |m| match m {
            Merged::Both(k, a, k2, b) => {
                drop(k2);
                let c = f(&k, a, b);
                Some((k, c))
            }
            _ => None,
        })
    }
}
