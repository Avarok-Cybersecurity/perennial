//! The table of contenders and the dispatch from a cell name to its workload.

use crate::maps::{self, Prepare};
use crate::{resolver, vectors};

pub const SAMPLES: usize = 5;

pub struct Job {
    prepare: Prepare,
    family: String,
    workload: String,
}

impl Job {
    pub fn ops(&self, n: usize) -> usize {
        match self.family.as_str() {
            "vector" => vectors::ops(&self.workload, n),
            _ => n,
        }
    }
    pub fn run(&self) -> std::time::Duration {
        let body = (self.prepare)();
        let start = std::time::Instant::now();
        body();
        start.elapsed()
    }
}

/// (family, contender, crate version) for every contender measured.
pub const CONTENDERS: &[(&str, &str, &str)] = &[
    ("ordmap", "perennial", "0.1.0"), ("ordmap", "perennial-rc", "0.1.0"), ("ordmap", "imbl", "7.0.2"),
    ("ordmap", "im", "15.1.0"), ("ordmap", "im-rc", "15.1.0"), ("ordmap", "rpds", "1.2.1"),
    ("ordmap", "rpds-sync", "1.2.1"), ("ordmap", "std", "rustc"),
    ("hashmap", "perennial", "0.1.0"), ("hashmap", "perennial-rc", "0.1.0"), ("hashmap", "imbl", "7.0.2"),
    ("hashmap", "im", "15.1.0"), ("hashmap", "im-rc", "15.1.0"), ("hashmap", "rpds", "1.2.1"),
    ("hashmap", "rpds-sync", "1.2.1"), ("hashmap", "std", "rustc"),
    ("vector", "perennial", "0.1.0"), ("vector", "perennial-rc", "0.1.0"), ("vector", "imbl", "7.0.2"),
    ("vector", "im", "15.1.0"), ("vector", "im-rc", "15.1.0"), ("vector", "rpds", "1.2.1"),
    ("vector", "rpds-sync", "1.2.1"), ("vector", "std", "rustc"),
    ("resolver", "perennial", "0.1.0"), ("resolver", "perennial-rc", "0.1.0"), ("resolver", "imbl", "7.0.2"),
    ("resolver", "im", "15.1.0"), ("resolver", "im-rc", "15.1.0"), ("resolver", "std", "rustc"),
];

pub fn version(contender: &str) -> &'static str {
    CONTENDERS.iter().find(|c| c.1 == contender).map_or("unknown", |c| c.2)
}

/// Whether a cell is measured at this size; the exclusions are stated in the README.
fn measurable(family: &str, contender: &str, workload: &str, n: usize) -> bool {
    // Keeping every version of a std collection alive means one deep copy per version:
    // gigabytes at n = 100,000. Not measured; the README says so.
    if contender == "std" && workload == "clone-mutate" {
        return false;
    }
    // The trace deep-copies a std context every 4 steps: hours at n = 1,000,000.
    if contender == "std" && family == "resolver" && n > 100_000 {
        return false;
    }
    prepare(family, contender, workload, 16).is_some()
}

fn prepare(family: &str, contender: &str, workload: &str, n: usize) -> Option<Prepare> {
    use std::collections as sc;
    match (family, contender) {
        ("ordmap", "perennial") => maps::workload::<perennial::OrdMap<u64, u64>>(workload, n),
        ("ordmap", "perennial-rc") => maps::workload::<perennial_rc::OrdMap<u64, u64>>(workload, n),
        ("ordmap", "imbl") => maps::workload::<imbl::OrdMap<u64, u64>>(workload, n),
        ("ordmap", "im") => maps::workload::<im::OrdMap<u64, u64>>(workload, n),
        ("ordmap", "im-rc") => maps::workload::<im_rc::OrdMap<u64, u64>>(workload, n),
        ("ordmap", "rpds") => maps::workload::<rpds::RedBlackTreeMap<u64, u64>>(workload, n),
        ("ordmap", "rpds-sync") => maps::workload::<rpds::RedBlackTreeMapSync<u64, u64>>(workload, n),
        ("ordmap", "std") => maps::workload::<sc::BTreeMap<u64, u64>>(workload, n),
        ("hashmap", "perennial") => maps::workload::<perennial::HashMap<u64, u64>>(workload, n),
        ("hashmap", "perennial-rc") => maps::workload::<perennial_rc::HashMap<u64, u64>>(workload, n),
        ("hashmap", "imbl") => maps::workload::<imbl::HashMap<u64, u64>>(workload, n),
        ("hashmap", "im") => maps::workload::<im::HashMap<u64, u64>>(workload, n),
        ("hashmap", "im-rc") => maps::workload::<im_rc::HashMap<u64, u64>>(workload, n),
        ("hashmap", "rpds") => maps::workload::<rpds::HashTrieMap<u64, u64>>(workload, n),
        ("hashmap", "rpds-sync") => maps::workload::<rpds::HashTrieMapSync<u64, u64>>(workload, n),
        ("hashmap", "std") => maps::workload::<sc::HashMap<u64, u64>>(workload, n),
        ("vector", "perennial") => vectors::workload::<perennial::Vector<u64>>(workload, n),
        ("vector", "perennial-rc") => vectors::workload::<perennial_rc::Vector<u64>>(workload, n),
        ("vector", "imbl") => vectors::workload::<imbl::Vector<u64>>(workload, n),
        ("vector", "im") => vectors::workload::<im::Vector<u64>>(workload, n),
        ("vector", "im-rc") => vectors::workload::<im_rc::Vector<u64>>(workload, n),
        ("vector", "rpds") => vectors::workload::<rpds::Vector<u64>>(workload, n),
        ("vector", "rpds-sync") => vectors::workload::<rpds::VectorSync<u64>>(workload, n),
        ("vector", "std") => vectors::workload::<Vec<u64>>(workload, n),
        ("resolver", "perennial") => resolver::workload::<resolver::Perennial>(workload, n),
        ("resolver", "perennial-rc") => resolver::workload::<resolver::PerennialRc>(workload, n),
        ("resolver", "imbl") => resolver::workload::<resolver::Imbl>(workload, n),
        ("resolver", "im") => resolver::workload::<resolver::Im>(workload, n),
        ("resolver", "im-rc") => resolver::workload::<resolver::ImRc>(workload, n),
        ("resolver", "std") => resolver::workload::<resolver::Std>(workload, n),
        _ => None,
    }
}

pub fn job(family: &str, contender: &str, workload: &str, n: usize) -> Option<Job> {
    if !measurable(family, contender, workload, n) {
        return None;
    }
    prepare(family, contender, workload, n).map(|prepare| Job {
        prepare,
        family: family.to_owned(),
        workload: workload.to_owned(),
    })
}

/// Every measurable cell as "family contender workload n", for the driver.
pub fn all_cells(sizes: &[usize]) -> Vec<String> {
    let mut out = Vec::new();
    for &(family, contender, _) in CONTENDERS {
        let names: &[&str] = match family {
            "vector" => &vectors::WORKLOADS,
            "resolver" => &resolver::WORKLOADS,
            _ => &maps::WORKLOADS,
        };
        for w in names {
            for &n in sizes {
                if measurable(family, contender, w, n) {
                    out.push(format!("{family} {contender} {w} {n}"));
                }
            }
        }
    }
    out
}
