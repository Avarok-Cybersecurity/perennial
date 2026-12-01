// OrdMap: basics, lookup and navigation, mutation, persistent operations, combinations and
// splitting (docs/compat/ordmap.md). `range` is left out: its `len` differs (01:range-len).

fn ordmap_lookup() {
    let e: cut::OrdMap<i32, i32> = cut::OrdMap::new();
    assert!(e.is_empty());
    assert_eq!(e.len(), 0);
    assert_eq!((e.get_min(), e.get_max()), (None, None));
    let u: cut::OrdMap<i32, i32> = cut::OrdMap::unit(1, 10);
    assert_eq!(u.len(), 1);
    let mut m: cut::OrdMap<i32, &str> = cut::ordmap! {10 => "a", 20 => "b", 30 => "c"};
    assert_eq!(m.get_min(), Some(&(10, "a")));
    assert_eq!(m.get_max(), Some(&(30, "c")));
    assert_eq!(cut::OrdMap::get(&m, &20), Some(&"b"));
    assert_eq!(m.get_key_value(&30), Some((&30, &"c")));
    assert!(m.contains_key(&10) && !m.contains_key(&11));
    assert_eq!(m.get_prev(&20), Some((&20, &"b")));
    assert_eq!(m.get_prev(&25), Some((&20, &"b")));
    assert_eq!(m.get_prev(&5), None);
    assert_eq!(m.get_next(&20), Some((&20, &"b")));
    assert_eq!(m.get_next(&25), Some((&30, &"c")));
    assert_eq!(m.get_next(&35), None);
    let it: cut::ordmap::Iter<'_, i32, &str> = m.iter();
    assert_eq!(it.map(|(k, _)| *k).collect::<Vec<_>>(), [10, 20, 30]);
    let keys: cut::ordmap::Keys<'_, i32, &str> = m.keys();
    assert_eq!(keys.copied().collect::<Vec<_>>(), [10, 20, 30]);
    let values: cut::ordmap::Values<'_, i32, &str> = m.values();
    assert_eq!(values.copied().collect::<Vec<_>>(), ["a", "b", "c"]);

    let other = m.update(20, "B").update(25, "x").without(&10);
    let diff: cut::ordmap::DiffIter<'_, i32, &str> = m.diff(&other);
    let items: Vec<cut::ordmap::DiffItem<'_, i32, &str>> = diff.collect();
    assert_eq!(
        items,
        vec![
            cut::ordmap::DiffItem::Remove(&10, &"a"),
            cut::ordmap::DiffItem::Update { old: (&20, &"b"), new: (&20, &"B") },
            cut::ordmap::DiffItem::Add(&25, &"x"),
        ]
    );
    assert_eq!(format!("{:?}", items[1]), r#"Update { old: (20, "b"), new: (20, "B") }"#);
    assert_eq!(format!("{:?}", items[0]), r#"Remove(10, "a")"#);
    assert_eq!(m.diff(&m.clone()).count(), 0);
    eq(&items[0]);

    let sub: cut::OrdMap<i32, &str> = cut::ordmap! {10 => "a"};
    assert!(sub.is_submap_by(&m, |a: &&str, b: &&str| a == b));
    assert!(sub.is_proper_submap_by(&m, |a: &&str, b: &&str| a == b));
    assert!(!m.is_proper_submap_by(&m, |a: &&str, b: &&str| a == b));
    assert!(sub.is_submap(&m) && m.is_submap(&m));
    assert!(sub.is_proper_submap(&m) && !m.is_proper_submap(&m));
    m.clear();
    assert!(m.is_empty());
}

fn ordmap_mutation() {
    let mut m: cut::OrdMap<i32, i32> = cut::ordmap! {1 => 10, 3 => 30};
    *m.get_mut(&1).unwrap() += 1;
    assert_eq!(m.get_mut(&2), None);
    let (k, v) = m.get_prev_mut(&2).unwrap();
    assert_eq!(*k, 1);
    *v += 1;
    let (k, v) = m.get_next_mut(&2).unwrap();
    assert_eq!(*k, 3);
    *v += 1;
    assert_eq!(m, cut::ordmap! {1 => 12, 3 => 31});
    assert_eq!(m.insert(2, 20), None);
    assert_eq!(m.insert(2, 21), Some(20));
    assert_eq!(m.remove(&2), Some(21));
    assert_eq!(m.remove(&2), None);
    m.insert(4, 40);
    assert_eq!(m.remove_with_key(&4), Some((4, 40)));
    let entry: cut::ordmap::Entry<'_, i32, i32> = m.entry(5);
    *entry.or_insert(0) += 5;
    assert_eq!(m.get(&5), Some(&5));
}

fn ordmap_persistent() {
    let m: cut::OrdMap<i32, i32> = cut::ordmap! {1 => 10};
    assert_eq!(m.update(2, 20).len(), 2);
    assert_eq!(m.clone().update_with(1, 5, |o, n| o + n)[&1], 15);
    assert_eq!(m.clone().update_with_key(1, 5, |k, o, n| k + o + n)[&1], 16);
    let (prev, next) = m.clone().update_lookup_with_key(1, 5, |_, o, n| o * n);
    assert_eq!((prev, next[&1]), (Some(10), 50));
    let (prev, next) = m.clone().update_lookup_with_key(2, 5, |_, o, n| o * n);
    assert_eq!((prev, next[&2]), (None, 5));
    assert_eq!(m.alter(|v| v.map(|x| x + 1), 1)[&1], 11);
    assert!(m.alter(|_| None, 1).is_empty());
    assert!(m.without(&1).is_empty());
    assert_eq!(m.without(&7), m);
    let (v, rest) = m.extract(&1).unwrap();
    assert_eq!((v, rest.len()), (10, 0));
    assert!(m.extract(&2).is_none());
    assert_eq!(m.extract_with_key(&1).map(|(k, v, r)| (k, v, r.len())), Some((1, 10, 0)));
}

fn ordmap_combinations() {
    let a: cut::OrdMap<i32, i32> = cut::ordmap! {1 => 1, 2 => 2};
    let b: cut::OrdMap<i32, i32> = cut::ordmap! {2 => 20, 3 => 30};
    let big: cut::OrdMap<i32, i32> = cut::ordmap! {2 => 200, 3 => 300, 4 => 400};
    let uw = a.clone().union_with(big.clone(), |x, y| x - y);
    assert_eq!(uw, cut::ordmap! {1 => 1, 2 => -198, 3 => 300, 4 => 400});
    assert_eq!(a.clone().union_with_key(b.clone(), |k, x, y| k + x + y)[&2], 24);
    let us = cut::OrdMap::unions_with(vec![a.clone(), b.clone(), big.clone()], |x, y| x + y);
    assert_eq!(us[&2], 222);
    let usk = cut::OrdMap::unions_with_key(vec![a.clone(), b.clone()], |k, x, y| k * (x + y));
    assert_eq!(usk[&2], 44);
    let sd = a.clone().symmetric_difference(b.clone());
    assert_eq!(sd, cut::ordmap! {1 => 1, 3 => 30});
    let sdw = a.clone().symmetric_difference_with(b.clone(), |x, y| Some(x + y));
    assert_eq!(sdw, cut::ordmap! {1 => 1, 2 => 22, 3 => 30});
    assert_eq!(a.clone().symmetric_difference_with(b.clone(), |_, _| None), sd);
    let sdk = a.clone().symmetric_difference_with_key(b.clone(), |k, x, y| Some(k + x + y));
    assert_eq!(sdk[&2], 24);
    assert_eq!(a.clone().relative_complement(b.clone()), cut::ordmap! {1 => 1});
    assert_eq!(a.clone().intersection(b.clone()), cut::ordmap! {2 => 2});
    let strs: cut::OrdMap<i32, &str> = cut::ordmap! {2 => "two", 5 => "five"};
    let iw: cut::OrdMap<i32, String> = a.clone().intersection_with(strs.clone(), |x, s| format!("{x}{s}"));
    assert_eq!(iw, cut::ordmap! {2 => "2two".to_string()});
    let iwk: cut::OrdMap<i32, usize> =
        a.clone().intersection_with_key(strs, |k, x, s| (k + x) as usize + s.len());
    assert_eq!(iwk, cut::ordmap! {2 => 7});
}

fn ordmap_splitting() {
    let m: cut::OrdMap<i32, i32> = (1..=5).map(|k| (k, k * 10)).collect();
    let (lo, hi) = m.split(&3);
    assert_eq!((lo, hi), (cut::ordmap! {1 => 10, 2 => 20}, cut::ordmap! {4 => 40, 5 => 50}));
    let (lo, mid, hi) = m.split_lookup(&3);
    assert_eq!((lo.len(), mid, hi.len()), (2, Some(30), 2));
    assert_eq!(m.split_lookup(&9).1, None);
    assert_eq!(m.take(2), cut::ordmap! {1 => 10, 2 => 20});
    assert_eq!(m.take(9), m);
    assert_eq!(m.skip(3), cut::ordmap! {4 => 40, 5 => 50});
    assert!(m.skip(9).is_empty());
    let (v, rest) = m.without_min();
    assert_eq!((v, rest.len()), (Some(10), 4));
    let (kv, _) = m.without_min_with_key();
    assert_eq!(kv, Some((1, 10)));
    let (v, rest) = m.without_max();
    assert_eq!((v, rest.get_max()), (Some(50), Some(&(4, 40))));
    assert_eq!(m.without_max_with_key().0, Some((5, 50)));
    let e: cut::OrdMap<i32, i32> = cut::OrdMap::new();
    assert_eq!(e.without_min().0, None);
}

fn ordmap_core() {
    ordmap_lookup();
    ordmap_mutation();
    ordmap_persistent();
    ordmap_combinations();
    ordmap_splitting();
}
