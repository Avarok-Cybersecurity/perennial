// Vector: construction, access, single-element writes, ends, whole-vector operations and the
// iteration entry points (docs/compat/vector.md).

fn vector_construction_and_access() {
    let empty: cut::Vector<i32> = cut::Vector::new();
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);
    assert!(empty.is_inline());
    let one: cut::Vector<i32> = cut::Vector::unit(7);
    assert_eq!((one.len(), one.get(0)), (1, Some(&7)));

    let big: cut::Vector<i32> = (0..1000).collect();
    assert!(big.ptr_eq(&big.clone()));
    let mut cleared = big.clone();
    cleared.clear();
    assert!(cleared.is_empty());
    assert_eq!(big.len(), 1000);

    let mut v: cut::Vector<i32> = cut::vector![10, 20, 30];
    assert_eq!(cut::Vector::get(&v, 1), Some(&20));
    assert_eq!(v.get(3), None);
    *v.get_mut(1).unwrap() += 1;
    assert_eq!(v.get_mut(9), None);
    assert_eq!((v.front(), v.head()), (Some(&10), Some(&10)));
    *v.front_mut().unwrap() = 11;
    assert_eq!((v.back(), v.last()), (Some(&30), Some(&30)));
    *v.back_mut().unwrap() = 31;
    assert_eq!(v, cut::vector![11, 21, 31]);
    assert_eq!(v.index_of(&21), Some(1));
    assert_eq!(v.index_of(&99), None);
    assert!(v.contains(&31) && !v.contains(&30));
    assert_eq!(v.binary_search(&21), Ok(1));
    assert_eq!(v.binary_search(&25), Err(2));
    assert_eq!(v.binary_search_by(|x| x.cmp(&11)), Ok(0));
    assert_eq!(v.binary_search_by_key(&62, |x| x * 2), Ok(2));
    let none: cut::Vector<i32> = cut::Vector::new();
    assert_eq!((none.front(), none.back()), (None, None));
}

fn vector_writes_and_ends() {
    let mut v: cut::Vector<i32> = cut::vector![1, 2, 3];
    assert_eq!(v.set(0, 10), 1);
    let w = v.update(1, 20);
    assert_eq!((v[1], w[1]), (2, 20));
    v.swap(0, 2);
    assert_eq!(v, cut::vector![3, 2, 10]);
    v.insert(1, 5);
    v.insert(4, 6);
    assert_eq!(v, cut::vector![3, 5, 2, 10, 6]);
    assert_eq!(v.remove(0), 3);
    let mut sorted: cut::Vector<i32> = cut::vector![1, 3, 5];
    sorted.insert_ord(4);
    sorted.insert_ord(0);
    assert_eq!(sorted, cut::vector![0, 1, 3, 4, 5]);

    let mut e: cut::Vector<i32> = cut::Vector::new();
    e.push_back(2);
    e.push_front(1);
    e.push_back(3);
    assert_eq!(e, cut::vector![1, 2, 3]);
    assert_eq!((e.pop_front(), e.pop_back()), (Some(1), Some(3)));
    assert_eq!((e.pop_back(), e.pop_back(), e.pop_front()), (Some(2), None, None));

    assert_eq!(
        panic_text(|| {
            let mut p: cut::Vector<i32> = cut::vector![1];
            p.set(5, 0);
        }),
        "Vector::index_mut: index out of bounds"
    );
    assert_eq!(
        panic_text(|| {
            let mut p: cut::Vector<i32> = cut::vector![1];
            p.insert(5, 0);
        }),
        "assertion failed: index < self.len()"
    );
    assert_eq!(
        panic_text(|| {
            let mut p: cut::Vector<i32> = cut::Vector::new();
            p.remove(0);
        }),
        "assertion failed: index < self.len()"
    );
}

fn vector_whole_operations() {
    let mut v: cut::Vector<i32> = cut::vector![1, 2];
    v.append(cut::vector![3, 4, 5]);
    assert_eq!(v, cut::vector![1, 2, 3, 4, 5]);
    let (l, r) = v.clone().split_at(2);
    assert_eq!((l, r), (cut::vector![1, 2], cut::vector![3, 4, 5]));
    let mut s = v.clone();
    let tail = s.split_off(3);
    assert_eq!((s, tail), (cut::vector![1, 2, 3], cut::vector![4, 5]));
    let mut whole = v.clone();
    assert!(whole.split_off(5).is_empty());
    assert_eq!(v.take(2), cut::vector![1, 2]);
    let mut sl = v.clone();
    assert_eq!(sl.slice(1..3), cut::vector![2, 3]);
    assert_eq!(sl, cut::vector![1, 4, 5]);
    let mut inv = v.clone();
    #[allow(clippy::reversed_empty_ranges)]
    let got = inv.slice(3..1);
    assert!(got.is_empty() && inv == v);
    let mut past = v.clone();
    assert!(past.slice(9..).is_empty() && past == v);
    let mut keep = v.clone();
    keep.retain(|x| x % 2 == 1);
    assert_eq!(keep, cut::vector![1, 3, 5]);
    assert_eq!(
        panic_text(|| {
            let _ = cut::vector![1, 2].split_at(3);
        }),
        "assertion failed: index <= self.len()"
    );
    assert_eq!(
        panic_text(|| {
            let _ = cut::Vector::<i32>::new().take(1);
        }),
        "assertion failed: index <= self.len()"
    );
}

fn vector_views() {
    let mut v: cut::Vector<i32> = (0..200).collect();
    let it: cut::vector::Iter<'_, i32> = v.iter();
    assert_eq!(it.copied().sum::<i32>(), 19900);
    let im: cut::vector::IterMut<'_, i32> = v.iter_mut();
    im.for_each(|x| *x += 1);
    assert_eq!(v[0], 1);
    let chunks: cut::vector::Chunks<'_, i32> = v.leaves();
    let flat: Vec<i32> = chunks.flat_map(|c| c.iter().copied()).collect();
    assert_eq!(flat, (1..201).collect::<Vec<_>>());
    let cm: cut::vector::ChunksMut<'_, i32> = v.leaves_mut();
    cm.for_each(|c| c.iter_mut().for_each(|x| *x -= 1));
    assert_eq!(v.iter().copied().collect::<Vec<_>>(), (0..200).collect::<Vec<_>>());
    let f: cut::vector::Focus<'_, i32> = v.focus();
    assert_eq!(f.len(), 200);
    let mut fm: cut::vector::FocusMut<'_, i32> = v.focus_mut();
    *fm.index_mut(3) = -3;
    assert_eq!(v[3], -3);
}

fn vector_core() {
    vector_construction_and_access();
    vector_writes_and_ends();
    vector_whole_operations();
    vector_views();
}
