//! The same text compiles against perennial-rc and im-rc 15.1.0 and runs against both: every
//! item docs/compat/*.md lists as `same` for im 15.1, called through `cut::` paths only.
//! `crate_items.rs` holds the helpers the other body files share, so it is included first.

mod ours {
    use perennial_rc as cut;
    include!("api_surface/crate_items.rs");
    include!("api_surface/vector_core.rs");
    include!("api_surface/vector_focus.rs");
    include!("api_surface/vector_traits.rs");
    include!("api_surface/hashmap_core.rs");
    include!("api_surface/hashmap_traits.rs");
    include!("api_surface/hashset.rs");
    include!("api_surface/ordmap_core.rs");
    include!("api_surface/ordmap_traits.rs");
    include!("api_surface/ordset.rs");

    #[test]
    fn crate_and_vector() {
        crate_items();
        vector_core();
        vector_focus();
        vector_traits();
    }

    #[test]
    fn hash_collections() {
        hashmap_core();
        hashmap_entry();
        hashmap_iterator_types();
        hashmap_traits();
        hashset_surface();
    }

    #[test]
    fn ord_collections() {
        ordmap_core();
        ordmap_entry();
        ordmap_iterator_types();
        ordmap_traits();
        ordset_surface();
    }
}

mod theirs {
    use im_rc as cut;
    include!("api_surface/crate_items.rs");
    include!("api_surface/vector_core.rs");
    include!("api_surface/vector_focus.rs");
    include!("api_surface/vector_traits.rs");
    include!("api_surface/hashmap_core.rs");
    include!("api_surface/hashmap_traits.rs");
    include!("api_surface/hashset.rs");
    include!("api_surface/ordmap_core.rs");
    include!("api_surface/ordmap_traits.rs");
    include!("api_surface/ordset.rs");

    #[test]
    fn crate_and_vector() {
        crate_items();
        vector_core();
        vector_focus();
        vector_traits();
    }

    #[test]
    fn hash_collections() {
        hashmap_core();
        hashmap_entry();
        hashmap_iterator_types();
        hashmap_traits();
        hashset_surface();
    }

    #[test]
    fn ord_collections() {
        ordmap_core();
        ordmap_entry();
        ordmap_iterator_types();
        ordmap_traits();
        ordset_surface();
    }
}
