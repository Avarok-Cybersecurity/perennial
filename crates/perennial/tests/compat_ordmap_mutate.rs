//! COMPAT rows of docs/compat/ordmap.md: mutation, persistent operations,
//! splitting and slicing.

#[macro_use]
mod compat_ordmap_support;
use compat_ordmap_support::*;

#[test]
fn get_mut() {
    let mut m = om();
    let keep = m.clone();
    *m.get_mut(&20).unwrap() = "B";
    assert_eq!(m.get_mut(&25), None);
    assert_eq!(pairs(&m), vec![(10, "a"), (20, "B"), (30, "c")]);
    assert_eq!(keep.get(&20), Some(&"b"), "the clone is unaffected");
}

#[test]
fn get_key_value_mut() {
    let mut m = om();
    let (k, v) = m.get_key_value_mut(&10).unwrap();
    assert_eq!(*k, 10);
    *v = "z";
    assert_eq!(m[&10], "z");
    assert!(m.get_key_value_mut(&11).is_none());
}

#[test]
fn get_prev_mut() {
    let mut m = om();
    *m.get_prev_mut(&25).unwrap().1 = "edited";
    assert_eq!(m[&20], "edited");
    assert!(m.get_prev_mut(&5).is_none());
}

#[test]
fn get_next_mut() {
    let mut m = om();
    *m.get_next_mut(&25).unwrap().1 = "edited";
    assert_eq!(m[&30], "edited");
    assert!(m.get_next_mut(&35).is_none());
}

#[test]
fn insert() {
    let mut m = ordmap! {1 => 1};
    assert_eq!(m.insert(1, 2), Some(1));
    assert_eq!(m.insert(3, 3), None);
    assert_eq!(pairs(&m), vec![(1, 2), (3, 3)]);
    let mut t = ordmap! {T(1, "old") => 0};
    t.insert(T(1, "new"), 1);
    assert_eq!(
        t.keys().next().unwrap().1,
        "new",
        "the key object is replaced too"
    );
}

#[test]
fn remove() {
    let mut m = om();
    assert_eq!(m.remove(&20), Some("b"));
    assert_eq!(m.remove(&20), None);
    assert_eq!(m.len(), 2);
}

#[test]
fn remove_with_key() {
    let mut m = ordmap! {1 => 1};
    assert_eq!(m.remove_with_key(&1), Some((1, 1)));
    assert_eq!(m.remove_with_key(&1), None);
}

#[test]
fn entry() {
    let mut m = ordmap! {1 => 1};
    *m.entry(2).or_insert(20) += 1;
    m.entry(1).and_modify(|v| *v += 100).or_insert(0);
    m.entry(3).and_modify(|v| *v += 100).or_default();
    assert_eq!(pairs(&m), vec![(1, 101), (2, 21), (3, 0)]);
}

#[test]
fn update() {
    let m = om();
    let n = m.update(40, "d");
    assert_eq!((m.len(), n.len()), (3, 4));
}

#[test]
fn update_with() {
    let m = ordmap! {1 => "old"};
    let mut seen = vec![];
    let n = m.clone().update_with(1, "new", |a, b| {
        seen.push((a, b));
        b
    });
    assert_eq!(seen, vec![("old", "new")]);
    assert_eq!(pairs(&n), vec![(1, "new")]);
    let n = m.update_with(2, "new", |_, _| unreachable!());
    assert_eq!(pairs(&n), vec![(1, "old"), (2, "new")]);
}

#[test]
fn update_with_key() {
    let m = ordmap! {1 => 10};
    let n = m.update_with_key(1, 5, |k, a, b| k * 1000 + a * 10 + b);
    assert_eq!(pairs(&n), vec![(1, 1105)]);
}

#[test]
fn update_lookup_with_key() {
    let m = ordmap! {1 => 10};
    let (old, n) = m
        .clone()
        .update_lookup_with_key(1, 5, |k, o, n| k * 1000 + o * 10 + n);
    assert_eq!((old, pairs(&n)), (Some(10), vec![(1, 1105)]));
    let (old, n) = m.update_lookup_with_key(2, 5, |_, _, _| unreachable!());
    assert_eq!((old, pairs(&n)), (None, vec![(1, 10), (2, 5)]));
}

#[test]
fn alter() {
    let m = ordmap! {1 => 1};
    assert_eq!(pairs(&m.alter(|_| Some(7), 2)), vec![(1, 1), (2, 7)]);
    assert_eq!(pairs(&m.alter(|_| None, 1)), vec![]);
    assert_eq!(pairs(&m.alter(|v| v.map(|x| x + 1), 1)), vec![(1, 2)]);
}

#[test]
fn without() {
    let m = ordmap! {1 => 1};
    assert_eq!(pairs(&m.without(&9)), vec![(1, 1)]);
    assert!(m.without(&9).ptr_eq(&m), "a miss copies nothing");
    assert!(m.without(&1).is_empty());
}

#[test]
fn extract() {
    let m = ordmap! {1 => 1, 2 => 2};
    let (v, rest) = m.extract(&1).unwrap();
    assert_eq!((v, pairs(&rest)), (1, vec![(2, 2)]));
    assert!(m.extract(&3).is_none());
}

#[test]
fn extract_with_key() {
    let m = ordmap! {1 => 1, 2 => 2};
    let (k, v, rest) = m.extract_with_key(&2).unwrap();
    assert_eq!((k, v, pairs(&rest)), (2, 2, vec![(1, 1)]));
}

#[test]
fn split() {
    let (l, r) = om().split(&20);
    assert_eq!((pairs(&l), pairs(&r)), (vec![(10, "a")], vec![(30, "c")]));
}

#[test]
fn split_lookup() {
    let (l, v, r) = om().split_lookup(&20);
    assert_eq!(
        (pairs(&l), v, pairs(&r)),
        (vec![(10, "a")], Some("b"), vec![(30, "c")])
    );
    let (l, v, r) = om().split_lookup(&25);
    assert_eq!(
        (pairs(&l), v, pairs(&r)),
        (vec![(10, "a"), (20, "b")], None, vec![(30, "c")])
    );
    let big: OrdMap<u32, u32> = (0..20_000u32).map(|i| (i, i)).collect();
    let (l, v, r) = big.split_lookup(&7_777);
    assert_eq!((l.len(), v, r.len()), (7_777, Some(7_777), 12_222));
    assert!(l.keys().copied().eq(0..7_777) && r.keys().copied().eq(7_778..20_000));
}

#[test]
fn take() {
    assert_eq!(
        om().take(2).keys().copied().collect::<Vec<_>>(),
        vec![10, 20]
    );
    assert_eq!(om().take(9).len(), 3);
    assert_eq!(om().take(0).len(), 0);
}

#[test]
fn skip() {
    assert_eq!(om().skip(2).keys().copied().collect::<Vec<_>>(), vec![30]);
    assert!(om().skip(9).is_empty());
}

#[test]
fn without_min() {
    let (v, m) = om().without_min();
    assert_eq!((v, pairs(&m)), (Some("a"), vec![(20, "b"), (30, "c")]));
    let (v, m) = OrdMap::<i32, i32>::new().without_min();
    assert_eq!((v, m.len()), (None, 0));
}

#[test]
fn without_min_with_key() {
    let (e, m) = om().without_min_with_key();
    assert_eq!((e, m.len()), (Some((10, "a")), 2));
}

#[test]
fn without_max() {
    let (v, m) = om().without_max();
    assert_eq!((v, m.len()), (Some("c"), 2));
}

#[test]
fn without_max_with_key() {
    let (e, m) = om().without_max_with_key();
    assert_eq!(
        (e, pairs(&m)),
        (Some((30, "c")), vec![(10, "a"), (20, "b")])
    );
    let (e, _) = OrdMap::<i32, i32>::new().without_max_with_key();
    assert_eq!(e, None);
}
