// HashMap: the Entry API, iterator types and trait implementations (docs/compat/hashmap.md).

fn hashmap_entry() {
    type S = std::collections::hash_map::RandomState;
    let mut m: cut::HashMap<i32, i32> = cut::hashmap! {1 => 10};
    assert_eq!(*m.entry(2).or_insert(20), 20);
    assert_eq!(*m.entry(2).or_insert(99), 20);
    assert_eq!(*m.entry(3).or_insert_with(|| 30), 30);
    assert_eq!(*m.entry(4).or_default(), 0);
    assert_eq!(*m.entry(9).key(), 9);
    assert!(!m.contains_key(&9));
    *m.entry(1).and_modify(|v| *v += 1).or_insert(0) += 100;
    assert_eq!(m[&1], 111);
    let _ = m.entry(8).and_modify(|v| *v += 1);
    assert!(!m.contains_key(&8));

    match m.entry(1) {
        cut::hashmap::Entry::Occupied(mut o) => {
            let _: &cut::hashmap::OccupiedEntry<'_, i32, i32, S> = &o;
            assert_eq!((*o.key(), *o.get()), (1, 111));
            *o.get_mut() = 1;
            assert_eq!(o.insert(2), 1);
            *o.into_mut() += 1;
        }
        cut::hashmap::Entry::Vacant(_) => unreachable!(),
    }
    assert_eq!(m[&1], 3);
    match m.entry(1) {
        cut::hashmap::Entry::Occupied(o) => assert_eq!(o.remove(), 3),
        cut::hashmap::Entry::Vacant(_) => unreachable!(),
    }
    match m.entry(2) {
        cut::hashmap::Entry::Occupied(o) => assert_eq!(o.remove_entry(), (2, 20)),
        cut::hashmap::Entry::Vacant(_) => unreachable!(),
    }
    match m.entry(5) {
        cut::hashmap::Entry::Vacant(v) => {
            let _: &cut::hashmap::VacantEntry<'_, i32, i32, S> = &v;
            assert_eq!(*v.key(), 5);
            *v.insert(50) += 1;
        }
        cut::hashmap::Entry::Occupied(_) => unreachable!(),
    }
    match m.entry(6) {
        cut::hashmap::Entry::Vacant(v) => assert_eq!(v.into_key(), 6),
        cut::hashmap::Entry::Occupied(_) => unreachable!(),
    }
    assert_eq!(m, cut::hashmap! {3 => 30, 4 => 0, 5 => 51});
}

fn hashmap_iterator_types() {
    let mut m: cut::HashMap<i32, i32> = cut::hashmap! {1 => 1, 2 => 2};
    let it: cut::hashmap::Iter<'_, i32, i32> = m.iter();
    exact(&it);
    fused(&it);
    assert_eq!(it.len(), 2);
    let keys: cut::hashmap::Keys<'_, i32, i32> = m.keys();
    exact(&keys);
    fused(&keys);
    let values: cut::hashmap::Values<'_, i32, i32> = m.values();
    exact(&values);
    fused(&values);
    assert_eq!(values.size_hint(), (2, Some(2)));
    let im: cut::hashmap::IterMut<'_, i32, i32> = m.iter_mut();
    exact(&im);
    fused(&im);
    assert_eq!(im.len(), 2);
    let order: Vec<(i32, i32)> = m.iter().map(|(k, v)| (*k, *v)).collect();
    let ci: cut::hashmap::ConsumingIter<(i32, i32)> = m.into_iter();
    exact(&ci);
    fused(&ci);
    assert_eq!(ci.collect::<Vec<_>>(), order);
}

fn hashmap_traits() {
    use std::collections::{BTreeMap, HashMap as StdMap};
    let m: cut::HashMap<i32, i32> = cut::hashmap! {1 => 10};
    assert_eq!(m.clone(), m);
    let d: cut::HashMap<i32, i32> = Default::default();
    assert!(d.is_empty());
    assert_eq!(format!("{:?}", m), "{1: 10}");
    assert_eq!(format!("{:?}", d), "{}");
    let nan: cut::HashMap<i32, f64> = cut::hashmap! {1 => f64::NAN};
    assert!(nan != nan.clone());
    eq(&m);
    let mut w = m.clone();
    w[&1] = 11;
    assert_eq!(w[&1], 11);
    assert_eq!(panic_text(|| { let _ = m[&5]; }), "HashMap::index: invalid key");
    assert_eq!(
        panic_text(|| {
            let mut x: cut::HashMap<i32, i32> = cut::HashMap::new();
            x[&5] = 1;
        }),
        "HashMap::index_mut: invalid key"
    );
    let mut s: cut::HashMap<String, i32> = cut::HashMap::new();
    s.extend(vec![("a", 1), ("a", 2)]);
    assert_eq!(s.get("a"), Some(&2));
    let f: cut::HashMap<i32, i32> = vec![(1, 1), (1, 2)].into_iter().collect();
    assert_eq!(f[&1], 2);
    let mut refs = Vec::new();
    for (k, v) in &m {
        refs.push((*k, *v));
    }
    assert_eq!(refs, [(1, 10)]);
    let _: &cut::HashMap<i32, i32> = AsRef::<cut::HashMap<i32, i32>>::as_ref(&m);

    type Hm = cut::HashMap<i32, i32>;
    let expect: Hm = cut::hashmap! {1 => 10, 2 => 20};
    let vec = vec![(1, 10), (2, 20)];
    assert_eq!(Hm::from(vec.clone()), expect);
    assert_eq!(Hm::from(&vec), expect);
    assert_eq!(Hm::from(&vec[..]), expect);
    let bt: BTreeMap<i32, i32> = vec.iter().copied().collect();
    assert_eq!(Hm::from(&bt), expect);
    assert_eq!(Hm::from(bt), expect);
    let sm: StdMap<i32, i32> = vec.iter().copied().collect();
    assert_eq!(Hm::from(&sm), expect);
    assert_eq!(Hm::from(sm), expect);
    let (k, v) = ("k".to_string(), 1);
    let by_ref: cut::HashMap<&String, &i32> = cut::hashmap! {&k => &v};
    let owned: cut::HashMap<String, i32> = cut::HashMap::from(&by_ref);
    assert_eq!(owned, cut::hashmap! {"k".to_string() => 1});
}
