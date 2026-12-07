//! Given the roots of two binary trees p and q, write a function to check if they are the same or not.
//!
//! Two binary trees are considered the same if they are structurally identical, and the nodes have the same value.
//!
//!  
//!
//! Example 1:
//!
//!
//! Input: p = [1,2,3], q = [1,2,3]
//! Output: true
//! Example 2:
//!
//!
//! Input: p = [1,2], q = [1,null,2]
//! Output: false
//! Example 3:
//!
//!
//! Input: p = [1,2,1], q = [1,1,2]
//! Output: false
//!  
//!
//! Constraints:
//!
//! The number of nodes in both trees is in the range [0, 100].
//! -104 <= Node.val <= 104

// Definition for a binary tree node.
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
    pub fn is_same_tree(
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> bool {
        // we can consider performing an inorder traversal and compare each node (left -> center -> right)

        let (p, q) = match (p, q) {
            (Some(p), Some(q)) => (p, q),
            (None, None) => return true,
            _ => return false,
        };

        // left
        let maybe_left_p = p.borrow().left.clone();
        let maybe_left_q = q.borrow().left.clone();
        let out_left = Solution::is_same_tree(maybe_left_p, maybe_left_q);

        // center
        let out_center = p.borrow().val == q.borrow().val;

        // right
        let maybe_right_p = p.borrow().right.clone();
        let maybe_right_q = q.borrow().right.clone();
        let out_right = Solution::is_same_tree(maybe_right_p, maybe_right_q);

        out_left && out_center && out_right
    }
}
