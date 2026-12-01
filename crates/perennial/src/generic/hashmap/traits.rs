//! Standard trait implementations: cloning, formatting, equality, ordering, hashing and
//! indexing.

use alloc::vec::Vec;
use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt;
use core::hash::{BuildHasher, Hash, Hasher};
use core::ops::{Index, IndexMut};

use super::digest::hash_unordered;
use super::GenericHashMap;
use crate::shared_ptr::SharedPointerKind;

impl<K, V, S, P: SharedPointerKind> Clone for GenericHashMap<K, V, S, P> {
    /// O(1): shares the structure and the hasher.
    fn clone(&self) -> Self {
        GenericHashMap {
            trie: self.trie.clone(),
            hasher: self.hasher.clone(),
            #[cfg(feature = "pool")]
            pool: self.pool.clone(),
        }
    }
}

impl<K, V, S, P> Default for GenericHashMap<K, V, S, P>
where
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    fn default() -> Self {
        Self::with_shared_hasher(P::new(S::default()))
    }
}

impl<K: fmt::Debug, V: fmt::Debug, S, P: SharedPointerKind> fmt::Debug
    for GenericHashMap<K, V, S, P>
{
    /// `{k: v, ...}` in iteration order.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<K, V, S1, S2, P1, P2> PartialEq<GenericHashMap<K, V, S2, P2>> for GenericHashMap<K, V, S1, P1>
where
    K: Hash + Eq,
    V: PartialEq,
    S1: BuildHasher,
    S2: BuildHasher,
    P1: SharedPointerKind,
    P2: SharedPointerKind,
{
    /// Content equality, independent of hasher instances; no identity short-cut.
    fn eq(&self, other: &GenericHashMap<K, V, S2, P2>) -> bool {
        self.len() == other.len()
            && self
                .iter()
                .all(|(k, v)| other.get(k).is_some_and(|w| v == w))
    }
}

impl<K: Hash + Eq, V: Eq, S: BuildHasher, P: SharedPointerKind> Eq for GenericHashMap<K, V, S, P> {}

/// The entries of `map` sorted by key.
fn sorted<K: Ord, V, S, P: SharedPointerKind>(map: &GenericHashMap<K, V, S, P>) -> Vec<(&K, &V)> {
    let mut entries: Vec<(&K, &V)> = map.iter().collect();
    entries.sort_unstable_by(|a, b| a.0.cmp(b.0));
    entries
}

impl<K, V, S, P> PartialOrd for GenericHashMap<K, V, S, P>
where
    K: Hash + Ord,
    V: PartialOrd,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// Lexicographic over the entries sorted by key (independent of hasher instances).
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        sorted(self).into_iter().partial_cmp(sorted(other))
    }
}

impl<K, V, S, P> Ord for GenericHashMap<K, V, S, P>
where
    K: Hash + Ord,
    V: Ord,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// Lexicographic over the entries sorted by key (independent of hasher instances).
    fn cmp(&self, other: &Self) -> Ordering {
        sorted(self).into_iter().cmp(sorted(other))
    }
}

impl<K: Hash, V: Hash, S, P: SharedPointerKind> Hash for GenericHashMap<K, V, S, P> {
    /// Order-independent: equal maps hash equally whatever their hashers.
    fn hash<H: Hasher>(&self, state: &mut H) {
        hash_unordered(self.len(), self.iter(), state);
    }
}

impl<BK, K, V, S, P> Index<&BK> for GenericHashMap<K, V, S, P>
where
    BK: Hash + Eq + ?Sized,
    K: Hash + Eq + Borrow<BK>,
    S: BuildHasher,
    P: SharedPointerKind,
{
    type Output = V;

    /// # Panics
    /// When `key` is absent: `HashMap::index: invalid key`.
    fn index(&self, key: &BK) -> &V {
        match self.get(key) {
            Some(v) => v,
            None => panic!("HashMap::index: invalid key"),
        }
    }
}

impl<BK, K, V, S, P> IndexMut<&BK> for GenericHashMap<K, V, S, P>
where
    BK: Hash + Eq + ?Sized,
    K: Hash + Eq + Clone + Borrow<BK>,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// # Panics
    /// When `key` is absent: `HashMap::index_mut: invalid key`.
    fn index_mut(&mut self, key: &BK) -> &mut V {
        match self.get_mut(key) {
            Some(v) => v,
            None => panic!("HashMap::index_mut: invalid key"),
        }
    }
}

impl<K, V, S, P: SharedPointerKind> AsRef<GenericHashMap<K, V, S, P>>
    for GenericHashMap<K, V, S, P>
{
    fn as_ref(&self) -> &Self {
        self
    }
}
