//! Set-like combinations of two maps (both consumed). The result keeps `self`'s hasher.
//! When both maps share a hasher instance, stored hashes are reused instead of rehashing.

use core::hash::{BuildHasher, Hash};

use super::walk::Drain;
use super::GenericHashMap;
use crate::shared_ptr::SharedPointerKind;

impl<K, V, S, P> GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// `hash` (computed by `other`'s hasher) translated to this map's hasher.
    fn hash_from(&self, other: &P::Pointer<S>, hash: u64, key: &K) -> u64 {
        if P::ptr_eq(&self.hasher, other) {
            hash
        } else {
            self.hash_key(key)
        }
    }

    /// Keys in either map; for keys in both, `self`'s value (and key) wins.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        let shared = P::ptr_eq(&self.hasher, &other.hasher);
        let (mut out, rest, replace) = if shared && other.len() > self.len() {
            (other, self, true)
        } else {
            (self, other, false)
        };
        for (hash, item) in Drain::new(rest.trie) {
            let hash = out.hash_from(&rest.hasher, hash, &item.0);
            out.trie.insert(hash, item, replace);
        }
        out
    }

    /// Keys in either map; for keys in both, `f(self_value, other_value)`.
    #[must_use]
    pub fn union_with<F>(self, other: Self, mut f: F) -> Self
    where
        F: FnMut(V, V) -> V,
    {
        self.union_with_key(other, |_, a, b| f(a, b))
    }

    /// Keys in either map; for keys in both, `f(&key, self_value, other_value)`.
    #[must_use]
    pub fn union_with_key<F>(self, other: Self, mut f: F) -> Self
    where
        F: FnMut(&K, V, V) -> V,
    {
        self.symmetric_difference_with_key(other, |k, a, b| Some(f(k, a, b)))
    }

    /// The union of all `maps`, folded from the left (the leftmost value wins).
    #[must_use]
    pub fn unions<I>(maps: I) -> Self
    where
        S: Default,
        I: IntoIterator<Item = Self>,
    {
        Self::fold(maps, Self::union)
    }

    /// The union of all `maps`, combining shared keys with `f`, folded from the left.
    #[must_use]
    pub fn unions_with<I, F>(maps: I, f: F) -> Self
    where
        S: Default,
        I: IntoIterator<Item = Self>,
        F: Fn(V, V) -> V,
    {
        Self::fold(maps, |acc, m| acc.union_with(m, &f))
    }

    /// The union of all `maps`, combining shared keys with `f`, folded from the left.
    #[must_use]
    pub fn unions_with_key<I, F>(maps: I, f: F) -> Self
    where
        S: Default,
        I: IntoIterator<Item = Self>,
        F: Fn(&K, V, V) -> V,
    {
        Self::fold(maps, |acc, m| acc.union_with_key(m, &f))
    }

    fn fold<I, F>(maps: I, f: F) -> Self
    where
        S: Default,
        I: IntoIterator<Item = Self>,
        F: FnMut(Self, Self) -> Self,
    {
        let mut maps = maps.into_iter();
        match maps.next() {
            Some(first) => maps.fold(first, f),
            None => Self::with_shared_hasher(P::new(S::default())),
        }
    }

    /// The symmetric difference (a historical alias kept for im compatibility).
    #[deprecated(note = "use symmetric_difference or relative_complement instead")]
    #[must_use]
    pub fn difference(self, other: Self) -> Self {
        self.symmetric_difference(other)
    }

    /// Keys in exactly one of the two maps.
    #[must_use]
    pub fn symmetric_difference(self, other: Self) -> Self {
        self.symmetric_difference_with_key(other, |_, _, _| None)
    }

    /// Alias of [`symmetric_difference_with`](Self::symmetric_difference_with).
    #[deprecated(note = "use symmetric_difference_with instead")]
    #[must_use]
    pub fn difference_with<F>(self, other: Self, f: F) -> Self
    where
        F: FnMut(V, V) -> Option<V>,
    {
        self.symmetric_difference_with(other, f)
    }

    /// Keys in exactly one map, plus shared keys for which `f(self_v, other_v)` is `Some`.
    #[must_use]
    pub fn symmetric_difference_with<F>(self, other: Self, mut f: F) -> Self
    where
        F: FnMut(V, V) -> Option<V>,
    {
        self.symmetric_difference_with_key(other, |_, a, b| f(a, b))
    }

    /// Alias of [`symmetric_difference_with_key`](Self::symmetric_difference_with_key).
    #[deprecated(note = "use symmetric_difference_with_key instead")]
    #[must_use]
    pub fn difference_with_key<F>(self, other: Self, f: F) -> Self
    where
        F: FnMut(&K, V, V) -> Option<V>,
    {
        self.symmetric_difference_with_key(other, f)
    }

    /// Keys in exactly one map, plus shared keys for which `f(&k, self_v, other_v)` is
    /// `Some`.
    #[must_use]
    pub fn symmetric_difference_with_key<F>(self, other: Self, mut f: F) -> Self
    where
        F: FnMut(&K, V, V) -> Option<V>,
    {
        let mut out = self;
        for (hash, (k, other_v)) in Drain::new(other.trie) {
            let hash = out.hash_from(&other.hasher, hash, &k);
            match out.trie.remove(hash, &k) {
                Some((self_k, self_v)) => {
                    if let Some(v) = f(&self_k, self_v, other_v) {
                        out.trie.insert(hash, (self_k, v), true);
                    }
                }
                None => {
                    out.trie.insert(hash, (k, other_v), true);
                }
            }
        }
        out
    }

    /// Entries of `self` whose keys are not in `other`.
    #[must_use]
    pub fn relative_complement(self, other: Self) -> Self {
        let mut out = self;
        for (hash, (k, _)) in super::walk::Walk::new(&other.trie) {
            let hash = out.hash_from(&other.hasher, hash, k);
            out.trie.remove(hash, k);
        }
        out
    }

    /// Entries of `self` whose keys are also in `other`.
    #[must_use]
    pub fn intersection(self, other: Self) -> Self {
        self.intersection_with_key(other, |_, v, _| v)
    }

    /// Keys in both maps, with values `f(self_v, other_v)`.
    #[must_use]
    pub fn intersection_with<B, C, F>(
        self,
        other: GenericHashMap<K, B, S, P>,
        mut f: F,
    ) -> GenericHashMap<K, C, S, P>
    where
        B: Clone,
        C: Clone,
        F: FnMut(V, B) -> C,
    {
        self.intersection_with_key(other, |_, a, b| f(a, b))
    }

    /// Keys in both maps, with values `f(&k, self_v, other_v)`.
    #[must_use]
    pub fn intersection_with_key<B, C, F>(
        self,
        other: GenericHashMap<K, B, S, P>,
        mut f: F,
    ) -> GenericHashMap<K, C, S, P>
    where
        B: Clone,
        C: Clone,
        F: FnMut(&K, V, B) -> C,
    {
        let mut other = other;
        let mut out = self.new_from();
        let shared = P::ptr_eq(&self.hasher, &other.hasher);
        for (hash, (k, v)) in Drain::new(self.trie) {
            let theirs = if shared { hash } else { other.hash_key(&k) };
            if let Some((_, b)) = other.trie.remove(theirs, &k) {
                let c = f(&k, v, b);
                out.trie.insert(hash, (k, c), true);
            }
        }
        out
    }
}
