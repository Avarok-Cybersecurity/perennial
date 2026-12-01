//! Large vectors: deep trees from concatenation and splitting, large delete/iterate
//! (docs/spec/imbl-differences.md), clone-then-mutate independence (the RUSTSEC-2023-0126
//! class) and dropping 10^7 elements on a small stack.

mod compat_vector_common;
use compat_vector_common::*;

both!(
    deep_concat_and_split,
    large_delete_and_iterate,
    clone_then_mutate_independence
);

#[test]
fn drop_ten_million_on_a_small_stack() {
    let t = std::thread::Builder::new().stack_size(64 * 1024).spawn(|| {
        let mut v: GenericVector<u32, ArcK> = (0..10_000_000).collect();
        let mut front: GenericVector<u32, ArcK> = GenericVector::new();
        for i in 0..100_000 {
            front.push_front(i);
        }
        v.append(front);
        let copy = v.clone();
        v.set(5_000_000, 0);
        let n = v.len() + copy.len();
        drop(v);
        drop(copy);
        n
    });
    assert_eq!(t.unwrap().join().unwrap(), 20_200_000);
}

/// A small deterministic generator (no I/O, no global state).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % bound.max(1)
    }
}

fn check<P: SharedPointerKind>(v: &GenericVector<u32, P>, model: &[u32], rng: &mut Lcg) {
    v.assert_invariants();
    assert_eq!(v.len(), model.len());
    for _ in 0..200 {
        let i = rng.next(model.len());
        assert_eq!(v.get(i), model.get(i));
    }
    let mut f = v.focus();
    for i in (0..model.len()).step_by(997) {
        assert_eq!(f.get(i), model.get(i));
    }
}

mod bodies {
    use super::*;

    pub fn deep_concat_and_split<P: SharedPointerKind>() {
        let mut rng = Lcg(7);
        let mut v: GenericVector<u32, P> = GenericVector::new();
        let mut model: Vec<u32> = Vec::new();
        let mut next = 0u32;
        while model.len() < 600_000 {
            let bound = if rng.next(4) == 0 { 40_000 } else { 300 };
            let n = 1 + rng.next(bound);
            let piece: Vec<u32> = (next..next + n as u32).collect();
            next += n as u32;
            if rng.next(3) == 0 {
                let mut p: GenericVector<u32, P> = piece.clone().into();
                p.append(v);
                v = p;
                model.splice(0..0, piece);
            } else {
                v.append(piece.clone().into());
                model.extend(piece);
            }
        }
        check(&v, &model, &mut rng);
        for _ in 0..60 {
            let at = rng.next(model.len() + 1);
            let right = v.split_off(at);
            let mright = model.split_off(at);
            check(&v, &model, &mut rng);
            check(&right, &mright, &mut rng);
            let cut = rng.next(model.len() + 1);
            let mid = v.split_off(cut);
            let mmid = model.split_off(cut);
            v.append(right);
            v.append(mid);
            model.extend(mright);
            model.extend(mmid);
            check(&v, &model, &mut rng);
        }
        assert!(v.iter().copied().eq(model.iter().copied()));
        assert!(v.iter().rev().copied().eq(model.iter().rev().copied()));
    }

    pub fn large_delete_and_iterate<P: SharedPointerKind>() {
        let mut rng = Lcg(11);
        let mut v: GenericVector<u32, P> = (0..200_000).collect();
        let mut model: Vec<u32> = (0..200_000).collect();
        for _ in 0..2_000 {
            let i = rng.next(model.len());
            assert_eq!(v.remove(i), model.remove(i));
        }
        for _ in 0..50_000 {
            if rng.next(2) == 0 {
                assert_eq!(v.pop_front(), Some(model.remove(0)));
            } else {
                assert_eq!(v.pop_back(), model.pop());
            }
        }
        check(&v, &model, &mut rng);
        assert!(v.iter().copied().eq(model.iter().copied()));
        assert!(v.clone().into_iter().rev().eq(model.iter().rev().copied()));
    }

    pub fn clone_then_mutate_independence<P: SharedPointerKind>() {
        type Edit<P> = fn(&mut GenericVector<u32, P>);
        let edits: [Edit<P>; 12] = [
            |v| v.push_back(1),
            |v| v.push_front(1),
            |v| {
                v.pop_back();
            },
            |v| {
                v.pop_front();
            },
            |v| v.insert(v.len() / 2, 1),
            |v| {
                v.remove(v.len() / 2);
            },
            |v| {
                v.set(v.len() / 3, 1);
            },
            |v| v.swap(1, v.len() - 2),
            |v| drop(v.split_off(v.len() / 2)),
            |v| v.append(v.clone()),
            |v| v.sort_by(|a, b| b.cmp(a)),
            |v| v.iter_mut().for_each(|e| *e += 1),
        ];
        for n in [3u32, 70, 5_000, 70_000] {
            for edit in edits {
                let original: GenericVector<u32, P> = (0..n).collect();
                let mut copy = original.clone();
                edit(&mut copy);
                assert!(
                    original.iter().copied().eq(0..n),
                    "the original saw the edit"
                );
                let mut copy2 = copy.clone();
                edit(&mut copy2);
                edit(&mut copy);
                assert_eq!(copy, copy2, "two clones diverged under the same edit");
            }
        }
    }
}
