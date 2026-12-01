//! docs/compat/hashmap.md: mutation and persistent-operation rows.
#[path = "compat_hashmap_support.rs"]
mod support;

use support::*;

#[test]
fn iter_mut() {
    let mut m = map(&[(1, 10), (2, 20)]);
    let snapshot = m.clone();
    for (_, v) in m.iter_mut() {
        *v += 1;
    }
    assert_eq!(sorted(&m), vec![(1, 11), (2, 21)]);
    assert_eq!(sorted(&snapshot), vec![(1, 10), (2, 20)]);
    assert_eq!(m.iter_mut().len(), 2);
}

#[test]
fn get_mut() {
    let mut m = map(&[(1, 10)]);
    let shared = m.clone();
    *m.get_mut(&1).unwrap() = 99;
    assert!(m.get_mut(&2).is_none());
    assert_eq!((m[&1], shared[&1]), (99, 10));
}

#[test]
fn get_key_value_mut() {
    let mut m: HashMap<T, i32> = map(&[(T(1, "stored"), 1)]);
    let (k, v) = m.get_key_value_mut(&T(1, "probe")).unwrap();
    assert_eq!(k.1, "stored");
    *v = 7;
    assert_eq!(m[&T(1, "")], 7);
    assert!(m.get_key_value_mut(&T(2, "")).is_none());
}

#[test]
fn insert() {
    let mut m: HashMap<T, &str> = HashMap::new();
    assert_eq!(m.insert(T(1, "first"), "a"), None);
    assert_eq!(m.insert(T(1, "second"), "b"), Some("a"));
    let (k, v) = m.get_key_value(&T(1, "")).unwrap();
    assert_eq!((k.1, *v, m.len()), ("second", "b", 1));
}

#[test]
fn remove() {
    let mut m = map(&[(123, "123"), (456, "456")]);
    assert_eq!(m.remove(&123), Some("123"));
    assert_eq!(m.remove(&123), None);
    assert_eq!(sorted(&m), vec![(456, "456")]);
}

#[test]
fn remove_with_key() {
    let mut m: HashMap<T, i32> = map(&[(T(1, "stored"), 1)]);
    let (k, v) = m.remove_with_key(&T(1, "probe")).unwrap();
    assert_eq!((k.1, v), ("stored", 1));
    assert!(m.remove_with_key(&T(1, "")).is_none() && m.is_empty());
}

#[test]
fn entry() {
    let mut m = map(&[(1, 1)]);
    *m.entry(1).or_insert_with(|| 0) += 1;
    assert_eq!(m[&1], 2);
    assert_eq!(*m.entry(9).key(), 9);
    assert_eq!(m.len(), 1);
}

#[test]
fn retain() {
    let mut m: HashMap<i32, i32> = (0..100).map(|i| (i, i)).collect();
    let keep = m.clone();
    let mut seen = 0;
    m.retain(|k, _| {
        seen += 1;
        k % 2 == 0
    });
    assert_eq!(seen, 100);
    assert_eq!(m.len(), 50);
    assert!(m.keys().all(|k| k % 2 == 0));
    assert_eq!(keep.len(), 100);
}

#[test]
fn update() {
    let m = map(&[(1, 10)]);
    let n = m.update(2, 20).update(1, 11);
    assert_eq!(sorted(&n), vec![(1, 11), (2, 20)]);
    assert_eq!(sorted(&m), vec![(1, 10)]);
}

#[test]
fn update_with() {
    let m = map(&[(1, 10)]);
    assert_eq!(
        sorted(&m.update_with(1, 3, |o, n| o * 100 + n)),
        vec![(1, 1003)]
    );
    assert_eq!(
        sorted(&m.update_with(2, 3, |_, _| unreachable!())),
        vec![(1, 10), (2, 3)]
    );
}

#[test]
fn update_with_key() {
    let m = map(&[(1, 10)]);
    let n = m.update_with_key(1, 3, |k, o, n| k * 1000 + o * 10 + n);
    assert_eq!(sorted(&n), vec![(1, 1103)]);
}

#[test]
fn update_lookup_with_key() {
    let m = map(&[(1, 10)]);
    let (old, n) = m.update_lookup_with_key(1, 5, |k, o, n| k * 1000 + o * 10 + n);
    assert_eq!((old, sorted(&n)), (Some(10), vec![(1, 1105)]));
    let (old, n) = m.update_lookup_with_key(2, 5, |_, _, _| unreachable!());
    assert_eq!((old, sorted(&n)), (None, vec![(1, 10), (2, 5)]));
}

#[test]
fn alter() {
    let m = map(&[(1, 10)]);
    assert_eq!(sorted(&m.alter(|v| v.map(|x| x + 1), 1)), vec![(1, 11)]);
    assert!(m.alter(|_| None, 1).is_empty());
    assert_eq!(
        sorted(&m.alter(|v| v.or(Some(0)), 2)),
        vec![(1, 10), (2, 0)]
    );
    assert_eq!(sorted(&m), vec![(1, 10)]);
}

#[test]
fn without() {
    let m = map(&[(1, 1), (2, 2)]);
    assert_eq!(sorted(&m.without(&1)), vec![(2, 2)]);
    assert!(m.without(&9).ptr_eq(&m));
    assert_eq!(m.len(), 2);
}

#[test]
fn extract() {
    let m = map(&[(1, 1)]);
    let (v, rest) = m.extract(&1).unwrap();
    assert_eq!((v, rest.len()), (1, 0));
    assert!(m.extract(&2).is_none());
    assert_eq!(m.len(), 1);
}

#[test]
fn extract_with_key() {
    let m: HashMap<T, i32> = map(&[(T(1, "stored"), 1)]);
    let (k, v, rest) = m.extract_with_key(&T(1, "probe")).unwrap();
    assert_eq!((k.1, v, rest.len()), ("stored", 1, 0));
    assert!(m.extract_with_key(&T(2, "")).is_none());
}

#[test]
fn collisions_and_deep_chains_survive_every_operation() {
    let mut m: HashMap<u32, u32, Narrow> = HashMap::with_hasher(Narrow(6));
    let mut model = std::collections::BTreeMap::new();
    for i in 0..3000u32 {
        let k = i.wrapping_mul(2_654_435_761) % 1000;
        if i % 4 == 3 {
            assert_eq!(m.remove(&k), model.remove(&k));
        } else {
            assert_eq!(m.insert(k, i), model.insert(k, i));
        }
        assert_eq!(m.len(), model.len());
    }
    assert_eq!(sorted(&m), model.into_iter().collect::<Vec<_>>());
    assert_eq!(m.iter().count(), m.len());
}
