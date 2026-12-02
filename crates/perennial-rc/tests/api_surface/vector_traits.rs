// Vector: trait implementations (docs/compat/vector-types.md "Trait implementations").

fn vector_traits() {
    let v: cut::Vector<i32> = cut::vector![10, 20, 30];
    let c = v.clone();
    assert_eq!(c, v);
    let d: cut::Vector<i32> = Default::default();
    assert!(d.is_empty());
    assert_eq!(format!("{:?}", v), "[10, 20, 30]");
    assert_eq!(format!("{:#?}", v), format!("{:#?}", vec![10, 20, 30]));
    let nan: cut::Vector<f64> = cut::vector![f64::NAN];
    assert!(nan != nan.clone());
    eq(&v);
    ord(&v);
    assert!(cut::vector![1, 2] < cut::vector![1, 3]);
    assert!(cut::vector![1, 2] < cut::vector![1, 2, 0]);
    assert_eq!(nan.partial_cmp(&nan.clone()), None);
    assert_eq!(v.cmp(&c), std::cmp::Ordering::Equal);
    assert_eq!(hash_of(&v), hash_seq(&[10, 20, 30]));

    let mut m = v.clone();
    assert_eq!(m[2], 30);
    m[2] = 33;
    assert_eq!(m, cut::vector![10, 20, 33]);
    assert_eq!(
        panic_text(|| {
            let v: cut::Vector<i32> = cut::vector![1, 2];
            let _ = v[5];
        }),
        "Vector::index: index out of bounds: 5 < 2"
    );
    assert_eq!(
        panic_text(|| {
            let mut v: cut::Vector<i32> = cut::vector![1, 2];
            v[5] = 0;
        }),
        "Vector::index_mut: index out of bounds"
    );

    let joined: cut::Vector<i32> = v.clone() + cut::vector![40];
    assert_eq!(joined, cut::vector![10, 20, 30, 40]);
    let by_ref: cut::Vector<i32> = &v + &cut::vector![1];
    assert_eq!(by_ref.len(), 4);
    let summed: cut::Vector<i32> = vec![cut::vector![1], cut::vector![2, 3]].into_iter().sum();
    assert_eq!(summed, cut::vector![1, 2, 3]);
    let mut ext = v.clone();
    ext.extend(vec![40, 50]);
    assert_eq!(ext.back(), Some(&50));
    let collected: cut::Vector<i32> = (1..4).collect();
    assert_eq!(collected, cut::vector![1, 2, 3]);
    let owned: Vec<i32> = IntoIterator::into_iter(v.clone()).collect();
    assert_eq!(owned, [10, 20, 30]);
    let mut refs = Vec::new();
    for x in &v {
        refs.push(*x);
    }
    assert_eq!(refs, [10, 20, 30]);

    assert_eq!(cut::Vector::from(vec![1, 2]), cut::vector![1, 2]);
    assert_eq!(cut::Vector::from(&vec![1, 2]), cut::vector![1, 2]);
    assert_eq!(cut::Vector::from(&[1, 2][..]), cut::vector![1, 2]);
    let (a, b) = ("a".to_string(), "b".to_string());
    let strs: cut::Vector<&String> = cut::vector![&a, &b];
    let strings: cut::Vector<String> = cut::Vector::from(&strs);
    assert_eq!(strings, cut::vector!["a".to_string(), "b".to_string()]);
}
