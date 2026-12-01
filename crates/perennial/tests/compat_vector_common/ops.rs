//! Random vector operations for the model test.

use proptest::prelude::*;

/// One operation; indices are reduced modulo the current length when applied.
#[derive(Debug, Clone)]
pub enum Op {
    PushBack(i32),
    PushFront(i32),
    PopBack,
    PopFront,
    Insert(usize, i32),
    Remove(usize),
    Set(usize, i32),
    Swap(usize, usize),
    SplitKeepLeft(usize),
    SplitKeepRight(usize),
    AppendRun(i32, u16),
    AppendSelf,
    PrependSelfHalf,
    Truncate(usize),
    Skip(usize),
    Take(usize),
    Slice(usize, usize),
    Retain(i32),
    SortByKey(i32),
    InsertOrdAfterSort(i32),
    CloneMutate(usize, i32),
}

pub fn op() -> impl Strategy<Value = Op> {
    let i = any::<usize>();
    let x = -1000i32..1000;
    prop_oneof![
        8 => x.clone().prop_map(Op::PushBack),
        5 => x.clone().prop_map(Op::PushFront),
        3 => Just(Op::PopBack),
        3 => Just(Op::PopFront),
        3 => (i, x.clone()).prop_map(|(i, x)| Op::Insert(i, x)),
        3 => i.prop_map(Op::Remove),
        3 => (i, x.clone()).prop_map(|(i, x)| Op::Set(i, x)),
        2 => (i, i).prop_map(|(a, b)| Op::Swap(a, b)),
        2 => i.prop_map(Op::SplitKeepLeft),
        2 => i.prop_map(Op::SplitKeepRight),
        4 => (x.clone(), 0u16..3000).prop_map(|(x, n)| Op::AppendRun(x, n)),
        1 => Just(Op::AppendSelf),
        1 => Just(Op::PrependSelfHalf),
        1 => i.prop_map(Op::Truncate),
        1 => i.prop_map(Op::Skip),
        1 => i.prop_map(Op::Take),
        2 => (i, i).prop_map(|(a, b)| Op::Slice(a, b)),
        1 => (1i32..5).prop_map(Op::Retain),
        1 => (1i32..50).prop_map(Op::SortByKey),
        1 => x.clone().prop_map(Op::InsertOrdAfterSort),
        2 => (i, x).prop_map(|(i, x)| Op::CloneMutate(i, x)),
    ]
}

/// Runs the statement once per persistent implementation, with `$v` bound to it.
#[macro_export]
macro_rules! each {
    ($s:ident, |$v:ident| $body:expr) => {{
        {
            let $v = &mut $s.rc;
            $body;
        }
        {
            let $v = &mut $s.arc;
            $body;
        }
        {
            let $v = &mut $s.imbl;
            $body;
        }
        {
            let $v = &mut $s.imrc;
            $body;
        }
    }};
}

/// Evaluates `$body` per implementation and checks the results agree with the model's.
#[macro_export]
macro_rules! agree {
    ($s:ident, |$v:ident| $body:expr, $model:expr) => {{
        let want = $model;
        {
            let $v = &mut $s.rc;
            assert_eq!($body, want, "perennial rc");
        }
        {
            let $v = &mut $s.arc;
            assert_eq!($body, want, "perennial arc");
        }
        {
            let $v = &mut $s.imbl;
            assert_eq!($body, want, "imbl");
        }
        {
            let $v = &mut $s.imrc;
            assert_eq!($body, want, "im-rc");
        }
    }};
}
