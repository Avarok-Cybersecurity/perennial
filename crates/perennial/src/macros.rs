//! The logic of the user macros, written once. Each crate exports thin wrappers
//! (`vector!`, `hashmap!`, …) that name its own collection type and forward here.

/// Builds a collection of type `$t` by pushing each element at the back.
#[doc(hidden)]
#[macro_export]
macro_rules! __vector {
    ($t:ty;) => { <$t>::new() };
    ($t:ty; $($x:expr),*) => {{
        let mut l = <$t>::new();
        $( l.push_back($x); )*
        l
    }};
    ($t:ty; $($x:expr ,)*) => { $crate::__vector!($t; $($x),*) };
}

/// Builds a map of type `$t` by inserting each pair; later duplicates overwrite.
#[doc(hidden)]
#[macro_export]
macro_rules! __map {
    ($t:ty;) => { <$t>::new() };
    ($t:ty; $( $key:expr => $value:expr ),*) => {{
        let mut map = <$t>::new();
        $( map.insert($key, $value); )*
        map
    }};
    ($t:ty; $( $key:expr => $value:expr ,)*) => { $crate::__map!($t; $($key => $value),*) };
}

/// Builds a set of type `$t` by inserting each element.
#[doc(hidden)]
#[macro_export]
macro_rules! __set {
    ($t:ty;) => { <$t>::new() };
    ($t:ty; $($x:expr),*) => {{
        let mut set = <$t>::new();
        $( set.insert($x); )*
        set
    }};
    ($t:ty; $($x:expr ,)*) => { $crate::__set!($t; $($x),*) };
}

/// Looks up a path of keys and indices through nested collections.
#[doc(hidden)]
#[macro_export]
macro_rules! __get_in {
    ($target:expr, $path:expr => $($tail:tt) => *) => {
        $target.get($path).and_then(|v| $crate::__get_in!(v, $($tail) => *))
    };
    ($target:expr, $path:expr) => {
        $target.get($path)
    };
}

/// Replaces the value at a path through nested collections, persistently.
#[doc(hidden)]
#[macro_export]
macro_rules! __update_in {
    ($target:expr, $path:expr => $($tail:tt) => *, $value:expr) => {{
        let target = &$target;
        let child = target
            .get($path)
            .expect("update_in! macro: key not found in target");
        target.update($path, $crate::__update_in!(*child, $($tail) => *, $value))
    }};
    ($target:expr, $path:expr, $value:expr) => {{
        let inner = &$target;
        inner.update($path, $value)
    }};
}
