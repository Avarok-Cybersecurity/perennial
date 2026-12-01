//! Building, combining and converting maps: `FromIterator`, `Extend`, `IntoIterator`,
//! `Add`, `Sum` and the `From` conversions.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::borrow::Borrow;
use core::hash::{BuildHasher, Hash};
use core::iter::Sum;
use core::ops::Add;

use super::walk::{Drain, Walk};
use super::{ConsumingIter, GenericHashMap, Iter};
use crate::shared_ptr::SharedPointerKind;

impl<K, V, S, P> FromIterator<(K, V)> for GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    /// Later duplicates overwrite earlier ones.
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut map = Self::default();
        map.extend(iter);
        map
    }
}

impl<K, V, RK, RV, S, P> Extend<(RK, RV)> for GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone + From<RK>,
    V: Clone + From<RV>,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// Inserts each pair, converting it with `From`; later items overwrite.
    fn extend<I: IntoIterator<Item = (RK, RV)>>(&mut self, iter: I) {
        for (k, v) in iter {
            self.insert(From::from(k), From::from(v));
        }
    }
}

impl<K: Clone, V: Clone, S, P: SharedPointerKind> IntoIterator for GenericHashMap<K, V, S, P> {
    type Item = (K, V);
    type IntoIter = ConsumingIter<(K, V), P>;

    /// Same order as `iter`.
    fn into_iter(self) -> Self::IntoIter {
        ConsumingIter::new(Drain::new(self.trie))
    }
}

impl<'a, K, V, S, P: SharedPointerKind> IntoIterator for &'a GenericHashMap<K, V, S, P> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V, P>;

    fn into_iter(self) -> Self::IntoIter {
        Iter::new(Walk::new(&self.trie))
    }
}

impl<K, V, S, P> Add for GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    type Output = Self;

    /// [`union`](GenericHashMap::union): `self`'s values win.
    fn add(self, other: Self) -> Self {
        self.union(other)
    }
}

impl<K, V, S, P> Add for &GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    type Output = GenericHashMap<K, V, S, P>;

    /// [`union`](GenericHashMap::union) of two clones: `self`'s values win.
    fn add(self, other: Self) -> Self::Output {
        self.clone().union(other.clone())
    }
}

impl<K, V, S, P> Sum for GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    /// [`unions`](GenericHashMap::unions): the leftmost value wins.
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        Self::unions(iter)
    }
}

impl<K, V, S, P> From<Vec<(K, V)>> for GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    fn from(v: Vec<(K, V)>) -> Self {
        v.into_iter().collect()
    }
}

impl<K, V, S, P> From<&Vec<(K, V)>> for GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    fn from(v: &Vec<(K, V)>) -> Self {
        v.as_slice().into()
    }
}

impl<K, V, S, P> From<&[(K, V)]> for GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    fn from(v: &[(K, V)]) -> Self {
        v.iter().cloned().collect()
    }
}

impl<K, V, S, P> From<BTreeMap<K, V>> for GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    fn from(m: BTreeMap<K, V>) -> Self {
        m.into_iter().collect()
    }
}

impl<K, V, S, P> From<&BTreeMap<K, V>> for GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    fn from(m: &BTreeMap<K, V>) -> Self {
        m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
}

#[cfg(feature = "std")]
impl<K, V, S, SS, P> From<std::collections::HashMap<K, V, SS>> for GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    fn from(m: std::collections::HashMap<K, V, SS>) -> Self {
        m.into_iter().collect()
    }
}

#[cfg(feature = "std")]
impl<K, V, S, SS, P> From<&std::collections::HashMap<K, V, SS>> for GenericHashMap<K, V, S, P>
where
    K: Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    fn from(m: &std::collections::HashMap<K, V, SS>) -> Self {
        m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
}

impl<'a, K, V, OK, OV, SA, SB, P> From<&GenericHashMap<&'a K, &'a V, SA, P>>
    for GenericHashMap<OK, OV, SB, P>
where
    K: Hash + Eq + ToOwned<Owned = OK> + ?Sized,
    V: ToOwned<Owned = OV> + ?Sized,
    OK: Hash + Eq + Clone + Borrow<K>,
    OV: Borrow<V> + Clone,
    SB: BuildHasher + Default,
    P: SharedPointerKind,
{
    /// An owning copy of a map of references.
    fn from(m: &GenericHashMap<&'a K, &'a V, SA, P>) -> Self {
        m.iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }
}
