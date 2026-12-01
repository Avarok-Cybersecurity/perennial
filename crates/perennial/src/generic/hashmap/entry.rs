//! The entry API. The key is hashed once, when the entry is made; no entry operation
//! rehashes it.

use core::hash::{BuildHasher, Hash};

use super::GenericHashMap;
use crate::shared_ptr::SharedPointerKind;

/// A view into one key's slot of a map: occupied or vacant.
pub enum Entry<'a, K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// The key is present.
    Occupied(OccupiedEntry<'a, K, V, S, P>),
    /// The key is absent.
    Vacant(VacantEntry<'a, K, V, S, P>),
}

/// An entry whose key is present.
pub struct OccupiedEntry<'a, K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    map: &'a mut GenericHashMap<K, V, S, P>,
    hash: u64,
    key: K,
}

/// An entry whose key is absent.
pub struct VacantEntry<'a, K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    map: &'a mut GenericHashMap<K, V, S, P>,
    hash: u64,
    key: K,
}

/// The message of the panic raised when a key's `Eq` stops finding the key it just found.
const LOST: &str = "HashMap entry: key no longer found (inconsistent Hash or Eq)";

impl<K, V, S, P> GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// The entry for `key`.
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V, S, P> {
        let hash = self.hash_key(&key);
        let map = self;
        if map.trie.get(hash, &key).is_some() {
            Entry::Occupied(OccupiedEntry { map, hash, key })
        } else {
            Entry::Vacant(VacantEntry { map, hash, key })
        }
    }
}

impl<'a, K, V, S, P> Entry<'a, K, V, S, P>
where
    K: 'a + Hash + Eq + Clone,
    V: 'a + Clone,
    S: 'a + BuildHasher,
    P: SharedPointerKind,
{
    /// The value, inserting `default` first if vacant.
    pub fn or_insert(self, default: V) -> &'a mut V {
        self.or_insert_with(|| default)
    }

    /// The value, inserting `default()` first if vacant.
    pub fn or_insert_with<F>(self, default: F) -> &'a mut V
    where
        F: FnOnce() -> V,
    {
        match self {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => e.insert(default()),
        }
    }

    /// The value, inserting `V::default()` first if vacant.
    pub fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(V::default)
    }

    /// The stored key if occupied, the key given to `entry` if vacant.
    pub fn key(&self) -> &K {
        match self {
            Entry::Occupied(e) => e.key(),
            Entry::Vacant(e) => e.key(),
        }
    }

    /// Runs `f` on the value if occupied.
    #[must_use]
    pub fn and_modify<F>(self, f: F) -> Self
    where
        F: FnOnce(&mut V),
    {
        match self {
            Entry::Occupied(mut e) => {
                f(e.get_mut());
                Entry::Occupied(e)
            }
            vacant => vacant,
        }
    }
}

impl<'a, K, V, S, P> OccupiedEntry<'a, K, V, S, P>
where
    K: 'a + Hash + Eq + Clone,
    V: 'a + Clone,
    S: 'a + BuildHasher,
    P: SharedPointerKind,
{
    fn stored(&self) -> &(K, V) {
        self.map.trie.get(self.hash, &self.key).expect(LOST)
    }

    /// The stored key.
    pub fn key(&self) -> &K {
        &self.stored().0
    }

    /// The value.
    pub fn get(&self) -> &V {
        &self.stored().1
    }

    /// The value, mutably.
    pub fn get_mut(&mut self) -> &mut V {
        &mut self.map.trie.get_mut(self.hash, &self.key).expect(LOST).1
    }

    /// The value, mutably, for as long as the map was borrowed.
    pub fn into_mut(self) -> &'a mut V {
        let OccupiedEntry { map, hash, key } = self;
        &mut map.trie.get_mut(hash, &key).expect(LOST).1
    }

    /// Replaces the value (the key stays) and returns the old one.
    pub fn insert(&mut self, value: V) -> V {
        core::mem::replace(self.get_mut(), value)
    }

    /// Removes the entry and returns its value.
    pub fn remove(self) -> V {
        self.remove_entry().1
    }

    /// Removes the entry and returns the stored key and value.
    pub fn remove_entry(self) -> (K, V) {
        self.map.trie.remove(self.hash, &self.key).expect(LOST)
    }
}

impl<'a, K, V, S, P> VacantEntry<'a, K, V, S, P>
where
    K: 'a + Hash + Eq + Clone,
    V: 'a + Clone,
    S: 'a + BuildHasher,
    P: SharedPointerKind,
{
    /// The key given to `entry`.
    pub fn key(&self) -> &K {
        &self.key
    }

    /// Gives the key back.
    pub fn into_key(self) -> K {
        self.key
    }

    /// Inserts `value` under the key and returns it, mutably.
    pub fn insert(self, value: V) -> &'a mut V {
        let VacantEntry { map, hash, key } = self;
        let probe = key.clone();
        map.trie.insert(hash, (key, value), true);
        &mut map.trie.get_mut(hash, &probe).expect(LOST).1
    }
}
