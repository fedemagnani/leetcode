//! Given the root of a binary tree, return its maximum depth.
//!
//! A binary tree's maximum depth is the number of nodes along the longest path from the root node down to the farthest leaf node.
//!
//!  
//!
//! Example 1:
//!
//!
//! Input: root = [3,9,20,null,null,15,7]
//! Output: 3
//! Example 2:
//!
//! Input: root = [1,null,2]
//! Output: 2
//!  
//!
//! Constraints:
//!
//! The number of nodes in the tree is in the range [0, 104].
//! -100 <= Node.val <= 100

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

use super::*;

use std::cell::RefCell;
use std::rc::Rc;
impl Solution {
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn preorder_explore(root: &Option<Rc<RefCell<TreeNode>>>, mut depth: i32, max: &mut i32) {
            let Some(root) = root else {
                return;
            };

            depth += 1;
            *max = (*max).max(depth);

            let left = &root.borrow().left;

            preorder_explore(left, depth, max);

            let right = &root.borrow().right;

            preorder_explore(right, depth, max);
        }

        let mut out = 0;

        preorder_explore(&root, 0, &mut out);

        out
    }

    pub fn max_depth_bottom_up(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        // the first call which will resolve is the descendant of the last nodes
        let Some(root) = root else {
            return 0;
        };

        let root = root.borrow();
        let left = root.left.clone();
        let right = root.right.clone();

        let from_left = Self::max_depth_bottom_up(left);
        let from_right = Self::max_depth_bottom_up(right);

        1 + from_left.max(from_right)
    }
}
