//! Persistent operations: each returns a new map and leaves the receiver untouched.

use core::borrow::Borrow;
use core::hash::{BuildHasher, Hash};

use super::GenericHashMap;
use crate::shared_ptr::SharedPointerKind;

impl<K, V, S, P> GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// A copy with `k → v` inserted (overwriting).
    #[must_use]
    pub fn update(&self, k: K, v: V) -> Self {
        let mut out = self.clone();
        out.insert(k, v);
        out
    }

    /// A copy with `k → f(old, v)` if `k` was present, else `k → v`.
    #[must_use]
    pub fn update_with<F>(&self, k: K, v: V, f: F) -> Self
    where
        F: FnOnce(V, V) -> V,
    {
        self.update_with_key(k, v, |_, old, new| f(old, new))
    }

    /// A copy with `k → f(&k, old, v)` if `k` was present, else `k → v`.
    #[must_use]
    pub fn update_with_key<F>(&self, k: K, v: V, f: F) -> Self
    where
        F: FnOnce(&K, V, V) -> V,
    {
        let value = match self.get(&k) {
            Some(old) => f(&k, old.clone(), v),
            None => v,
        };
        self.update(k, value)
    }

    /// The previous value (cloned) and a copy with `k → f(&k, &old, v)` if `k` was
    /// present, else `k → v`; `f` runs only when `k` was present.
    #[must_use]
    pub fn update_lookup_with_key<F>(&self, k: K, v: V, f: F) -> (Option<V>, Self)
    where
        F: FnOnce(&K, &V, V) -> V,
    {
        let old = self.get(&k).cloned();
        let value = match &old {
            Some(old) => f(&k, old, v),
            None => v,
        };
        (old, self.update(k, value))
    }

    /// A copy where `f(current value)` decides the entry for `k`: `Some` stores, `None`
    /// removes.
    #[must_use]
    pub fn alter<F>(&self, f: F, k: K) -> Self
    where
        F: FnOnce(Option<V>) -> Option<V>,
    {
        match f(self.get(&k).cloned()) {
            Some(v) => self.update(k, v),
            None => self.without(&k),
        }
    }

    /// A copy without `key` (an unchanged copy when absent).
    #[must_use]
    pub fn without<BK>(&self, key: &BK) -> Self
    where
        BK: Hash + Eq + ?Sized,
        K: Borrow<BK>,
    {
        let mut out = self.clone();
        out.remove(key);
        out
    }

    /// The value for `key` and a copy without it; `None` when absent.
    #[must_use]
    pub fn extract<BK>(&self, key: &BK) -> Option<(V, Self)>
    where
        BK: Hash + Eq + ?Sized,
        K: Borrow<BK>,
    {
        self.extract_with_key(key).map(|(_, v, out)| (v, out))
    }

    /// The stored key, its value and a copy without them; `None` when absent.
    #[must_use]
    pub fn extract_with_key<BK>(&self, key: &BK) -> Option<(K, V, Self)>
    where
        BK: Hash + Eq + ?Sized,
        K: Borrow<BK>,
    {
        let mut out = self.clone();
        let (k, v) = out.remove_with_key(key)?;
        Some((k, v, out))
    }
}
