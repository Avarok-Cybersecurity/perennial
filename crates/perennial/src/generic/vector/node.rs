//! Tree nodes of the RRB vector.
//!
//! A node is a leaf (up to [`B`] elements) or a branch (up to [`B`] children of equal height).
//! A branch is *strict* when every child but the last holds a full subtree; strict branches
//! are indexed by shifting. A branch that is not strict carries a table of cumulative child
//! sizes (Bagwell & Rompf 2011, "relaxed" nodes).

use alloc::vec::Vec;

use crate::shared_ptr::SharedPointerKind;

/// log2 of the branching factor.
pub(crate) const BITS: usize = 6;
/// Branching factor: elements per leaf and children per branch.
pub(crate) const B: usize = 1 << BITS;
/// Extra search steps the concatenation plan tolerates (Stucki et al. 2015, "E").
const EXTRA: usize = 2;
/// A child with fewer slots than this is merged into its neighbours by the plan.
pub(crate) const UNDERFULL: usize = B - EXTRA / 2;
/// The plan only redistributes when there are more than `optimal + EXTRA` children.
pub(crate) const SLACK: usize = EXTRA;

/// The pointer type of kind `P`.
pub(crate) type Ptr<T, P> = <P as SharedPointerKind>::Pointer<T>;
/// A shared pointer to a node.
pub(crate) type NodePtr<A, P> = Ptr<Node<A, P>, P>;

/// A tree node.
pub(crate) enum Node<A, P: SharedPointerKind> {
    Leaf(Vec<A>),
    Branch(Branch<A, P>),
}

/// An inner node.
pub(crate) struct Branch<A, P: SharedPointerKind> {
    /// Number of elements below this node.
    pub(crate) len: usize,
    /// Cumulative child sizes; `None` when the node is strict.
    pub(crate) sizes: Option<Vec<usize>>,
    pub(crate) kids: Vec<NodePtr<A, P>>,
}

impl<A: Clone, P: SharedPointerKind> Clone for Node<A, P> {
    fn clone(&self) -> Self {
        match self {
            Node::Leaf(v) => Node::Leaf(v.clone()),
            Node::Branch(b) => Node::Branch(b.clone()),
        }
    }
}

impl<A, P: SharedPointerKind> Clone for Branch<A, P> {
    fn clone(&self) -> Self {
        Branch {
            len: self.len,
            sizes: self.sizes.clone(),
            kids: self.kids.clone(),
        }
    }
}

/// Elements in a full subtree whose root is at `height` (a leaf is height 0).
pub(crate) fn capacity(height: usize) -> usize {
    u32::try_from(BITS * (height + 1))
        .ok()
        .and_then(|s| 1usize.checked_shl(s))
        .unwrap_or(usize::MAX)
}

/// Moves the node out of its pointer, cloning it when it is shared.
pub(crate) fn unwrap_or_clone<A: Clone, P: SharedPointerKind>(ptr: NodePtr<A, P>) -> Node<A, P> {
    P::try_unwrap(ptr).unwrap_or_else(|shared| (*shared).clone())
}

/// Wraps `node` (at height `from`) in single-child branches up to height `to`.
pub(crate) fn wrap_path<A, P: SharedPointerKind>(
    mut node: NodePtr<A, P>,
    from: usize,
    to: usize,
) -> NodePtr<A, P> {
    for h in from + 1..=to {
        let mut kids = Vec::with_capacity(B);
        kids.push(node);
        node = P::new(Node::Branch(Branch::from_kids(kids, h)));
    }
    node
}

impl<A, P: SharedPointerKind> Node<A, P> {
    /// Elements below (or in) this node.
    #[inline]
    pub(crate) fn len(&self) -> usize {
        match self {
            Node::Leaf(v) => v.len(),
            Node::Branch(b) => b.len,
        }
    }

    /// Slots used: elements of a leaf, children of a branch.
    pub(crate) fn slots(&self) -> usize {
        match self {
            Node::Leaf(v) => v.len(),
            Node::Branch(b) => b.kids.len(),
        }
    }

    /// The branch inside this node; the tree's height bookkeeping guarantees it.
    pub(crate) fn branch_mut(&mut self) -> &mut Branch<A, P> {
        match self {
            Node::Branch(b) => b,
            Node::Leaf(_) => unreachable!("vector tree: a leaf where a branch belongs"),
        }
    }

    /// Consumes the node as a branch.
    pub(crate) fn into_branch(self) -> Branch<A, P> {
        match self {
            Node::Branch(b) => b,
            Node::Leaf(_) => unreachable!("vector tree: a leaf where a branch belongs"),
        }
    }

    /// Consumes the node as a leaf.
    pub(crate) fn into_leaf(self) -> Vec<A> {
        match self {
            Node::Leaf(v) => v,
            Node::Branch(_) => unreachable!("vector tree: a branch where a leaf belongs"),
        }
    }

    /// The leaf's elements.
    #[inline]
    pub(crate) fn leaf(&self) -> &Vec<A> {
        match self {
            Node::Leaf(v) => v,
            Node::Branch(_) => unreachable!("vector tree: a branch where a leaf belongs"),
        }
    }

    /// The leaf's elements, mutably.
    #[inline]
    pub(crate) fn leaf_mut(&mut self) -> &mut Vec<A> {
        match self {
            Node::Leaf(v) => v,
            Node::Branch(_) => unreachable!("vector tree: a branch where a leaf belongs"),
        }
    }
}

impl<A, P: SharedPointerKind> Branch<A, P> {
    /// Builds a branch at `height` (≥ 1) from its children, choosing strict or relaxed.
    pub(crate) fn from_kids(kids: Vec<NodePtr<A, P>>, height: usize) -> Self {
        let mut b = Branch {
            len: 0,
            sizes: None,
            kids,
        };
        b.refresh(height);
        b
    }

    /// Recomputes `len` and the size table from the children.
    pub(crate) fn refresh(&mut self, height: usize) {
        let cap = capacity(height - 1);
        let last = self.kids.len().saturating_sub(1);
        let strict = self.kids[..last].iter().all(|k| k.len() == cap);
        if strict {
            self.sizes = None;
            self.len = self.kids.iter().map(|k| k.len()).sum();
        } else {
            let mut sizes = Vec::with_capacity(self.kids.len().max(B));
            let mut total = 0;
            for k in &self.kids {
                total += k.len();
                sizes.push(total);
            }
            self.len = total;
            self.sizes = Some(sizes);
        }
    }

    /// The child holding `index` (< len) and the index within that child.
    #[inline]
    pub(crate) fn locate(&self, index: usize, height: usize) -> (usize, usize) {
        let shift = BITS * height;
        match &self.sizes {
            None => {
                let j = index >> shift;
                (j, index - (j << shift))
            }
            Some(sizes) => {
                let mut j = u32::try_from(shift)
                    .ok()
                    .and_then(|s| index.checked_shr(s))
                    .unwrap_or(0);
                while sizes[j] <= index {
                    j += 1;
                }
                (j, index - if j == 0 { 0 } else { sizes[j - 1] })
            }
        }
    }

    /// Adds `n` elements to the last child's count.
    pub(crate) fn grow_last(&mut self, n: usize) {
        self.len += n;
        if let Some(last) = self.sizes.as_mut().and_then(|s| s.last_mut()) {
            *last += n;
        }
    }

    /// Removes `n` elements from the last child's count.
    pub(crate) fn shrink_last(&mut self, n: usize) {
        self.len -= n;
        if let Some(last) = self.sizes.as_mut().and_then(|s| s.last_mut()) {
            *last -= n;
        }
    }

    /// Appends a child, keeping the node strict when the previous last child is full.
    pub(crate) fn push_kid(&mut self, kid: NodePtr<A, P>, height: usize) {
        let n = kid.len();
        let prev_full = self
            .kids
            .last()
            .is_none_or(|k| k.len() == capacity(height - 1));
        self.kids.push(kid);
        if self.sizes.is_none() && !prev_full {
            self.refresh(height);
            return;
        }
        self.len += n;
        if let Some(s) = &mut self.sizes {
            s.push(self.len);
        }
    }

    /// Removes the last child.
    pub(crate) fn pop_kid(&mut self) -> Option<NodePtr<A, P>> {
        let kid = self.kids.pop()?;
        self.len -= kid.len();
        if let Some(s) = &mut self.sizes {
            s.pop();
        }
        Some(kid)
    }
}
