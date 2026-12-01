// OrdMap: the Entry API, iterator types and trait implementations (docs/compat/ordmap.md).

fn ordmap_entry() {
    let mut m: cut::OrdMap<i32, i32> = cut::ordmap! {1 => 10};
    assert_eq!(*m.entry(2).or_insert(20), 20);
    assert_eq!(*m.entry(2).or_insert(99), 20);
    assert_eq!(*m.entry(3).or_insert_with(|| 30), 30);
    assert_eq!(*m.entry(4).or_default(), 0);
    assert_eq!(*m.entry(9).key(), 9);
    assert!(!m.contains_key(&9));
    *m.entry(1).and_modify(|v| *v += 1).or_insert(0) += 100;
    assert_eq!(m[&1], 111);
    match m.entry(1) {
        cut::ordmap::Entry::Occupied(mut o) => {
            let _: &cut::ordmap::OccupiedEntry<'_, i32, i32> = &o;
            assert_eq!((*o.key(), *o.get()), (1, 111));
            *o.get_mut() = 1;
            assert_eq!(o.insert(2), 1);
            *o.into_mut() += 1;
        }
        cut::ordmap::Entry::Vacant(_) => unreachable!(),
    }
    assert_eq!(m[&1], 3);
    match m.entry(1) {
        cut::ordmap::Entry::Occupied(o) => assert_eq!(o.remove(), 3),
        cut::ordmap::Entry::Vacant(_) => unreachable!(),
    }
    match m.entry(2) {
        cut::ordmap::Entry::Occupied(o) => assert_eq!(o.remove_entry(), (2, 20)),
        cut::ordmap::Entry::Vacant(_) => unreachable!(),
    }
    match m.entry(5) {
        cut::ordmap::Entry::Vacant(v) => {
            let _: &cut::ordmap::VacantEntry<'_, i32, i32> = &v;
            assert_eq!(*v.key(), 5);
            *v.insert(50) += 1;
        }
        cut::ordmap::Entry::Occupied(_) => unreachable!(),
    }
    match m.entry(6) {
        cut::ordmap::Entry::Vacant(v) => assert_eq!(v.into_key(), 6),
        cut::ordmap::Entry::Occupied(_) => unreachable!(),
    }
    assert_eq!(m, cut::ordmap! {3 => 30, 4 => 0, 5 => 51});
}

fn ordmap_iterator_types() {
    let m: cut::OrdMap<i32, i32> = cut::ordmap! {1 => 10, 2 => 20, 3 => 30};
    let mut it: cut::ordmap::Iter<'_, i32, i32> = m.iter();
    de(&it);
    exact(&it);
    assert_eq!((it.len(), it.next_back(), it.next()), (3, Some((&3, &30)), Some((&1, &10))));
    let mut keys: cut::ordmap::Keys<'_, i32, i32> = m.keys();
    de(&keys);
    exact(&keys);
    assert_eq!(keys.next_back(), Some(&3));
    let mut values: cut::ordmap::Values<'_, i32, i32> = m.values();
    de(&values);
    exact(&values);
    assert_eq!(values.next_back(), Some(&30));
    let mut ci: cut::ordmap::ConsumingIter<(i32, i32)> = m.clone().into_iter();
    de(&ci);
    exact(&ci);
    assert_eq!((ci.len(), ci.next_back(), ci.next()), (3, Some((3, 30)), Some((1, 10))));
    let mut refs = Vec::new();
    for (k, _) in &m {
        refs.push(*k);
    }
    assert_eq!(refs, [1, 2, 3]);
}

fn ordmap_traits() {
    use std::collections::{BTreeMap, HashMap as StdMap};
    let m: cut::OrdMap<i32, &str> = cut::ordmap! {2 => "b", 1 => "a"};
    assert_eq!(m.clone(), m);
    let d: cut::OrdMap<i32, &str> = Default::default();
    assert!(d.is_empty());
    let _: &cut::OrdMap<i32, &str> = AsRef::<cut::OrdMap<i32, &str>>::as_ref(&m);
    assert_eq!(format!("{:?}", m), r#"{1: "a", 2: "b"}"#);
    assert_eq!(format!("{:#?}", m), format!("{:#?}", BTreeMap::from([(1, "a"), (2, "b")])));
    let nan: cut::OrdMap<i32, f64> = cut::ordmap! {1 => f64::NAN};
    assert!(nan == nan.clone());
    eq(&m);
    ord(&m);
    let n: cut::OrdMap<i32, &str> = cut::ordmap! {1 => "a", 3 => "a"};
    assert!(m < n && n.cmp(&m) == std::cmp::Ordering::Greater);
    assert_eq!(m.partial_cmp(&m), Some(std::cmp::Ordering::Equal));
    assert_eq!(hash_of(&m), hash_seq(&[(1, "a"), (2, "b")]));
    let mut w = m.clone();
    w[&1] = "z";
    assert_eq!(w[&1], "z");
    assert_eq!(panic_text(|| { let _ = m[&5]; }), "OrdMap::index: invalid key");
    assert_eq!(
        panic_text(|| {
            let mut x: cut::OrdMap<i32, i32> = cut::OrdMap::new();
            x[&5] = 1;
        }),
        "OrdMap::index: invalid key"
    );
    let mut s: cut::OrdMap<String, i32> = cut::OrdMap::new();
    s.extend(vec![("a", 1), ("a", 2)]);
    assert_eq!(s.get("a"), Some(&2));
    let f: cut::OrdMap<String, i32> = vec![("b", 1), ("b", 3)].into_iter().collect();
    assert_eq!(f.get("b"), Some(&3));

    type Om = cut::OrdMap<i32, i32>;
    let expect: Om = cut::ordmap! {1 => 10, 2 => 20};
    let vec = vec![(1, 10), (2, 20)];
    assert_eq!(Om::from(vec.clone()), expect);
    assert_eq!(Om::from(&vec), expect);
    assert_eq!(Om::from(&vec[..]), expect);
    let bt: BTreeMap<i32, i32> = vec.iter().copied().collect();
    assert_eq!(Om::from(&bt), expect);
    assert_eq!(Om::from(bt), expect);
    let sm: StdMap<i32, i32> = vec.iter().copied().collect();
    assert_eq!(Om::from(&sm), expect);
    assert_eq!(Om::from(sm), expect);
    let hm: cut::HashMap<i32, i32> = cut::hashmap! {1 => 10, 2 => 20};
    assert_eq!(Om::from(&hm), expect);
    assert_eq!(Om::from(hm), expect);
    let named: cut::OrdMap<String, i32> = cut::OrdMap::from(vec![("x", 1)]);
    assert_eq!(named.get("x"), Some(&1));
    let (k, v) = ("k".to_string(), 1);
    let by_ref: cut::OrdMap<&String, &i32> = cut::ordmap! {&k => &v};
    let owned: cut::OrdMap<String, i32> = cut::OrdMap::from(&by_ref);
    assert_eq!(owned, cut::ordmap! {"k".to_string() => 1});
}
