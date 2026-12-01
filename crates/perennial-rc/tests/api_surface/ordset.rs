// OrdSet: every `same` row of docs/compat/ordset.md. `range` is left out: its iterator type
// differs (01:range-type).

fn ordset_methods() {
    let e: cut::OrdSet<i32> = cut::OrdSet::new();
    assert!(e.is_empty());
    assert_eq!(e.len(), 0);
    assert_eq!((e.get_min(), e.get_max()), (None, None));
    assert_eq!(cut::OrdSet::unit(4), cut::ordset![4]);
    let mut s: cut::OrdSet<i32> = cut::ordset![10, 20, 30];
    assert_eq!((s.get_min(), s.get_max()), (Some(&10), Some(&30)));
    let it: cut::ordset::Iter<'_, i32> = s.iter();
    assert_eq!(it.copied().collect::<Vec<_>>(), [10, 20, 30]);
    assert!(s.contains(&20) && !s.contains(&21));
    assert_eq!((s.get_prev(&20), s.get_prev(&25), s.get_prev(&5)), (Some(&20), Some(&20), None));
    assert_eq!((s.get_next(&20), s.get_next(&25), s.get_next(&35)), (Some(&20), Some(&30), None));
    let sub: cut::OrdSet<i32> = cut::ordset![10];
    assert!(sub.is_subset(&s) && s.is_subset(&s));
    assert!(sub.is_proper_subset(&s) && !s.is_proper_subset(&s));

    let other = s.update(25).without(&10);
    let diff: cut::ordset::DiffIter<'_, i32> = s.diff(&other);
    let items: Vec<cut::ordset::DiffItem<'_, i32>> = diff.collect();
    assert_eq!(items, vec![cut::ordset::DiffItem::Remove(&10), cut::ordset::DiffItem::Add(&25)]);
    assert_eq!(format!("{:?}", items[1]), "Add(25)");
    eq(&items[0]);

    assert_eq!(s.insert(40), None);
    assert_eq!(s.insert(40), Some(40));
    assert_eq!(s.remove(&40), Some(40));
    assert_eq!(s.remove(&40), None);
    assert_eq!((s.remove_min(), s.remove_max()), (Some(10), Some(30)));
    assert_eq!(e.clone().remove_min(), None);
    assert_eq!(e.clone().remove_max(), None);
    let u = s.update(5);
    assert_eq!((s.len(), u.len()), (1, 2));
    assert_eq!(u.without(&5), s);
    assert_eq!(u.without_min(), (Some(5), cut::ordset![20]));
    assert_eq!(u.without_max(), (Some(20), cut::ordset![5]));
    let mut c = u.clone();
    c.clear();
    assert!(c.is_empty());
}

fn ordset_algebra() {
    let a: cut::OrdSet<i32> = cut::ordset![1, 2];
    let b: cut::OrdSet<i32> = cut::ordset![2, 3];
    assert_eq!(a.clone().union(b.clone()), cut::ordset![1, 2, 3]);
    let all = cut::OrdSet::unions(vec![a.clone(), b.clone(), cut::ordset![7]]);
    assert_eq!(all, cut::ordset![1, 2, 3, 7]);
    assert_eq!(a.clone().symmetric_difference(b.clone()), cut::ordset![1, 3]);
    assert_eq!(a.clone().relative_complement(b.clone()), cut::ordset![1]);
    assert_eq!(a.clone().intersection(b.clone()), cut::ordset![2]);
    let s: cut::OrdSet<i32> = (1..=5).collect();
    assert_eq!(s.clone().split(&3), (cut::ordset![1, 2], cut::ordset![4, 5]));
    assert_eq!(s.clone().split_member(&3), (cut::ordset![1, 2], true, cut::ordset![4, 5]));
    assert!(!s.clone().split_member(&9).1);
    assert_eq!(s.take(2), cut::ordset![1, 2]);
    assert_eq!(s.take(9), s);
    assert_eq!(s.skip(3), cut::ordset![4, 5]);
    assert!(s.skip(9).is_empty());
}

fn ordset_iterators_and_traits() {
    use std::collections::{BTreeSet, HashSet as StdSet};
    let s: cut::OrdSet<i32> = cut::ordset![3, 1, 2];
    let mut it: cut::ordset::Iter<'_, i32> = s.iter();
    de(&it);
    exact(&it);
    assert_eq!((it.len(), it.next_back(), it.next()), (3, Some(&3), Some(&1)));
    let ci: cut::ordset::ConsumingIter<i32> = s.clone().into_iter();
    assert_eq!(ci.collect::<Vec<_>>(), [1, 2, 3]);
    let mut refs = Vec::new();
    for x in &s {
        refs.push(*x);
    }
    assert_eq!(refs, [1, 2, 3]);

    let d: cut::OrdSet<i32> = Default::default();
    assert!(d.is_empty() && s.clone() == s);
    assert_eq!(format!("{:?}", s), "{1, 2, 3}");
    assert_eq!(format!("{:?}", d), "{}");
    eq(&s);
    ord(&s);
    assert!(cut::ordset![1, 2] < cut::ordset![1, 3]);
    assert_eq!(s.partial_cmp(&s), Some(std::cmp::Ordering::Equal));
    assert_eq!(s.cmp(&cut::ordset![0]), std::cmp::Ordering::Greater);
    assert_eq!(hash_of(&s), hash_seq(&[1, 2, 3]));
    let b: cut::OrdSet<i32> = cut::ordset![3, 4];
    assert_eq!(s.clone() + b.clone(), cut::ordset![1, 2, 3, 4]);
    assert_eq!(&s + &b, cut::ordset![1, 2, 3, 4]);
    assert_eq!(s.clone() * b.clone(), cut::ordset![3]);
    assert_eq!(&s * &b, cut::ordset![3]);
    let sum: cut::OrdSet<i32> = vec![s.clone(), b.clone()].into_iter().sum();
    assert_eq!(sum, cut::ordset![1, 2, 3, 4]);
    let mut strings: cut::OrdSet<String> = cut::OrdSet::new();
    strings.extend(vec!["b", "a"]);
    let collected: cut::OrdSet<String> = vec!["a", "b", "a"].into_iter().collect();
    assert_eq!(strings, collected);

    type Os = cut::OrdSet<i32>;
    let expect: Os = cut::ordset![1, 2];
    let vec = vec![2, 1, 2];
    assert_eq!(Os::from(vec.clone()), expect);
    assert_eq!(Os::from(&vec), expect);
    assert_eq!(Os::from(&vec[..]), expect);
    let bt: BTreeSet<i32> = vec.iter().copied().collect();
    assert_eq!(Os::from(&bt), expect);
    assert_eq!(Os::from(bt), expect);
    let ss: StdSet<i32> = vec.iter().copied().collect();
    assert_eq!(Os::from(&ss), expect);
    assert_eq!(Os::from(ss), expect);
    let hs: cut::HashSet<i32> = cut::hashset![1, 2];
    assert_eq!(Os::from(&hs), expect);
    assert_eq!(Os::from(hs), expect);
    let (x, y) = ("x".to_string(), "y".to_string());
    let by_ref: cut::OrdSet<&String> = cut::ordset![&y, &x];
    let owned: cut::OrdSet<String> = cut::OrdSet::from(&by_ref);
    assert_eq!(owned, cut::ordset!["x".to_string(), "y".to_string()]);
}

fn ordset_surface() {
    ordset_methods();
    ordset_algebra();
    ordset_iterators_and_traits();
}
