//! Given the root of a binary tree, check whether it is a mirror of itself (i.e., symmetric around its center).
//!
//!  
//!
//! Example 1:
//!
//!
//! Input: root = [1,2,2,3,4,4,3]
//! Output: true
//! Example 2:
//!
//!
//! Input: root = [1,2,2,null,3,null,3]
//! Output: false
//!  
//!
//! Constraints:
//!
//! The number of nodes in the tree is in the range [1, 1000].
//! -100 <= Node.val <= 100
//!  
//!
//! Follow up: Could you solve it both recursively and iteratively?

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
    pub fn is_symmetric(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        // a tree is symmetric if, what we see as left on one side is right on the other side
        let Some(root) = root else {
            return true;
        };

        fn compare(a: &Option<Rc<RefCell<TreeNode>>>, b: &Option<Rc<RefCell<TreeNode>>>) -> bool {
            let (left, right) = match (a, b) {
                (Some(l), Some(r)) => (l, r),
                (None, None) => return true,
                _ => return false,
            };

            let is_eq = left.borrow().val == right.borrow().val;

            // lazy construction to short circuit
            let is_eq_a_b = || compare(&left.borrow().left, &right.borrow().right);
            let is_eq_b_a = || compare(&left.borrow().right, &right.borrow().left);
            is_eq && is_eq_a_b() && is_eq_b_a()
        }

        let maybe_left = &root.borrow().left;
        let maybe_right = &root.borrow().right;

        compare(maybe_left, maybe_right)
    }
}
