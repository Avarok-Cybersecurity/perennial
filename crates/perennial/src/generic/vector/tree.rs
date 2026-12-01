//! The RRB tree between the head and tail buffers: lookup and the back end.

use alloc::vec::Vec;

use super::node::{capacity, wrap_path, Branch, Node, NodePtr, B};
use crate::shared_ptr::SharedPointerKind;

/// A possibly empty tree with its height (a leaf root has height 0) and length.
pub(crate) struct Tree<A, P: SharedPointerKind> {
    pub(crate) root: Option<NodePtr<A, P>>,
    pub(crate) height: usize,
    pub(crate) len: usize,
}

impl<A, P: SharedPointerKind> Default for Tree<A, P> {
    fn default() -> Self {
        Tree {
            root: None,
            height: 0,
            len: 0,
        }
    }
}

impl<A, P: SharedPointerKind> Clone for Tree<A, P> {
    fn clone(&self) -> Self {
        Tree {
            root: self.root.clone(),
            height: self.height,
            len: self.len,
        }
    }
}

impl<A, P: SharedPointerKind> Tree<A, P> {
    /// A tree rooted at `root` (at `height`), with single-child roots collapsed.
    pub(crate) fn from_root(root: Option<NodePtr<A, P>>, height: usize) -> Self {
        let len = root.as_ref().map_or(0, |r| r.len());
        let mut t = Tree { root, height, len };
        t.collapse();
        t
    }

    /// Drops single-child branch roots and an empty root.
    pub(crate) fn collapse(&mut self) {
        if self.len == 0 {
            self.root = None;
            self.height = 0;
            return;
        }
        while self.height > 0 {
            let only = match self.root.as_deref() {
                Some(Node::Branch(b)) if b.kids.len() == 1 => b.kids[0].clone(),
                _ => break,
            };
            self.root = Some(only);
            self.height -= 1;
        }
    }

    /// The element at `index` (< len).
    #[inline]
    pub(crate) fn get(&self, mut index: usize) -> &A {
        let mut node = self
            .root
            .as_ref()
            .expect("vector tree: lookup in an empty tree");
        let mut h = self.height;
        loop {
            match &**node {
                Node::Leaf(v) => return &v[index],
                Node::Branch(b) => {
                    let (j, sub) = b.locate(index, h);
                    node = &b.kids[j];
                    index = sub;
                    h -= 1;
                }
            }
        }
    }

    /// The leaf holding `index` (< len), with the tree index of its first element.
    pub(crate) fn leaf_at(&self, mut index: usize) -> (usize, &[A]) {
        let mut node = self
            .root
            .as_ref()
            .expect("vector tree: lookup in an empty tree");
        let mut h = self.height;
        let mut start = 0;
        loop {
            match &**node {
                Node::Leaf(v) => return (start, v),
                Node::Branch(b) => {
                    let (j, sub) = b.locate(index, h);
                    start += index - sub;
                    node = &b.kids[j];
                    index = sub;
                    h -= 1;
                }
            }
        }
    }

    /// The leaf holding `index` (< len), unshared on the way down.
    pub(crate) fn leaf_mut_at(&mut self, mut index: usize) -> (usize, &mut Vec<A>)
    where
        A: Clone,
    {
        let mut node = self
            .root
            .as_mut()
            .expect("vector tree: lookup in an empty tree");
        let mut h = self.height;
        let mut start = 0;
        loop {
            match P::make_mut(node) {
                Node::Leaf(v) => return (start, v),
                Node::Branch(b) => {
                    let (j, sub) = b.locate(index, h);
                    start += index - sub;
                    node = &mut b.kids[j];
                    index = sub;
                    h -= 1;
                }
            }
        }
    }

    /// Appends a non-empty leaf after the last element.
    pub(crate) fn push_leaf_back(&mut self, leaf: NodePtr<A, P>)
    where
        A: Clone,
    {
        let n = leaf.len();
        let Some(root) = self.root.as_mut() else {
            *self = Tree::from_root(Some(leaf), 0);
            return;
        };
        let overflow = if self.height == 0 {
            Some(leaf)
        } else {
            push_back_into::<A, P>(root, self.height, leaf).err()
        };
        if let Some(leaf) = overflow {
            let old = self.root.take().expect("vector tree: root vanished");
            let mut kids = Vec::with_capacity(B);
            kids.push(old);
            kids.push(wrap_path::<A, P>(leaf, 0, self.height));
            self.height += 1;
            let root = Branch::from_kids(kids, self.height);
            self.root = Some(P::new(Node::Branch(root)));
        }
        self.len += n;
    }

    /// Removes and returns the last leaf.
    pub(crate) fn pop_leaf_back(&mut self) -> Option<NodePtr<A, P>>
    where
        A: Clone,
    {
        let root = self.root.as_mut()?;
        let leaf = if self.height == 0 {
            self.root.take().expect("vector tree: root vanished")
        } else {
            pop_back_from::<A, P>(root, self.height)
        };
        self.len -= leaf.len();
        self.collapse();
        Some(leaf)
    }

    /// Length of the last leaf (0 for an empty tree).
    pub(crate) fn last_leaf_len(&self) -> usize {
        let mut node = match &self.root {
            Some(r) => r,
            None => return 0,
        };
        loop {
            match &**node {
                Node::Leaf(v) => return v.len(),
                Node::Branch(b) => node = b.kids.last().expect("vector tree: empty branch"),
            }
        }
    }
}

/// True when the subtree is strict and holds a full subtree's worth of elements.
fn is_full<A, P: SharedPointerKind>(node: &Node<A, P>, height: usize) -> bool {
    node.len() == capacity(height)
}

fn push_back_into<A: Clone, P: SharedPointerKind>(
    node: &mut NodePtr<A, P>,
    height: usize,
    mut leaf: NodePtr<A, P>,
) -> Result<(), NodePtr<A, P>> {
    if is_full(node, height) {
        return Err(leaf);
    }
    let b = P::make_mut(node).branch_mut();
    if height > 1 {
        let last = b.kids.last_mut().expect("vector tree: empty branch");
        let n = leaf.len();
        match push_back_into::<A, P>(last, height - 1, leaf) {
            Ok(()) => {
                b.grow_last(n);
                return Ok(());
            }
            Err(l) => leaf = l,
        }
    }
    if b.kids.len() < B {
        b.push_kid(wrap_path::<A, P>(leaf, 0, height - 1), height);
        Ok(())
    } else {
        Err(leaf)
    }
}

fn pop_back_from<A: Clone, P: SharedPointerKind>(
    node: &mut NodePtr<A, P>,
    height: usize,
) -> NodePtr<A, P> {
    let b = P::make_mut(node).branch_mut();
    if height == 1 {
        return b.pop_kid().expect("vector tree: empty branch");
    }
    let last = b.kids.last_mut().expect("vector tree: empty branch");
    let leaf = pop_back_from::<A, P>(last, height - 1);
    let n = leaf.len();
    if last.len() == 0 {
        b.pop_kid();
        b.len -= n;
    } else {
        b.shrink_last(n);
    }
    leaf
}
