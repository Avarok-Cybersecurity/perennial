//! Set algebra (both operands consumed). The result keeps `self`'s hasher.

use core::hash::{BuildHasher, Hash};

use super::GenericHashSet;
use crate::generic::hashmap::walk::Drain;
use crate::generic::hashmap::GenericHashMap;
use crate::shared_ptr::SharedPointerKind;

impl<A: Hash + Eq + Clone, S: BuildHasher, P: SharedPointerKind> GenericHashSet<A, S, P> {
    /// Elements in either set. Of two equal elements, the one from the smaller operand is
    /// stored (from `other` when the sizes are equal).
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        let other_wins = self.len() >= other.len();
        let shared = P::ptr_eq(self.hasher(), other.hasher());
        let (mut out, rest, replace) = if !other_wins && shared {
            (other, self, true)
        } else {
            (self, other, other_wins)
        };
        let reuse = P::ptr_eq(out.hasher(), rest.hasher());
        for (hash, item) in Drain::new(rest.map.trie) {
            let hash = if reuse {
                hash
            } else {
                out.map.hash_key(&item.0)
            };
            out.map.trie.insert(hash, item, replace);
        }
        out
    }

    /// The union of all `sets`, folded from the left.
    #[must_use]
    pub fn unions<I>(sets: I) -> Self
    where
        I: IntoIterator<Item = Self>,
        S: Default,
    {
        let mut sets = sets.into_iter();
        match sets.next() {
            Some(first) => sets.fold(first, Self::union),
            None => GenericHashSet {
                map: GenericHashMap::with_shared_hasher(P::new(S::default())),
            },
        }
    }

    /// The symmetric difference (a historical alias kept for im compatibility).
    #[deprecated(note = "use symmetric_difference or relative_complement instead")]
    #[must_use]
    pub fn difference(self, other: Self) -> Self {
        self.symmetric_difference(other)
    }

    /// Elements in exactly one of the two sets.
    #[must_use]
    pub fn symmetric_difference(self, other: Self) -> Self {
        GenericHashSet {
            map: self.map.symmetric_difference(other.map),
        }
    }

    /// Elements of `self` not in `other`.
    #[must_use]
    pub fn relative_complement(self, other: Self) -> Self {
        GenericHashSet {
            map: self.map.relative_complement(other.map),
        }
    }

    /// Elements in both sets; the element stored is `other`'s.
    #[must_use]
    pub fn intersection(self, other: Self) -> Self {
        let mut out = self.new_from();
        let shared = P::ptr_eq(self.hasher(), other.hasher());
        for (hash, item) in Drain::new(other.map.trie) {
            let mine = if shared {
                hash
            } else {
                self.map.hash_key(&item.0)
            };
            if self.map.trie.get(mine, &item.0).is_some() {
                out.map.trie.insert(mine, item, true);
            }
        }
        out
    }
}
