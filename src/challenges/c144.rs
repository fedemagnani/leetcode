//! Given the root of a binary tree, return the preorder traversal of its nodes' values.
//!
//!  
//!
//! Example 1:
//!
//! Input: root = [1,null,2,3]
//!
//! Output: [1,2,3]
//!
//! Explanation:
//!
//!
//!
//! Example 2:
//!
//! Input: root = [1,2,3,4,5,null,8,null,null,6,7,9]
//!
//! Output: [1,2,4,5,6,7,3,8,9]
//!
//! Explanation:
//!
//!
//!
//! Example 3:
//!
//! Input: root = []
//!
//! Output: []
//!
//! Example 4:
//!
//! Input: root = [1]
//!
//! Output: [1]
//!
//!  
//!
//! Constraints:
//!
//! The number of nodes in the tree is in the range [0, 100].
//! -100 <= Node.val <= 100
//!  
//!
//! Follow up: Recursive solution is trivial, could you do it iteratively?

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
use std::rc::Rc;
impl Solution {
    pub fn preorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let mut out = vec![];
        let Some(root) = root else {
            return out;
        };

        //let's try with a DFS, pushing the right element first, so that the left element is always popped first from the stack (fifo)
        let mut stack = vec![root];

        while let Some(node) = stack.pop() {
            let val = node.borrow().val;
            out.push(val);
            if let Some(right) = node.borrow().right.clone() {
                stack.push(right);
            }
            if let Some(left) = node.borrow().left.clone() {
                stack.push(left);
            }
        }

        out
    }
    pub fn preorder_traversal_recursive(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        fn explore(root: Option<Rc<RefCell<TreeNode>>>, out: &mut Vec<i32>) {
            let Some(root) = root else {
                return;
            };
            // pre-order visit
            let val = root.borrow().val;
            out.push(val);
            let maybe_left = root.borrow().left.clone();
            explore(maybe_left, out);
            // in-order visit
            // let val = root.borrow().val;
            // out.push(val);
            let maybe_right = root.borrow().right.clone();
            explore(maybe_right, out);
        }

        let mut out = vec![];
        explore(root, &mut out);
        out
    }
}
