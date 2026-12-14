//! Given a binary tree, find its minimum depth.
//!
//! The minimum depth is the number of nodes along the shortest path from the root node down to the nearest leaf node.
//!
//! Note: A leaf is a node with no children.
//!
//!  
//!
//! Example 1:
//!
//!
//! Input: root = [3,9,20,null,null,15,7]
//! Output: 2
//! Example 2:
//!
//! Input: root = [2,null,3,null,4,null,5,null,6]
//! Output: 5
//!  
//!
//! Constraints:
//!
//! The number of nodes in the tree is in the range [0, 105].
//! -1000 <= Node.val <= 1000

use super::*;

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
impl Solution {
    pub fn min_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        // we need to identify the first leaf, that is the node with some node parent.
        // a leaf is a node which has no children, so both left and right are none
        let Some(root) = root else {
            return 0;
        };
        // bfs
        let queue = vec![(root, 1)];
        let mut queue = VecDeque::from(queue);
        while let Some((fifo, depth)) = queue.pop_front() {
            let maybe_left = &fifo.borrow().left;
            let maybe_right = &fifo.borrow().right;

            let is_leaf = maybe_left.is_none() && maybe_right.is_none();
            if is_leaf {
                return depth;
            }

            let new_depth = depth + 1;

            if let Some(l) = maybe_left {
                queue.push_back((l.clone(), new_depth));
            }

            if let Some(r) = maybe_right {
                queue.push_back((r.clone(), new_depth));
            }
        }

        0
    }
}
