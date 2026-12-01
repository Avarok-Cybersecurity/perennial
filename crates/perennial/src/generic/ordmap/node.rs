//! B+tree nodes: entries live only in leaves; branches hold separator keys,
//! child pointers and the entry count of each child.
//!
//! Separator invariant: `keys[i]` is greater than every key in `children[i]` and
//! less than or equal to every key in `children[i + 1]`. Removing an entry never
//! breaks it, so separators change only when nodes split, merge or rebalance.
//!
//! Depth is bounded: every node but the root holds at least half its capacity,
//! so a tree of `usize::MAX` entries is under 20 levels deep. Recursive descent
//! and the compiler-generated recursive `Drop` therefore cannot exhaust the stack.

use alloc::vec::Vec;
use core::borrow::Borrow;
use core::cmp::Ordering;

use crate::shared_ptr::SharedPointerKind;

/// Most entries a leaf holds.
pub(crate) const LEAF_MAX: usize = 64;
/// Fewest entries a non-root leaf holds.
pub(crate) const LEAF_MIN: usize = LEAF_MAX / 2;
/// Most children a branch holds.
pub(crate) const BRANCH_MAX: usize = 32;
/// Fewest children a non-root branch holds.
pub(crate) const BRANCH_MIN: usize = BRANCH_MAX / 2;

/// A shared pointer to a node.
pub(crate) type NodePtr<K, V, P> = <P as SharedPointerKind>::Pointer<Node<K, V, P>>;

/// A tree node.
pub(crate) enum Node<K, V, P: SharedPointerKind> {
    /// Sorted entries.
    Leaf(Vec<(K, V)>),
    /// Separators and children.
    Branch(Branch<K, V, P>),
}

/// An inner node.
pub(crate) struct Branch<K, V, P: SharedPointerKind> {
    /// `children.len() - 1` separator keys.
    pub(crate) keys: Vec<K>,
    /// The children, each with its entry count.
    pub(crate) children: Vec<Child<K, V, P>>,
}

/// A child pointer and the number of entries below it.
pub(crate) struct Child<K, V, P: SharedPointerKind> {
    pub(crate) len: usize,
    pub(crate) node: NodePtr<K, V, P>,
}

impl<K, V, P: SharedPointerKind> Clone for Child<K, V, P> {
    fn clone(&self) -> Self {
        Child {
            len: self.len,
            node: self.node.clone(),
        }
    }
}

/// Clones `items` into a vector with room for one more, so the edit that
/// follows a copy-on-write does not reallocate.
fn clone_with_room<T: Clone>(items: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(items.len() + 1);
    out.extend(items.iter().cloned());
    out
}

impl<K: Clone, V: Clone, P: SharedPointerKind> Clone for Node<K, V, P> {
    fn clone(&self) -> Self {
        match self {
            Node::Leaf(entries) => Node::Leaf(clone_with_room(entries)),
            Node::Branch(b) => Node::Branch(Branch {
                keys: clone_with_room(&b.keys),
                children: clone_with_room(&b.children),
            }),
        }
    }
}

/// The second part of a pair. The first part is dropped while the second is
/// still an ordinary local, so a panicking `Drop` of the first cannot leak the
/// second (a value in the return slot is not dropped when a destructor panics
/// during the return).
#[inline]
pub(crate) fn second<A, B>((first, second): (A, B)) -> B {
    drop(first);
    second
}

/// Index of the child of `keys` whose range holds `key`.
#[inline]
pub(crate) fn route<K, BK>(keys: &[K], key: &BK) -> usize
where
    K: Borrow<BK>,
    BK: Ord + ?Sized,
{
    keys.partition_point(|s| s.borrow() <= key)
}

/// Position of `key` in a leaf: `Ok` when present, `Err` with the insertion point.
#[inline]
pub(crate) fn search<K, V, BK>(entries: &[(K, V)], key: &BK) -> Result<usize, usize>
where
    K: Borrow<BK>,
    BK: Ord + ?Sized,
{
    entries.binary_search_by(|e| e.0.borrow().cmp(key))
}

impl<K, V, P: SharedPointerKind> Node<K, V, P> {
    /// Number of entries below this node.
    pub(crate) fn len(&self) -> usize {
        match self {
            Node::Leaf(e) => e.len(),
            Node::Branch(b) => b.children.iter().map(|c| c.len).sum(),
        }
    }

    /// Levels below this node (0 for a leaf).
    pub(crate) fn height(&self) -> usize {
        let mut node = self;
        let mut h = 0;
        while let Node::Branch(b) = node {
            node = &b.children[0].node;
            h += 1;
        }
        h
    }

    /// The smallest entry.
    pub(crate) fn first(&self) -> Option<&(K, V)> {
        let mut node = self;
        loop {
            match node {
                Node::Leaf(e) => return e.first(),
                Node::Branch(b) => node = &b.children[0].node,
            }
        }
    }

    /// The largest entry.
    pub(crate) fn last(&self) -> Option<&(K, V)> {
        let mut node = self;
        loop {
            match node {
                Node::Leaf(e) => return e.last(),
                Node::Branch(b) => node = &b.children[b.children.len() - 1].node,
            }
        }
    }

    /// The entry with key equal to `key`.
    pub(crate) fn lookup<BK>(&self, key: &BK) -> Option<&(K, V)>
    where
        K: Borrow<BK>,
        BK: Ord + ?Sized,
    {
        let mut node = self;
        loop {
            match node {
                Node::Leaf(e) => return search(e, key).ok().map(|i| &e[i]),
                Node::Branch(b) => node = &b.children[route(&b.keys, key)].node,
            }
        }
    }

    /// Number of entries whose key is less than `key` (or, with `inclusive`,
    /// less than or equal to it).
    pub(crate) fn rank<BK>(&self, key: &BK, inclusive: bool) -> usize
    where
        K: Borrow<BK>,
        BK: Ord + ?Sized,
    {
        let mut node = self;
        let mut before = 0;
        loop {
            match node {
                Node::Leaf(e) => {
                    return before
                        + e.partition_point(|x| match x.0.borrow().cmp(key) {
                            Ordering::Less => true,
                            Ordering::Equal => inclusive,
                            Ordering::Greater => false,
                        });
                }
                Node::Branch(b) => {
                    let i = route(&b.keys, key);
                    before += b.children[..i].iter().map(|c| c.len).sum::<usize>();
                    node = &b.children[i].node;
                }
            }
        }
    }

    /// The entry at position `index` in ascending order.
    pub(crate) fn nth(&self, mut index: usize) -> Option<&(K, V)> {
        let mut node = self;
        loop {
            match node {
                Node::Leaf(e) => return e.get(index),
                Node::Branch(b) => {
                    let (i, rest) = locate(&b.children, index)?;
                    index = rest;
                    node = &b.children[i].node;
                }
            }
        }
    }
}

/// The child holding position `index` and the position inside it.
#[inline]
pub(crate) fn locate<K, V, P: SharedPointerKind>(
    children: &[Child<K, V, P>],
    mut index: usize,
) -> Option<(usize, usize)> {
    for (i, c) in children.iter().enumerate() {
        if index < c.len {
            return Some((i, index));
        }
        index -= c.len;
    }
    None
}
