// HashMap: constructors, hasher, queries, mutation and persistent operations
// (docs/compat/hashmap.md).

fn hashmap_construction_and_queries() {
    use std::collections::hash_map::RandomState;
    use std::rc::Rc;
    let e: cut::HashMap<i32, i32> = cut::HashMap::new();
    assert!(e.is_empty());
    assert_eq!(e.len(), 0);
    let u: cut::HashMap<i32, i32> = cut::HashMap::unit(1, 10);
    assert_eq!((u.len(), u.get(&1)), (1, Some(&10)));
    let h: cut::HashMap<i32, i32, RandomState> = cut::HashMap::with_hasher(RandomState::new());
    let shared = Rc::new(RandomState::new());
    let h2: cut::HashMap<i32, i32, RandomState> = cut::HashMap::with_hasher(shared.clone());
    let _: &Rc<RandomState> = h.hasher();
    assert!(Rc::ptr_eq(h2.hasher(), &shared));
    let n: cut::HashMap<String, u8, RandomState> = h2.new_from();
    assert!(n.is_empty() && Rc::ptr_eq(n.hasher(), &shared));

    let mut m: cut::HashMap<i32, i32> = cut::hashmap! {1 => 10, 2 => 20, 3 => 30};
    let it: cut::hashmap::Iter<'_, i32, i32> = m.iter();
    let mut pairs: Vec<(i32, i32)> = it.map(|(k, v)| (*k, *v)).collect();
    pairs.sort();
    assert_eq!(pairs, [(1, 10), (2, 20), (3, 30)]);
    let keys: cut::hashmap::Keys<'_, i32, i32> = m.keys();
    let values: cut::hashmap::Values<'_, i32, i32> = m.values();
    let order: Vec<i32> = m.iter().map(|(k, _)| *k).collect();
    assert_eq!(keys.copied().collect::<Vec<_>>(), order);
    let vorder: Vec<i32> = order.iter().map(|k| m[k]).collect();
    assert_eq!(values.copied().collect::<Vec<_>>(), vorder);
    assert_eq!(cut::HashMap::get(&m, &2), Some(&20));
    assert_eq!(m.get(&9), None);
    assert_eq!(m.get_key_value(&3), Some((&3, &30)));
    assert!(m.contains_key(&1) && !m.contains_key(&4));

    let sub: cut::HashMap<i32, i32> = cut::hashmap! {1 => 10};
    let doubled: cut::HashMap<i32, i32> = cut::hashmap! {1 => 20, 2 => 40, 3 => 60};
    assert!(sub.is_submap_by(&doubled, |a: &i32, b: &i32| a * 2 == *b));
    assert!(sub.is_proper_submap_by(&doubled, |a: &i32, b: &i32| a * 2 == *b));
    assert!(!m.is_proper_submap_by(&m, |a: &i32, b: &i32| a == b));
    assert!(sub.is_submap(&m) && m.is_submap(&m));
    assert!(sub.is_proper_submap(&m) && !m.is_proper_submap(&m));
    m.clear();
    assert!(m.is_empty());
}

fn hashmap_mutation() {
    let mut m: cut::HashMap<i32, i32> = cut::hashmap! {1 => 10, 2 => 20};
    let im: cut::hashmap::IterMut<'_, i32, i32> = m.iter_mut();
    im.for_each(|(_, v)| *v += 1);
    assert_eq!((m[&1], m[&2]), (11, 21));
    *m.get_mut(&1).unwrap() = 12;
    assert_eq!(m.get_mut(&7), None);
    assert_eq!(m.insert(3, 30), None);
    assert_eq!(m.insert(3, 31), Some(30));
    assert_eq!(m.remove(&3), Some(31));
    assert_eq!(m.remove(&3), None);
    m.insert(4, 40);
    assert_eq!(m.remove_with_key(&4), Some((4, 40)));
    let entry: cut::hashmap::Entry<'_, i32, i32, std::collections::hash_map::RandomState> = m.entry(5);
    *entry.or_insert(0) += 50;
    assert_eq!(m.get(&5), Some(&50));
    m.retain(|k, _| *k != 5);
    assert_eq!(m, cut::hashmap! {1 => 12, 2 => 21});
}

fn hashmap_persistent() {
    let m: cut::HashMap<i32, i32> = cut::hashmap! {1 => 10};
    let u = m.update(2, 20);
    assert_eq!((m.len(), u.len()), (1, 2));
    assert_eq!(m.update_with(1, 5, |old, new| old + new)[&1], 15);
    assert_eq!(m.update_with(2, 5, |old, new| old + new)[&2], 5);
    assert_eq!(m.update_with_key(1, 5, |k, old, new| k + old + new)[&1], 16);
    let (prev, next) = m.update_lookup_with_key(1, 5, |_, old, new| old * new);
    assert_eq!((prev, next[&1]), (Some(10), 50));
    let (prev, next) = m.update_lookup_with_key(7, 5, |_, old, new| old * new);
    assert_eq!((prev, next[&7]), (None, 5));
    let altered = m.alter(|v| v.map(|x| x + 1), 1);
    assert_eq!(altered[&1], 11);
    assert!(m.alter(|_| None, 1).is_empty());
    assert_eq!(m.alter(|_| Some(3), 9).len(), 2);
    assert!(m.without(&1).is_empty());
    assert_eq!(m.without(&8), m);
    let (v, rest) = m.extract(&1).unwrap();
    assert_eq!((v, rest.len()), (10, 0));
    assert!(m.extract(&2).is_none());
    let (k, v, rest) = m.extract_with_key(&1).unwrap();
    assert_eq!((k, v, rest.is_empty()), (1, 10, true));
    assert_eq!(m.len(), 1);
}

fn hashmap_combinations() {
    let a: cut::HashMap<i32, i32> = cut::hashmap! {1 => 1, 2 => 2};
    let b: cut::HashMap<i32, i32> = cut::hashmap! {2 => 20, 3 => 30};
    let big: cut::HashMap<i32, i32> = cut::hashmap! {2 => 200, 3 => 300, 4 => 400};
    let uw = a.clone().union_with(big.clone(), |x, y| x - y);
    assert_eq!(uw, cut::hashmap! {1 => 1, 2 => -198, 3 => 300, 4 => 400});
    let uwk = a.clone().union_with_key(b.clone(), |k, x, y| k + x + y);
    assert_eq!(uwk, cut::hashmap! {1 => 1, 2 => 24, 3 => 30});
    let us = cut::HashMap::unions_with(vec![a.clone(), b.clone(), big.clone()], |x, y| x + y);
    assert_eq!(us[&2], 222);
    let usk = cut::HashMap::unions_with_key(vec![a.clone(), b.clone()], |k, x, y| k * (x + y));
    assert_eq!(usk[&2], 44);
    let sd = a.clone().symmetric_difference(b.clone());
    assert_eq!(sd, cut::hashmap! {1 => 1, 3 => 30});
    let sdw = a.clone().symmetric_difference_with(b.clone(), |x, y| Some(x + y));
    assert_eq!(sdw, cut::hashmap! {1 => 1, 2 => 22, 3 => 30});
    let sdw_none = a.clone().symmetric_difference_with(b.clone(), |_, _| None);
    assert_eq!(sdw_none, sd);
    let sdk = a.clone().symmetric_difference_with_key(b.clone(), |k, x, y| Some(k + x + y));
    assert_eq!(sdk[&2], 24);
    assert_eq!(a.clone().relative_complement(b.clone()), cut::hashmap! {1 => 1});
    assert_eq!(a.clone().intersection(b.clone()), cut::hashmap! {2 => 2});
    let strs: cut::HashMap<i32, &str> = cut::hashmap! {2 => "two", 5 => "five"};
    let iw: cut::HashMap<i32, String> = a.clone().intersection_with(strs.clone(), |x, s| format!("{x}{s}"));
    assert_eq!(iw, cut::hashmap! {2 => "2two".to_string()});
    let iwk: cut::HashMap<i32, usize> =
        a.clone().intersection_with_key(strs, |k, x, s| (k + x) as usize + s.len());
    assert_eq!(iwk, cut::hashmap! {2 => 7});
}

fn hashmap_core() {
    hashmap_construction_and_queries();
    hashmap_mutation();
    hashmap_persistent();
    hashmap_combinations();
}
