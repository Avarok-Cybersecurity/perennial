//! `Vector`: any sequence of calls on three vectors leaves in each what a `Vec` holds after the same
//! calls, and its tree passes the crate's own consistency check after every call.
#![no_main]
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use perennial::Vector;

#[derive(Arbitrary, Debug)]
enum Op {
    PushBack(u8),
    PushFront(u8),
    PopBack,
    PopFront,
    Extend(u16, u8),
    PushFrontMany(u16, u8),
    PopMany(u16, bool),
    Set(u32, u8),
    Update(u32, u8),
    Insert(u32, u8),
    Remove(u32),
    Swap(u32, u32),
    Append(u8),
    Prepend(u8),
    SplitOff(u32, u8),
    Slice(u32, u32, u8),
    Take(u32),
    Skip(u32),
    Truncate(u32),
    Retain(u8),
    Sort,
    InsertOrd(u8),
    Copy(u8),
    Focus(u32, u32),
    FocusMut(u32, u32),
    Leaves(u8),
    Clear,
}

/// The longest vector kept; joining stops there.
const LONGEST: usize = 40_000;

fn run(count: u16, start: u8) -> impl Iterator<Item = u8> {
    (0..count % 5000).map(move |i| start.wrapping_add((i % 251) as u8))
}

fn place(at: u32, len: usize) -> usize {
    at as usize % (len + 1)
}

fn step(vector: &mut Vector<u8>, model: &mut Vec<u8>, op: Op) -> Option<(u8, Vector<u8>, Vec<u8>)> {
    let len = model.len();
    match op {
        Op::PushBack(a) => {
            vector.push_back(a);
            model.push(a);
        }
        Op::PushFront(a) => {
            vector.push_front(a);
            model.insert(0, a);
        }
        Op::PopBack => assert_eq!(vector.pop_back(), model.pop()),
        Op::PopFront => assert_eq!(vector.pop_front(), (len > 0).then(|| model.remove(0))),
        Op::Extend(count, start) if len < LONGEST => {
            vector.extend(run(count, start));
            model.extend(run(count, start));
        }
        Op::PushFrontMany(count, start) if len < LONGEST => {
            run(count, start).for_each(|a| vector.push_front(a));
            let mut front: Vec<u8> = run(count, start).collect();
            front.reverse();
            model.splice(0..0, front);
        }
        Op::PopMany(count, front) => {
            let count = usize::from(count).min(len);
            let out: Vec<u8> = (0..count)
                .filter_map(|_| {
                    if front {
                        vector.pop_front()
                    } else {
                        vector.pop_back()
                    }
                })
                .collect();
            if front {
                assert!(model.drain(..count).eq(out), "from the front");
            } else {
                assert!(model.drain(len - count..).rev().eq(out), "from the back");
            }
        }
        Op::Set(at, a) if len > 0 => {
            let at = at as usize % len;
            assert_eq!(vector.set(at, a), std::mem::replace(&mut model[at], a));
        }
        Op::Update(at, a) if len > 0 => {
            *vector = vector.update(at as usize % len, a);
            model[at as usize % len] = a;
        }
        Op::Insert(at, a) => {
            vector.insert(place(at, len), a);
            model.insert(place(at, len), a);
        }
        Op::Remove(at) if len > 0 => {
            assert_eq!(
                vector.remove(at as usize % len),
                model.remove(at as usize % len)
            );
        }
        Op::Swap(a, b) if len > 0 => {
            vector.swap(a as usize % len, b as usize % len);
            model.swap(a as usize % len, b as usize % len);
        }
        Op::SplitOff(at, to) => {
            let at = place(at, len);
            return Some((to, vector.split_off(at), model.split_off(at)));
        }
        Op::Slice(a, b, to) => {
            let (a, b) = (place(a.min(b), len), place(a.max(b), len));
            let (a, b) = (a.min(b), a.max(b));
            return Some((to, vector.slice(a..b), model.drain(a..b).collect()));
        }
        Op::Take(n) => {
            *vector = vector.take(place(n, len));
            model.truncate(place(n, len));
        }
        Op::Skip(n) => {
            *vector = vector.skip(place(n, len));
            model.drain(..place(n, len));
        }
        Op::Truncate(n) => {
            vector.truncate(place(n, len));
            model.truncate(place(n, len));
        }
        Op::Retain(n) => {
            vector.retain(|a| a % (n % 7 + 2) != 0);
            model.retain(|a| a % (n % 7 + 2) != 0);
        }
        Op::Sort => {
            vector.sort();
            model.sort_unstable();
        }
        Op::InsertOrd(a) => {
            vector.sort();
            model.sort_unstable();
            vector.insert_ord(a);
            model.insert(model.partition_point(|x| *x <= a), a);
            assert_eq!(
                vector.binary_search(&a).is_ok(),
                model.binary_search(&a).is_ok()
            );
        }
        Op::Focus(a, b) => {
            let (a, b) = (place(a, len), place(b, len));
            let (a, b) = (a.min(b), a.max(b));
            let mut part = vector.focus().narrow(a..b);
            let wanted = &model[a..b];
            assert_eq!(part.len(), wanted.len());
            let mut at = wanted.len();
            while at > 0 {
                let (range, chunk) = part.chunk_at(at - 1);
                assert!(range.contains(&(at - 1)) && *chunk == wanted[range.clone()]);
                at = range.start;
            }
            assert_eq!(part.get(wanted.len()), None);
        }
        Op::FocusMut(a, b) => {
            let (a, b) = (place(a, len), place(b, len));
            let (a, b) = (a.min(b), a.max(b));
            let (_, rest) = vector.focus_mut().split_at(a);
            let (mut part, _) = rest.split_at(b - a);
            (0..b - a)
                .step_by(37)
                .for_each(|i| *part.index_mut(i) ^= 0x55);
            model[a..b].iter_mut().step_by(37).for_each(|a| *a ^= 0x55);
        }
        Op::Leaves(x) => {
            vector
                .leaves_mut()
                .flatten()
                .for_each(|a| *a = a.wrapping_add(x));
            model.iter_mut().for_each(|a| *a = a.wrapping_add(x));
            assert!(vector.leaves().flatten().eq(model.iter()), "leaf by leaf");
        }
        Op::Clear => (*vector, *model) = Default::default(),
        _ => {}
    }
    None
}

fn compare(vector: &Vector<u8>, model: &[u8]) {
    vector.assert_invariants();
    assert_eq!(
        (vector.len(), vector.is_empty()),
        (model.len(), model.is_empty())
    );
    assert!(vector.iter().eq(model), "the same elements");
    assert_eq!(
        (vector.front(), vector.back()),
        (model.first(), model.last())
    );
    for at in (0..=model.len()).step_by(model.len() / 16 + 1) {
        assert_eq!(vector.get(at), model.get(at));
    }
    assert_eq!(vector.get(model.len()), None);
}

fuzz_target!(|ops: Vec<(u8, Op)>| {
    let mut vectors: [Vector<u8>; 3] = Default::default();
    let mut models: [Vec<u8>; 3] = Default::default();
    for (at, op) in ops.into_iter().take(40) {
        let at = usize::from(at) % 3;
        match op {
            Op::Copy(to) => {
                vectors[usize::from(to) % 3] = vectors[at].clone();
                models[usize::from(to) % 3] = models[at].clone();
            }
            Op::Append(with) | Op::Prepend(with) => {
                let with = usize::from(with) % 3;
                let (mut a, mut b) = (vectors[at].clone(), vectors[with].clone());
                let (mut x, mut y) = (models[at].clone(), models[with].clone());
                if matches!(op, Op::Prepend(_)) {
                    std::mem::swap(&mut a, &mut b);
                    std::mem::swap(&mut x, &mut y);
                }
                if x.len() + y.len() <= LONGEST {
                    a.append(b);
                    x.append(&mut y);
                    (vectors[at], models[at]) = (a, x);
                }
            }
            op => {
                if let Some((to, v, m)) = step(&mut vectors[at], &mut models[at], op) {
                    compare(&v, &m);
                    compare(&vectors[at], &models[at]);
                    vectors[usize::from(to) % 3] = v;
                    models[usize::from(to) % 3] = m;
                }
            }
        }
        compare(&vectors[at], &models[at]);
    }
    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
        compare(&vectors[a], &models[a]);
        assert!(
            vectors[a].iter().rev().eq(models[a].iter().rev()),
            "backwards"
        );
        assert_eq!(vectors[a].cmp(&vectors[b]), models[a].cmp(&models[b]));
    }
});
