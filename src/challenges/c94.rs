//! Given the root of a binary tree, return the inorder traversal of its nodes' values.
//!
//!  
//!
//! Example 1:
//!
//! Input: root = [1,null,2,3]
//!
//! Output: [1,3,2]
//!
//! Explanation:
//!
//!
//!
//! Example 2:
//!
//! Input: root = [1,2,3,4,5,null,8,null,null,6,7,9]
//!
//! Output: [4,2,6,5,7,1,3,9,8]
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

use super::Solution;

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
use std::cell::RefCell;
use std::rc::Rc;
impl Solution {
    pub fn inorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        // in inorder travesal we explore the leftmost subtree, and we explore the subtree via left -> root -> right
        // each node indexes a sub-tree of three elements
        let mut out = vec![];

        fn inorder_explore(root: &Rc<RefCell<TreeNode>>, out: &mut Vec<i32>) {
            if let Some(l) = &root.borrow().left {
                inorder_explore(l, out);
            }
            let val = root.borrow().val;
            out.push(val);
            if let Some(r) = &root.borrow().right {
                inorder_explore(r, out);
            }
        }

        let Some(root) = root else {
            return out;
        };

        inorder_explore(&root, &mut out);

        out
    }
}
