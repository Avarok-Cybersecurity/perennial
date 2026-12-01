//! The entry API: a view of one key's slot, occupied or vacant.

use core::mem;

use super::node::second;
use super::seek::{ByIndex, ByKey};
use super::GenericOrdMap;
use crate::shared_ptr::SharedPointerKind;

const PRESENT: &str = "an occupied entry's key is in the map";

/// A view into one key's slot of a map.
pub enum Entry<'a, K, V, P>
where
    K: Ord + Clone,
    V: Clone,
    P: SharedPointerKind,
{
    /// The key is in the map.
    Occupied(OccupiedEntry<'a, K, V, P>),
    /// The key is not in the map.
    Vacant(VacantEntry<'a, K, V, P>),
}

/// A view of a key that is in the map.
pub struct OccupiedEntry<'a, K, V, P>
where
    K: Ord + Clone,
    V: Clone,
    P: SharedPointerKind,
{
    map: &'a mut GenericOrdMap<K, V, P>,
    key: K,
}

/// A view of a key that is not in the map.
pub struct VacantEntry<'a, K, V, P>
where
    K: Ord + Clone,
    V: Clone,
    P: SharedPointerKind,
{
    map: &'a mut GenericOrdMap<K, V, P>,
    key: K,
}

impl<K: Ord + Clone, V: Clone, P: SharedPointerKind> GenericOrdMap<K, V, P> {
    /// The entry for `key`, for in-place inspection and editing.
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V, P> {
        if self.contains_key(&key) {
            Entry::Occupied(OccupiedEntry { map: self, key })
        } else {
            Entry::Vacant(VacantEntry { map: self, key })
        }
    }
}

impl<'a, K: Ord + Clone, V: Clone, P: SharedPointerKind> Entry<'a, K, V, P> {
    /// The value, inserting `default` first when the key is absent.
    pub fn or_insert(self, default: V) -> &'a mut V {
        self.or_insert_with(|| default)
    }

    /// The value, inserting `default()` first when the key is absent.
    pub fn or_insert_with<F: FnOnce() -> V>(self, default: F) -> &'a mut V {
        match self {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => e.insert(default()),
        }
    }

    /// The value, inserting `V::default()` first when the key is absent.
    pub fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(V::default)
    }

    /// The entry's key.
    pub fn key(&self) -> &K {
        match self {
            Entry::Occupied(e) => e.key(),
            Entry::Vacant(e) => e.key(),
        }
    }

    /// Applies `f` to the value when the key is present.
    #[must_use]
    pub fn and_modify<F: FnOnce(&mut V)>(mut self, f: F) -> Self {
        if let Entry::Occupied(e) = &mut self {
            f(e.get_mut());
        }
        self
    }
}

impl<'a, K: Ord + Clone, V: Clone, P: SharedPointerKind> OccupiedEntry<'a, K, V, P> {
    /// The key the entry was made for.
    pub fn key(&self) -> &K {
        &self.key
    }

    /// The stored value.
    pub fn get(&self) -> &V {
        self.map.get(&self.key).expect(PRESENT)
    }

    /// The stored value, mutable.
    pub fn get_mut(&mut self) -> &mut V {
        self.map.get_mut(&self.key).expect(PRESENT)
    }

    /// The stored value, mutable for the lifetime of the map borrow.
    pub fn into_mut(self) -> &'a mut V {
        let OccupiedEntry { map, key } = self;
        let entry = map.entry_mut(ByKey(&key)).expect(PRESENT);
        &mut entry.1
    }

    /// Replaces the value, returning the old one.
    pub fn insert(&mut self, value: V) -> V {
        mem::replace(self.get_mut(), value)
    }

    /// Removes the entry, returning its value.
    pub fn remove(self) -> V {
        second(self.remove_entry())
    }

    /// Removes the entry, returning the stored key and value.
    pub fn remove_entry(self) -> (K, V) {
        let OccupiedEntry { map, key } = self;
        let entry = map.remove_with_key(&key).expect(PRESENT);
        drop(key);
        entry
    }
}

impl<'a, K: Ord + Clone, V: Clone, P: SharedPointerKind> VacantEntry<'a, K, V, P> {
    /// The key the entry was made for.
    pub fn key(&self) -> &K {
        &self.key
    }

    /// Gives the key back.
    pub fn into_key(self) -> K {
        self.key
    }

    /// Inserts `value` under the entry's key and returns it, mutable.
    pub fn insert(self, value: V) -> &'a mut V {
        let VacantEntry { map, key } = self;
        let at = map.root_node().map_or(0, |r| r.rank(&key, false));
        map.insert(key, value);
        let entry = map
            .entry_mut(ByIndex(at))
            .expect("the entry was just inserted");
        &mut entry.1
    }
}
