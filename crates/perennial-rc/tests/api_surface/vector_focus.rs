// Vector: Focus, FocusMut and the iterator types (docs/compat/vector.md).

fn vector_focus_read() {
    let v: cut::Vector<i32> = (0..100).collect();
    let mut f: cut::vector::Focus<'_, i32> = cut::vector::Focus::new(&v);
    assert_eq!(f.len(), 100);
    assert!(!f.is_empty());
    assert_eq!(f.get(7), Some(&7));
    assert_eq!(f.get(100), None);
    assert_eq!(f.index(42), &42);
    let (range, slice): (std::ops::Range<usize>, &[i32]) = f.chunk_at(50);
    assert!(range.contains(&50));
    assert_eq!(slice[50 - range.start], 50);
    assert_eq!(slice.len(), range.len());
    let mut narrow = f.clone().narrow(10..13);
    assert_eq!((narrow.len(), narrow.get(0)), (3, Some(&10)));
    let seen: Vec<i32> = narrow.into_iter().copied().collect();
    assert_eq!(seen, [10, 11, 12]);
    let empty: cut::Vector<i32> = cut::Vector::new();
    assert!(empty.focus().is_empty());
    assert_eq!(
        panic_text(|| {
            let v: cut::Vector<i32> = cut::vector![1, 2, 3];
            let _ = v.focus().narrow(1..9);
        }),
        "range end index 9 out of range for slice of length 3"
    );
    assert_eq!(
        panic_text(|| {
            let v: cut::Vector<i32> = cut::vector![1];
            let _ = v.focus().index(4);
        }),
        "index out of bounds"
    );
}

fn vector_focus_write() {
    let mut v: cut::Vector<i32> = (0..100).collect();
    let mut fm: cut::vector::FocusMut<'_, i32> = cut::vector::FocusMut::new(&mut v);
    assert_eq!(fm.len(), 100);
    assert!(!fm.is_empty());
    assert_eq!(fm.get(5), Some(&5));
    assert_eq!(fm.get(100), None);
    *fm.get_mut(5).unwrap() = 500;
    assert_eq!(fm.index(5), &500);
    *fm.index_mut(6) = 600;
    assert_eq!(fm.set(7, 700), Some(7));
    assert_eq!(fm.set(1000, 1), None);
    fm.swap(0, 1);
    fm.swap(2, 2);
    let sum = fm.pair(0, 1, |a, b| {
        std::mem::swap(a, b);
        *a + *b
    });
    assert_eq!(sum, 1);
    let total = fm.triplet(2, 3, 4, |a, b, c| *a + *b + *c);
    assert_eq!(total, 9);
    let (range, slice): (std::ops::Range<usize>, &mut [i32]) = fm.chunk_at(10);
    slice[10 - range.start] = 1000;
    let mut narrow = fm.narrow(8..12);
    assert_eq!(narrow.index(2), &1000);
    for x in narrow {
        *x += 1;
    }
    assert_eq!(v.iter().skip(5).take(7).copied().collect::<Vec<_>>(), [500, 600, 700, 9, 10, 1001, 12]);
    assert_eq!(v.take(2), cut::vector![0, 1]);

    let mut w: cut::Vector<i32> = cut::vector![1, 2, 3];
    let mut f2 = w.focus_mut();
    *f2.index_mut(0) = 9;
    let ro: cut::vector::Focus<'_, i32> = f2.unmut();
    assert_eq!(ro.len(), 3);
    let mut from: cut::vector::Focus<'_, i32> = cut::vector::Focus::from(w.focus_mut());
    assert_eq!(from.get(0), Some(&9));
    assert_eq!(
        panic_text(|| {
            let mut w: cut::Vector<i32> = cut::vector![1, 2];
            w.focus_mut().pair(1, 1, |_, _| ());
        }),
        "vector::FocusMut::pair: indices cannot be equal!"
    );
    assert_eq!(
        panic_text(|| {
            let mut w: cut::Vector<i32> = cut::vector![1, 2, 3];
            w.focus_mut().triplet(0, 2, 2, |_, _, _| ());
        }),
        "vector::FocusMut::triplet: indices cannot be equal!"
    );
    assert_eq!(
        panic_text(|| {
            let mut w: cut::Vector<i32> = cut::vector![1];
            w.focus_mut().swap(0, 3);
        }),
        "index out of bounds"
    );
}

fn vector_iterator_types() {
    let mut v: cut::Vector<i32> = (0..10).collect();
    let mut it: cut::vector::Iter<'_, i32> = v.iter();
    de(&it);
    exact(&it);
    fused(&it);
    assert_eq!((it.next(), it.next_back(), it.len()), (Some(&0), Some(&9), 8));
    let mut im: cut::vector::IterMut<'_, i32> = v.iter_mut();
    de(&im);
    exact(&im);
    fused(&im);
    *im.next_back().unwrap() = 90;
    let ch: cut::vector::Chunks<'_, i32> = v.leaves();
    de(&ch);
    fused(&ch);
    let mut chm: cut::vector::ChunksMut<'_, i32> = v.leaves_mut();
    de(&chm);
    fused(&chm);
    assert!(chm.next_back().is_some());
    let mut ci: cut::vector::ConsumingIter<i32> = v.into_iter();
    de(&ci);
    exact(&ci);
    fused(&ci);
    assert_eq!((ci.len(), ci.next(), ci.next_back()), (10, Some(0), Some(90)));
}

fn vector_focus() {
    vector_focus_read();
    vector_focus_write();
    vector_iterator_types();
}
