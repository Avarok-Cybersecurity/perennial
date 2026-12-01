//! The user macros of a crate (`vector!`, `hashmap!`, …), stamped out once per crate.
//!
//! Each crate invokes `__user_macros!($ crate, <its name>)`: the `$` and `crate` tokens come
//! from the invoking crate, so the generated macros build that crate's own collection types.
//! The logic they forward to lives in `macros.rs` and is re-exported at both crate roots.

/// Defines `vector!`, `hashmap!`, `hashset!`, `ordmap!`, `ordset!`, `get_in!` and `update_in!`.
#[doc(hidden)]
#[macro_export]
macro_rules! __user_macros {
    ($d:tt $k:tt, $name:ident) => {
        #[doc = concat!(
            "Builds a [`Vector`](crate::Vector) of the elements in order; a trailing comma is ",
            "allowed.\n\n```\nlet v = ", stringify!($name), "::vector![1, 2, 3];\n",
            "assert_eq!(v.len(), 3);\n```"
        )]
        #[macro_export]
        macro_rules! vector {
            () => { $d $k::__vector!($d $k::Vector<_>;) };
            ($d($d x:expr),*) => { $d $k::__vector!($d $k::Vector<_>; $d($d x),*) };
            ($d($d x:expr ,)*) => { $d $k::__vector!($d $k::Vector<_>; $d($d x),*) };
        }

        #[doc = concat!(
            "Builds a [`HashMap`](crate::HashMap) with the default hasher; later duplicate keys ",
            "overwrite.\n\n```\nlet m = ", stringify!($name), "::hashmap!{1 => \"a\", 2 => \"b\"};\n",
            "assert_eq!(m[&2], \"b\");\n```"
        )]
        #[cfg(feature = "std")]
        #[macro_export]
        macro_rules! hashmap {
            () => { $d $k::__map!($d $k::HashMap<_, _>;) };
            ($d( $d key:expr => $d value:expr ),*) => {
                $d $k::__map!($d $k::HashMap<_, _>; $d($d key => $d value),*)
            };
            ($d( $d key:expr => $d value:expr ,)*) => {
                $d $k::__map!($d $k::HashMap<_, _>; $d($d key => $d value),*)
            };
        }

        #[doc = concat!(
            "Builds a [`HashSet`](crate::HashSet) with the default hasher.\n\n```\nlet s = ",
            stringify!($name), "::hashset![1, 2, 2];\nassert_eq!(s.len(), 2);\n```"
        )]
        #[cfg(feature = "std")]
        #[macro_export]
        macro_rules! hashset {
            () => { $d $k::__set!($d $k::HashSet<_>;) };
            ($d($d x:expr),*) => { $d $k::__set!($d $k::HashSet<_>; $d($d x),*) };
            ($d($d x:expr ,)*) => { $d $k::__set!($d $k::HashSet<_>; $d($d x),*) };
        }

        #[doc = concat!(
            "Builds an [`OrdMap`](crate::OrdMap); later duplicate keys overwrite.\n\n```\nlet m = ",
            stringify!($name), "::ordmap!{2 => \"b\", 1 => \"a\"};\n",
            "assert_eq!(m.get_min(), Some(&(1, \"a\")));\n```"
        )]
        #[macro_export]
        macro_rules! ordmap {
            () => { $d $k::__map!($d $k::OrdMap<_, _>;) };
            ($d( $d key:expr => $d value:expr ),*) => {
                $d $k::__map!($d $k::OrdMap<_, _>; $d($d key => $d value),*)
            };
        }

        #[doc = concat!(
            "Builds an [`OrdSet`](crate::OrdSet).\n\n```\nlet s = ", stringify!($name),
            "::ordset![3, 1, 2];\nassert_eq!(s.get_min(), Some(&1));\n```"
        )]
        #[macro_export]
        macro_rules! ordset {
            () => { $d $k::__set!($d $k::OrdSet<_>;) };
            ($d($d x:expr),*) => { $d $k::__set!($d $k::OrdSet<_>; $d($d x),*) };
        }

        #[doc = concat!(
            "Looks up a path through nested collections: `Option<&T>`, `None` on any missing ",
            "step. Map steps are `&key`, vector steps `usize`.\n\n```\nuse ", stringify!($name),
            "::{get_in, vector};\nlet v = vector![vector![1, 2, 3], vector![4, 5, 6]];\n",
            "assert_eq!(get_in![v, 1 => 2], Some(&6));\n```"
        )]
        #[macro_export]
        macro_rules! get_in {
            ($d target:expr, $d path:expr => $d($d tail:tt) => *) => {
                $d $k::__get_in!($d target, $d path => $d($d tail) => *)
            };
            ($d target:expr, $d path:expr) => { $d $k::__get_in!($d target, $d path) };
        }

        #[doc = concat!(
            "Returns a copy of the target with the value at a path replaced, by a persistent ",
            "`update` at each level. A missing final map key is inserted; a missing ",
            "intermediate step or vector index panics.\n\n```\nuse ", stringify!($name),
            "::{update_in, vector};\nlet v = vector![vector![1, 2, 3], vector![4, 5, 6]];\n",
            "assert_eq!(update_in![v, 1 => 2, 9], vector![vector![1, 2, 3], vector![4, 5, 9]]);\n```"
        )]
        #[macro_export]
        macro_rules! update_in {
            ($d target:expr, $d path:expr => $d($d tail:tt) => *, $d value:expr) => {
                $d $k::__update_in!($d target, $d path => $d($d tail) => *, $d value)
            };
            ($d target:expr, $d path:expr, $d value:expr) => {
                $d $k::__update_in!($d target, $d path, $d value)
            };
        }
    };
}
