//! In-place mutation. Each method copies only the shared nodes on its path.

use core::borrow::Borrow;

use super::insert::insert_root;
use super::node::second;
use super::remove::remove_root;
use super::seek::{entry_mut, ByIndex, ByKey, Seek};
use super::GenericOrdMap;
use crate::shared_ptr::SharedPointerKind;

impl<K: Ord + Clone, V: Clone, P: SharedPointerKind> GenericOrdMap<K, V, P> {
    pub(crate) fn entry_mut<S: Seek<K, V, P>>(&mut self, seek: S) -> Option<&mut (K, V)> {
        entry_mut(self.root.as_mut()?, seek)
    }

    pub(crate) fn remove_entry_by<S: Seek<K, V, P>>(&mut self, seek: S) -> Option<(K, V)> {
        remove_root(&mut self.root, seek)
    }

    /// Removes the entry with the smallest key.
    pub(crate) fn pop_first(&mut self) -> Option<(K, V)> {
        self.remove_entry_by(ByIndex(0))
    }

    /// Removes the entry with the largest key.
    pub(crate) fn pop_last(&mut self) -> Option<(K, V)> {
        let last = self.len().checked_sub(1)?;
        self.remove_entry_by(ByIndex(last))
    }

    /// Inserts an entry, returning the entry it replaced (key object included).
    pub(crate) fn insert_entry(&mut self, key: K, value: V) -> Option<(K, V)> {
        insert_root::<K, V, P>(&mut self.root, (key, value))
    }

    /// A mutable reference to the value stored for `key`.
    pub fn get_mut<BK>(&mut self, key: &BK) -> Option<&mut V>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        self.entry_mut(ByKey(key)).map(|e| &mut e.1)
    }

    /// The stored key and a mutable reference to the value for `key`.
    pub fn get_key_value_mut<BK>(&mut self, key: &BK) -> Option<(&K, &mut V)>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        self.entry_mut(ByKey(key)).map(|e| (&e.0, &mut e.1))
    }

    /// The entry with the greatest key less than or equal to `key`, with its
    /// value mutable.
    pub fn get_prev_mut<BK>(&mut self, key: &BK) -> Option<(&K, &mut V)>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        let i = self.root_node()?.rank(key, true).checked_sub(1)?;
        self.entry_mut(ByIndex(i)).map(|e| (&e.0, &mut e.1))
    }

    /// The entry with the least key greater than or equal to `key`, with its
    /// value mutable.
    pub fn get_next_mut<BK>(&mut self, key: &BK) -> Option<(&K, &mut V)>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        let i = self.root_node()?.rank(key, false);
        self.entry_mut(ByIndex(i)).map(|e| (&e.0, &mut e.1))
    }

    /// Inserts `value` for `key`, returning the previous value. An existing
    /// equal key is replaced by `key` as well.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.insert_entry(key, value).map(second)
    }

    /// Removes the entry for `key`, returning its value.
    pub fn remove<BK>(&mut self, key: &BK) -> Option<V>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        self.remove_with_key(key).map(second)
    }

    /// Removes the entry for `key`, returning the stored key and value.
    pub fn remove_with_key<BK>(&mut self, key: &BK) -> Option<(K, V)>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        self.remove_entry_by(ByKey(key))
    }
}
