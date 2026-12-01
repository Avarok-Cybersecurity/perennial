//! In-place mutation. Writes unshare only the path they change (copy on write).

use alloc::vec::Vec;
use core::borrow::Borrow;
use core::hash::{BuildHasher, Hash};

use super::walk::{Walk, WalkMut};
use super::{GenericHashMap, IterMut};
use crate::shared_ptr::SharedPointerKind;

impl<K, V, S, P> GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// An iterator over `(&key, &mut value)` pairs, in the order of `iter`.
    pub fn iter_mut(&mut self) -> IterMut<'_, K, V, P> {
        IterMut::new(WalkMut::new(&mut self.trie))
    }

    /// A mutable reference to the value for `key`.
    pub fn get_mut<BK>(&mut self, key: &BK) -> Option<&mut V>
    where
        BK: Hash + Eq + ?Sized,
        K: Borrow<BK>,
    {
        self.get_key_value_mut(key).map(|(_, v)| v)
    }

    /// The stored key and a mutable reference to the value for `key`.
    pub fn get_key_value_mut<BK>(&mut self, key: &BK) -> Option<(&K, &mut V)>
    where
        BK: Hash + Eq + ?Sized,
        K: Borrow<BK>,
    {
        let hash = self.hash_key(key);
        self.trie.get_mut(hash, key).map(|(k, v)| (&*k, v))
    }

    /// Inserts `k → v` and returns the previous value. On an existing key both the stored
    /// key and the value are replaced.
    pub fn insert(&mut self, k: K, v: V) -> Option<V> {
        let hash = self.hash_key(&k);
        self.trie.insert(hash, (k, v), true).map(|(_, old)| old)
    }

    /// Removes `key` and returns its value.
    pub fn remove<BK>(&mut self, key: &BK) -> Option<V>
    where
        BK: Hash + Eq + ?Sized,
        K: Borrow<BK>,
    {
        self.remove_with_key(key).map(|(_, v)| v)
    }

    /// Removes `key` and returns the stored key and value.
    pub fn remove_with_key<BK>(&mut self, key: &BK) -> Option<(K, V)>
    where
        BK: Hash + Eq + ?Sized,
        K: Borrow<BK>,
    {
        let hash = self.hash_key(key);
        self.trie.remove(hash, key)
    }

    /// Keeps only the entries for which `f` returns true. `f` sees every entry once; if it
    /// panics, the map is unchanged.
    pub fn retain<F>(&mut self, mut f: F)
    where
        F: FnMut(&K, &V) -> bool,
    {
        let doomed: Vec<(u64, K)> = Walk::new(&self.trie)
            .filter(|(_, (k, v))| !f(k, v))
            .map(|(hash, (k, _))| (hash, k.clone()))
            .collect();
        for (hash, k) in doomed {
            self.trie.remove(hash, &k);
        }
    }
}
