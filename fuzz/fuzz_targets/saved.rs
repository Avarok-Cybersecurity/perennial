//! Collections read from a file (feature `serde`): any JSON is refused or read as the standard
//! collections read it, and what is written reads back equal.
#![no_main]
use libfuzzer_sys::fuzz_target;
use perennial::{HashMap, HashSet, OrdMap, OrdSet, Vector};
use serde::{de::DeserializeOwned, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Reads `json` as both types; if both are read, `ours` must hold what `theirs` holds.
fn same<Ours, Theirs>(json: &[u8], equal: fn(&Ours, &Theirs) -> bool)
where
    Ours: DeserializeOwned + Serialize,
    Theirs: DeserializeOwned,
{
    let ours = serde_json::from_slice::<Ours>(json).ok();
    let theirs = serde_json::from_slice::<Theirs>(json).ok();
    assert_eq!(
        ours.is_some(),
        theirs.is_some(),
        "read by both or by neither"
    );
    if let (Some(ours), Some(theirs)) = (ours, theirs) {
        assert!(equal(&ours, &theirs), "the same contents");
        let text = serde_json::to_vec(&ours).expect("written");
        assert!(equal(
            &serde_json::from_slice(&text).expect("read back"),
            &theirs
        ));
    }
}

fuzz_target!(|json: &[u8]| {
    same::<Vector<i64>, Vec<i64>>(json, |a, b| a.iter().eq(b));
    same::<OrdSet<String>, BTreeSet<String>>(json, |a, b| a.iter().eq(b));
    same::<HashSet<i64>, BTreeSet<i64>>(json, |a, b| {
        a.len() == b.len() && b.iter().all(|x| a.contains(x))
    });
    same::<OrdMap<String, i64>, BTreeMap<String, i64>>(json, |a, b| a.iter().eq(b));
    same::<HashMap<String, Vector<i64>>, BTreeMap<String, Vec<i64>>>(json, |a, b| {
        a.len() == b.len()
            && b.iter()
                .all(|(k, v)| a.get(k).is_some_and(|w| w.iter().eq(v)))
    });
});
