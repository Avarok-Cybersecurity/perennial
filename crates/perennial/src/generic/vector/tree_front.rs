//! The front end of the RRB tree: pushing and popping whole leaves before the first element.

use alloc::vec::Vec;

use super::node::{capacity, wrap_path, Branch, Node, NodePtr, B};
use super::tree::Tree;
use crate::shared_ptr::SharedPointerKind;

impl<A: Clone, P: SharedPointerKind> Tree<A, P> {
    /// Prepends a non-empty leaf before the first element.
    pub(crate) fn push_leaf_front(&mut self, leaf: NodePtr<A, P>) {
        let n = leaf.len();
        let Some(root) = self.root.as_mut() else {
            *self = Tree::from_root(Some(leaf), 0);
            return;
        };
        let overflow = if self.height == 0 {
            Some(leaf)
        } else {
            push_front_into::<A, P>(root, self.height, leaf).err()
        };
        if let Some(leaf) = overflow {
            let old = self.root.take().expect("vector tree: root vanished");
            let mut kids = Vec::with_capacity(B);
            kids.push(wrap_path::<A, P>(leaf, 0, self.height));
            kids.push(old);
            self.height += 1;
            let root = Branch::from_kids(kids, self.height);
            self.root = Some(P::new(Node::Branch(root)));
        }
        self.len += n;
    }

    /// Removes and returns the first leaf.
    pub(crate) fn pop_leaf_front(&mut self) -> Option<NodePtr<A, P>> {
        let root = self.root.as_mut()?;
        let leaf = if self.height == 0 {
            self.root.take().expect("vector tree: root vanished")
        } else {
            pop_front_from::<A, P>(root, self.height)
        };
        self.len -= leaf.len();
        self.collapse();
        Some(leaf)
    }
}

fn push_front_into<A: Clone, P: SharedPointerKind>(
    node: &mut NodePtr<A, P>,
    height: usize,
    mut leaf: NodePtr<A, P>,
) -> Result<(), NodePtr<A, P>> {
    if node.len() == capacity(height) {
        return Err(leaf);
    }
    let b = P::make_mut(node).branch_mut();
    if height > 1 {
        let first = b.kids.first_mut().expect("vector tree: empty branch");
        match push_front_into::<A, P>(first, height - 1, leaf) {
            Ok(()) => {
                b.refresh(height);
                return Ok(());
            }
            Err(l) => leaf = l,
        }
    }
    if b.kids.len() < B {
        b.kids.insert(0, wrap_path::<A, P>(leaf, 0, height - 1));
        b.refresh(height);
        Ok(())
    } else {
        Err(leaf)
    }
}

fn pop_front_from<A: Clone, P: SharedPointerKind>(
    node: &mut NodePtr<A, P>,
    height: usize,
) -> NodePtr<A, P> {
    let b = P::make_mut(node).branch_mut();
    let leaf = if height == 1 {
        b.kids.remove(0)
    } else {
        let first = b.kids.first_mut().expect("vector tree: empty branch");
        let leaf = pop_front_from::<A, P>(first, height - 1);
        if first.len() == 0 {
            b.kids.remove(0);
        }
        leaf
    };
    if b.kids.is_empty() {
        b.len = 0;
        b.sizes = None;
    } else {
        b.refresh(height);
    }
    leaf
}
