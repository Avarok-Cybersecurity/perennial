//! `HashMap`: any sequence of calls on four maps, with a hasher that crowds or spreads the keys,
//! leaves in each what an ordinary map holds after the same calls.
#![no_main]
use libfuzzer_sys::fuzz_target;
use perennial::HashMap;

#[path = "../maps.rs"]
#[macro_use]
mod maps;
use maps::{Crowded, Model, Op};

type Map = HashMap<u16, u8, Crowded>;

fn compare(map: &Map, model: &Model) {
    assert_eq!((map.len(), map.is_empty()), (model.len(), model.is_empty()));
    let mut listed: Vec<(u16, u8)> = map.iter().map(|(&k, &v)| (k, v)).collect();
    listed.sort_unstable();
    assert!(
        listed
            .iter()
            .copied()
            .eq(model.iter().map(|(&k, &v)| (k, v))),
        "the same entries"
    );
    for (k, v) in model {
        assert_eq!(map.get(k), Some(v));
        assert_eq!(
            map.contains_key(&k.wrapping_add(1)),
            model.contains_key(&k.wrapping_add(1))
        );
    }
}

fuzz_target!(|input: (u8, Vec<(u8, Op)>)| {
    let hasher = Crowded::new(input.0);
    let mut maps: [Map; 4] = std::array::from_fn(|_| HashMap::with_hasher(hasher.clone()));
    let mut models: [Model; 4] = Default::default();
    for (at, op) in input.1.into_iter().take(48) {
        let at = usize::from(at) % 4;
        if let Op::Retain(n) = op {
            maps[at].retain(|k, v| (k ^ u16::from(*v)) % (u16::from(n) + 1) != 0);
            models[at].retain(|k, v| (*k ^ u16::from(*v)) % (u16::from(n) + 1) != 0);
        }
        step!(maps, models, at, op);
        compare(&maps[at], &models[at]);
    }
    for (a, b) in [(0, 1), (1, 0), (2, 3), (3, 3)] {
        compare(&maps[a], &models[a]);
        assert_eq!(maps[a] == maps[b], models[a] == models[b]);
        let inside = models[a].iter().all(|(k, v)| models[b].get(k) == Some(v));
        assert_eq!(maps[a].is_submap(&maps[b]), inside);
        let smaller = models[a].len() < models[b].len();
        assert_eq!(maps[a].is_proper_submap(&maps[b]), inside && smaller);
    }
});
