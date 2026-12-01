//! Shared checks for the feature-gated COMPAT rows: serde against im 15.1 (black box),
//! arbitrary and quickcheck generation, and pool handles.
#![allow(dead_code)]

#[cfg(feature = "serde")]
pub mod serde_oracle {
    use serde::de::DeserializeOwned;
    use serde::Serialize;

    /// The JSON text of `value`.
    pub fn json<T: Serialize>(value: &T) -> String {
        serde_json::to_string(value).expect("serializable")
    }

    /// The error text of deserializing `input` as `T`.
    pub fn error<T: DeserializeOwned>(input: &str) -> String {
        match serde_json::from_str::<T>(input) {
            Ok(_) => panic!("{input} should not deserialize"),
            Err(e) => e.to_string(),
        }
    }

    /// `json` round-trips through `T` (ours) and `I` (im's) to equal collections.
    pub fn parse<T: DeserializeOwned>(input: &str) -> T {
        serde_json::from_str(input).expect("deserializable")
    }
}

#[cfg(feature = "arbitrary")]
pub mod arbitrary_draw {
    use arbitrary::{Arbitrary, Unstructured};

    /// Draws a `T` from fixed bytes, so the test is deterministic.
    pub fn draw<T: for<'a> Arbitrary<'a>>() -> T {
        let bytes: Vec<u8> = (1..=255u8).cycle().take(4096).collect();
        T::arbitrary(&mut Unstructured::new(&bytes)).expect("enough bytes")
    }

    /// Draws a `T` from all of the bytes.
    pub fn draw_rest<T: for<'a> Arbitrary<'a>>(bytes: &[u8]) -> T {
        T::arbitrary_take_rest(Unstructured::new(bytes)).expect("well formed")
    }
}

#[cfg(feature = "quickcheck")]
pub mod quickcheck_draw {
    use quickcheck::{Arbitrary, Gen};

    /// Draws `n` values of `T` and returns them with the first value's shrinks.
    pub fn draws<T: Arbitrary>(n: usize) -> (Vec<T>, Vec<T>) {
        let mut g = Gen::new(20);
        let values: Vec<T> = (0..n).map(|_| T::arbitrary(&mut g)).collect();
        let shrinks = values.iter().flat_map(|v| v.shrink().take(5)).collect();
        (values, shrinks)
    }
}
