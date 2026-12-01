// HashSet: every `same` row of docs/compat/hashset.md.

fn hashset_methods() {
    use std::collections::hash_map::RandomState;
    use std::rc::Rc;
    let e: cut::HashSet<i32> = cut::HashSet::new();
    assert!(e.is_empty());
    assert_eq!(e.len(), 0);
    assert_eq!(cut::HashSet::unit(4), cut::hashset![4]);
    let h: cut::HashSet<i32, RandomState> = cut::HashSet::with_hasher(RandomState::new());
    let shared = Rc::new(RandomState::new());
    let h2: cut::HashSet<i32, RandomState> = cut::HashSet::with_hasher(shared.clone());
    let _: &Rc<RandomState> = h.hasher();
    let n: cut::HashSet<String, RandomState> = h2.new_from();
    assert!(n.is_empty() && Rc::ptr_eq(n.hasher(), &shared));

    let mut s: cut::HashSet<i32> = cut::hashset![1, 2, 3];
    let it: cut::hashset::Iter<'_, i32> = s.iter();
    let mut items: Vec<i32> = it.copied().collect();
    items.sort();
    assert_eq!(items, [1, 2, 3]);
    assert!(s.contains(&1) && !s.contains(&4));
    let sub: cut::HashSet<i32> = cut::hashset![1, 2];
    assert!(sub.is_subset(&s) && s.is_subset(&s));
    assert!(sub.is_proper_subset(&s) && !s.is_proper_subset(&s));
    assert_eq!(s.insert(4), None);
    assert_eq!(s.insert(4), Some(4));
    assert_eq!(s.remove(&4), Some(4));
    assert_eq!(s.remove(&4), None);
    let u = s.update(9);
    assert_eq!((s.len(), u.len()), (3, 4));
    assert_eq!(u.without(&9), s);
    s.retain(|x| *x != 2);
    assert_eq!(s, cut::hashset![1, 3]);
    let mut c = s.clone();
    c.clear();
    assert!(c.is_empty());

    let a: cut::HashSet<i32> = cut::hashset![1, 2];
    let b: cut::HashSet<i32> = cut::hashset![2, 3];
    assert_eq!(a.clone().union(b.clone()), cut::hashset![1, 2, 3]);
    let all = cut::HashSet::unions(vec![a.clone(), b.clone(), cut::hashset![7]]);
    assert_eq!(all, cut::hashset![1, 2, 3, 7]);
    assert_eq!(a.clone().symmetric_difference(b.clone()), cut::hashset![1, 3]);
    assert_eq!(a.clone().relative_complement(b.clone()), cut::hashset![1]);
    assert_eq!(a.clone().intersection(b.clone()), cut::hashset![2]);
}

fn hashset_iterators_and_traits() {
    use std::collections::{BTreeSet, HashSet as StdSet};
    let s: cut::HashSet<i32> = cut::hashset![1, 2];
    let it: cut::hashset::Iter<'_, i32> = s.iter();
    exact(&it);
    fused(&it);
    assert_eq!(it.len(), 2);
    let order: Vec<i32> = s.iter().copied().collect();
    let ci: cut::hashset::ConsumingIter<i32> = s.clone().into_iter();
    exact(&ci);
    fused(&ci);
    assert_eq!(ci.collect::<Vec<_>>(), order);
    let mut refs = Vec::new();
    for x in &s {
        refs.push(*x);
    }
    assert_eq!(refs, order);

    let d: cut::HashSet<i32> = Default::default();
    assert!(d.is_empty() && s.clone() == s);
    assert_eq!(format!("{:?}", cut::hashset![5]), "{5}");
    assert_eq!(format!("{:?}", d), "{}");
    eq(&s);
    let b: cut::HashSet<i32> = cut::hashset![2, 3];
    assert_eq!(s.clone() + b.clone(), cut::hashset![1, 2, 3]);
    assert_eq!(&s + &b, cut::hashset![1, 2, 3]);
    assert_eq!(s.clone() * b.clone(), cut::hashset![2]);
    assert_eq!(&s * &b, cut::hashset![2]);
    let sum: cut::HashSet<i32> = vec![s.clone(), b.clone()].into_iter().sum();
    assert_eq!(sum, cut::hashset![1, 2, 3]);
    let mut strings: cut::HashSet<String> = cut::HashSet::new();
    strings.extend(vec!["a", "b"]);
    let collected: cut::HashSet<String> = vec!["a", "b", "a"].into_iter().collect();
    assert_eq!(strings, collected);

    type Hs = cut::HashSet<i32>;
    let expect: Hs = cut::hashset![1, 2];
    let vec = vec![1, 2, 2];
    assert_eq!(Hs::from(vec.clone()), expect);
    assert_eq!(Hs::from(&vec), expect);
    assert_eq!(Hs::from(&vec[..]), expect);
    let bt: BTreeSet<i32> = vec.iter().copied().collect();
    assert_eq!(Hs::from(&bt), expect);
    let ss: StdSet<i32> = vec.iter().copied().collect();
    assert_eq!(Hs::from(&ss), expect);
    assert_eq!(Hs::from(ss), expect);
    let v: cut::Vector<i32> = cut::vector![2, 1, 2];
    assert_eq!(Hs::from(&v), expect);
    assert_eq!(Hs::from(v), expect);
    let os: cut::OrdSet<i32> = cut::ordset![1, 2];
    assert_eq!(Hs::from(&os), expect);
    assert_eq!(Hs::from(os), expect);
    let (x, y) = ("x".to_string(), "y".to_string());
    let by_ref: cut::HashSet<&String> = cut::hashset![&x, &y];
    let owned: cut::HashSet<String> = cut::HashSet::from(&by_ref);
    assert_eq!(owned, cut::hashset!["x".to_string(), "y".to_string()]);
}

fn hashset_surface() {
    hashset_methods();
    hashset_iterators_and_traits();
}
