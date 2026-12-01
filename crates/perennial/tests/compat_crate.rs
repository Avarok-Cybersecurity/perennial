//! COMPAT rows of docs/compat/crate.md: macros, modules, `iter::unfold`, `shared_ptr` and the
//! `Generic*` structs. Feature rows are in `compat_crate_features.rs`, pools in
//! `compat_crate_pool.rs`.

use perennial::{get_in, hashmap, hashset, ordmap, ordset, update_in, vector};
use perennial::{HashMap, HashSet, OrdMap, OrdSet, Vector};

#[test]
fn vector_macro() {
    let empty: Vector<i32> = vector![];
    assert!(empty.is_empty());
    assert_eq!(vector![1, 2, 3], Vector::from(vec![1, 2, 3]));
    assert_eq!(vector![1, 2, 3,], Vector::from(vec![1, 2, 3]));
    let braces: Vector<&str> = vector! {"a"};
    assert_eq!(braces.len(), 1);
}

#[test]
fn hashmap_macro() {
    let empty: HashMap<i32, i32> = hashmap! {};
    assert!(empty.is_empty());
    let m = hashmap! {1 => "a", 2 => "b", 1 => "c"};
    assert_eq!((m.len(), m[&1], m[&2]), (2, "c", "b"));
    let trailing = hashmap! {1 => 2,};
    assert_eq!(trailing.get(&1), Some(&2));
}

#[test]
fn hashset_macro() {
    let empty: HashSet<i32> = hashset![];
    assert!(empty.is_empty());
    let s = hashset![1, 2, 2, 3];
    assert_eq!(s.len(), 3);
    assert_eq!(hashset![1,], hashset![1]);
}

#[test]
fn ordmap_macro() {
    let empty: OrdMap<i32, i32> = ordmap! {};
    assert!(empty.is_empty());
    let m = ordmap! {2 => "b", 1 => "a", 2 => "B"};
    assert_eq!(m.iter().collect::<Vec<_>>(), [(&1, &"a"), (&2, &"B")]);
}

#[test]
fn ordset_macro() {
    let empty: OrdSet<i32> = ordset![];
    assert!(empty.is_empty());
    assert_eq!(
        ordset![3, 1, 2, 1].into_iter().collect::<Vec<_>>(),
        [1, 2, 3]
    );
}

#[test]
fn get_in_macro() {
    assert_eq!(
        get_in![vector![vector![1, 2, 3], vector![4, 5, 6]], 1 => 2],
        Some(&6)
    );
    assert_eq!(get_in![vector![vector![1, 2, 3]], 5 => 0], None);
    let m = ordmap! {1 => 1};
    assert_eq!(get_in![m, &1], Some(&1));
    let hm = hashmap! {"a" => vector![1, 2]};
    assert_eq!(get_in![hm, &"a" => 0], Some(&1));
    assert_eq!(get_in![hm, &"b" => 0], None);
}

#[test]
fn update_in_macro() {
    let v = vector![vector![1, 2, 3], vector![4, 5, 6]];
    assert_eq!(
        update_in![v, 1 => 2, 1337],
        vector![vector![1, 2, 3], vector![4, 5, 1337]]
    );
    assert_eq!(v[1][2], 6, "the target is unchanged");
    assert_eq!(update_in![ordmap! {1 => 1}, 5, 9], ordmap! {1 => 1, 5 => 9});
    let hm = hashmap! {"a" => vector![1]};
    assert_eq!(update_in![hm, "a" => 0, 5], hashmap! {"a" => vector![5]});
    let nested = vector![hashmap! {"k" => vector![1, 2]}];
    assert_eq!(
        update_in![nested, 0 => "k" => 0, 9],
        vector![hashmap! {"k" => vector![9, 2]}]
    );
}

#[test]
#[should_panic(expected = "Vector::index_mut: index out of bounds")]
fn update_in_macro_missing_intermediate_index() {
    let _ = update_in![vector![vector![1]], 3 => 0, 9];
}

#[test]
#[should_panic(expected = "Vector::index_mut: index out of bounds")]
fn update_in_macro_missing_final_index() {
    let _ = update_in![vector![vector![1]], 0 => 4, 9];
}

#[test]
fn root_reexports() {
    let _: perennial::HashMap<i32, i32> = perennial::hashmap::HashMap::new();
    let _: perennial::HashSet<i32> = perennial::hashset::HashSet::new();
    let _: perennial::OrdMap<i32, i32> = perennial::ordmap::OrdMap::new();
    let _: perennial::OrdSet<i32> = perennial::ordset::OrdSet::new();
    let _: perennial::Vector<i32> = perennial::vector::Vector::new();
}

#[test]
fn hashmap_module() {
    use perennial::hashmap::{ConsumingIter, Entry, HashMap, Iter, IterMut, Keys, Values};
    use perennial::hashmap::{OccupiedEntry, VacantEntry};
    use std::collections::hash_map::RandomState;
    let mut m: HashMap<i32, i32> = hashmap! {1 => 1};
    let _: Iter<'_, i32, i32> = m.iter();
    let _: Keys<'_, i32, i32> = m.keys();
    let _: Values<'_, i32, i32> = m.values();
    let _: IterMut<'_, i32, i32> = m.iter_mut();
    let _: Option<OccupiedEntry<'_, i32, i32, RandomState>> = match m.entry(1) {
        Entry::Occupied(e) => Some(e),
        Entry::Vacant(_) => None,
    };
    let _: Option<VacantEntry<'_, i32, i32, RandomState>> = match m.entry(2) {
        Entry::Vacant(e) => Some(e),
        Entry::Occupied(_) => None,
    };
    let _: ConsumingIter<(i32, i32)> = m.into_iter();
}

#[test]
fn hashset_module() {
    use perennial::hashset::{ConsumingIter, HashSet, Iter};
    let s: HashSet<i32> = hashset![1];
    let _: Iter<'_, i32> = s.iter();
    let _: ConsumingIter<i32> = s.into_iter();
}

#[test]
fn ordmap_module() {
    use perennial::ordmap::{ConsumingIter, DiffItem, DiffIter, Entry, Iter, Keys, OrdMap};
    use perennial::ordmap::{OccupiedEntry, RangedIter, VacantEntry, Values};
    let mut m: OrdMap<i32, i32> = ordmap! {1 => 1, 2 => 2};
    let _: Iter<'_, i32, i32> = m.iter();
    let r: RangedIter<'_, i32, i32> = m.range(1..);
    assert_eq!(r.len(), 2);
    let _: Keys<'_, i32, i32> = m.keys();
    let _: Values<'_, i32, i32> = m.values();
    let other = m.update(3, 3);
    let mut d: DiffIter<'_, i32, i32> = m.diff(&other);
    assert_eq!(d.next(), Some(DiffItem::Add(&3, &3)));
    if let Entry::Occupied(e) = m.entry(1) {
        let _: OccupiedEntry<'_, i32, i32> = e;
    }
    if let Entry::Vacant(e) = m.entry(9) {
        let _: VacantEntry<'_, i32, i32> = e;
    }
    let _: ConsumingIter<(i32, i32)> = m.into_iter();
}

#[test]
fn ordset_module() {
    use perennial::ordset::{ConsumingIter, DiffItem, DiffIter, Iter, OrdSet, RangedIter};
    let s: OrdSet<i32> = ordset![1, 2];
    let _: Iter<'_, i32> = s.iter();
    let _: RangedIter<'_, i32> = s.range(..2);
    let t = s.update(3);
    let mut d: DiffIter<'_, i32> = s.diff(&t);
    assert_eq!(d.next(), Some(DiffItem::Add(&3)));
    let _: ConsumingIter<i32> = s.into_iter();
}

#[test]
fn vector_module() {
    use perennial::vector::{Chunks, ChunksMut, ConsumingIter, Focus, FocusMut, Iter, IterMut};
    let mut v: perennial::vector::Vector<i32> = vector![1, 2, 3];
    let _: Iter<'_, i32> = v.iter();
    let _: IterMut<'_, i32> = v.iter_mut();
    let _: Chunks<'_, i32> = v.leaves();
    let _: ChunksMut<'_, i32> = v.leaves_mut();
    let _: Focus<'_, i32> = v.focus();
    let _: FocusMut<'_, i32> = v.focus_mut();
    let _: ConsumingIter<i32> = v.into_iter();
}

#[test]
fn iter_module() {
    let it = perennial::iter::unfold(0, |s| (s < 3).then_some((s, s + 1)));
    assert_eq!(it.collect::<Vec<_>>(), [0, 1, 2]);
}

#[test]
fn unfold() {
    let doubles = perennial::iter::unfold(1, |s| if s > 20 { None } else { Some((s, s * 2)) });
    assert_eq!(doubles.collect::<Vec<_>>(), [1, 2, 4, 8, 16]);
    let none = perennial::iter::unfold((), |()| None::<((), ())>);
    assert_eq!(none.count(), 0);
}

#[test]
fn shared_ptr_module() {
    use perennial::shared_ptr::{ArcK, DefaultSharedPtr, RcK, SharedPointerKind};
    fn kind<P: SharedPointerKind>() {}
    kind::<RcK>();
    kind::<ArcK>();
    kind::<DefaultSharedPtr>();
}

#[test]
fn shared_pointer_kind() {
    use perennial::shared_ptr::{ArcK, SharedPointerKind};
    let mut a = ArcK::new(1);
    let b = a.clone();
    assert!(ArcK::ptr_eq(&a, &b));
    *ArcK::make_mut(&mut a) = 2;
    assert_eq!((*a, *b), (2, 1));
}

#[test]
fn rc_k() {
    let v = perennial::GenericVector::<i32, perennial::shared_ptr::RcK>::from(vec![1, 2]);
    assert_eq!(v.iter().sum::<i32>(), 3);
}

#[test]
fn arc_k() {
    fn send<T: Send + Sync>(_: &T) {}
    let v = perennial::GenericVector::<i32, perennial::shared_ptr::ArcK>::from(vec![1, 2]);
    send(&v);
}

#[test]
fn default_shared_ptr() {
    let v: perennial::GenericVector<i32, perennial::shared_ptr::DefaultSharedPtr> = vector![1];
    let _: perennial::Vector<i32> = v;
}

#[test]
fn generic_vector() {
    let v: perennial::GenericVector<i32, perennial::shared_ptr::RcK> = (0..5).collect();
    assert_eq!(v.len(), 5);
}

#[test]
fn generic_hash_map() {
    use std::collections::hash_map::RandomState;
    let m: perennial::GenericHashMap<i32, i32, RandomState, perennial::shared_ptr::RcK> =
        (0..5).map(|i| (i, i)).collect();
    assert_eq!(m.len(), 5);
}

#[test]
fn generic_hash_set() {
    use std::collections::hash_map::RandomState;
    let s: perennial::GenericHashSet<i32, RandomState, perennial::shared_ptr::RcK> =
        (0..5).collect();
    assert_eq!(s.len(), 5);
}

#[test]
fn generic_ord_map() {
    let m: perennial::GenericOrdMap<i32, i32, perennial::shared_ptr::RcK> =
        (0..5).map(|i| (i, i)).collect();
    assert_eq!(m.get_max(), Some(&(4, 4)));
}

#[test]
fn generic_ord_set() {
    let s: perennial::GenericOrdSet<i32, perennial::shared_ptr::RcK> = (0..5).collect();
    assert_eq!(s.get_max(), Some(&4));
}
