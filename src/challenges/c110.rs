//! Given a binary tree, determine if it is height-balanced.
//!
//!  
//!
//! Example 1:
//!
//!
//! Input: root = [3,9,20,null,null,15,7]
//! Output: true
//! Example 2:
//!
//!
//! Input: root = [1,2,2,3,3,null,null,4,4]
//! Output: false
//! Example 3:
//!
//! Input: root = []
//! Output: true
//!  
//!
//! Constraints:
//!
//! The number of nodes in the tree is in the range [0, 5000].
//! -104 <= Node.val <= 104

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
    // we compute the lngest path for each node, but as we move backward in the computation
    // we also check whether the tree is balanced (`Some`) or not (`None`), and we stop early
    pub fn is_balanced_bottom_up(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        fn longest_path_from_if_children_balanced(
            root: &Option<Rc<RefCell<TreeNode>>>,
        ) -> Option<i32> {
            let Some(r) = root else {
                return Some(0);
            };
            let left = longest_path_from_if_children_balanced(&r.borrow().left)?; // short circuit if the subtrees on the left are not balanced
            let right = longest_path_from_if_children_balanced(&r.borrow().right)?; // short circuit if the subtrees on the right are not balanced
            // check balance
            let is_balanced = left.abs_diff(right) <= 1;
            if !is_balanced {
                return None;
            }
            let longest_path = 1 + left.max(right);
            Some(longest_path)
        }

        let maybe_longest = longest_path_from_if_children_balanced(&root);
        maybe_longest.is_some()
    }

    // top down approach: we descend from the root and check if each node is balanced
    // the problem is that we redo a lot of computations as we descend, because computing
    // the longest path for a parent already required computing the longest path for the children
    pub fn is_balanced_top_down(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        // I am going to check if, given two sibling nodes (i.e. sharing the same parent)
        // their longest path does not differ more than one
        fn longest_path_from(root: &Option<Rc<RefCell<TreeNode>>>) -> i32 {
            let Some(r) = root else {
                return 0;
            };

            let left = 1 + longest_path_from(&r.borrow().left);
            let right = 1 + longest_path_from(&r.borrow().right);
            left.max(right)
        }

        //lifo
        let mut stack = vec![root];
        while let Some(val) = stack.pop() {
            let Some(val) = val else {
                continue;
            };
            let left = &val.borrow().left;
            let len_left = longest_path_from(left);
            let right = &val.borrow().right;
            let len_right = longest_path_from(right);
            let diff = len_left.abs_diff(len_right);
            if diff > 1 {
                return false;
            }
            stack.push(left.clone());
            stack.push(right.clone());
        }

        true
    }
}
