//! Given the root of a binary tree, return the postorder traversal of its nodes' values.
//!
//!  
//!
//! Example 1:
//!
//! Input: root = [1,null,2,3]
//!
//! Output: [3,2,1]
//!
//! Explanation:
//!
//!
//!
//! Example 2:
//!
//! Input: root = [1,2,3,4,5,null,8,null,null,6,7,9]
//!
//! Output: [4,6,7,5,2,9,8,3,1]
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
//! The number of the nodes in the tree is in the range [0, 100].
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
    pub fn postorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        // we run a DFS pushing first the right element, so that the left element is always popped first from the stack

        let mut out = vec![];
        let Some(root) = root else {
            return out;
        };

        let mut stack = vec![(root, false)];

        // we are visiting the tree bottom-up, not top-dowm, so we set a visited flag.
        // we repush immediately the processed node so that it is going to be processed later
        while let Some((node, visited)) = stack.pop() {
            let maybe_left = node.borrow().left.clone();
            let maybe_right = node.borrow().right.clone();
            if !visited {
                stack.push((node, true))
            } else {
                let val = node.borrow().val;
                out.push(val);
                continue;
            }
            if let Some(right) = maybe_right {
                stack.push((right, false));
            }
            if let Some(left) = maybe_left {
                stack.push((left, false));
            }
        }

        out
    }

    pub fn postorder_traversal_recursive(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        fn explore(root: Option<Rc<RefCell<TreeNode>>>, out: &mut Vec<i32>) {
            let Some(root) = root else {
                return;
            };
            let maybe_left = root.borrow().left.clone();
            let maybe_right = root.borrow().right.clone();
            explore(maybe_left, out);
            explore(maybe_right, out);
            let val = root.borrow().val;
            out.push(val);
        }

        let mut out = vec![];
        explore(root, &mut out);
        out
    }
}
