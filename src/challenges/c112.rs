//! Given the root of a binary tree and an integer targetSum, return true if the tree has a root-to-leaf path such that adding up all the values along the path equals targetSum.
//!
//! A leaf is a node with no children.
//!
//!  
//!
//! Example 1:
//!
//!
//! Input: root = [5,4,8,11,null,13,4,7,2,null,null,null,1], targetSum = 22
//! Output: true
//! Explanation: The root-to-leaf path with the target sum is shown.
//! Example 2:
//!
//!
//! Input: root = [1,2,3], targetSum = 5
//! Output: false
//! Explanation: There are two root-to-leaf paths in the tree:
//! (1 --> 2): The sum is 3.
//! (1 --> 3): The sum is 4.
//! There is no root-to-leaf path with sum = 5.
//! Example 3:
//!
//! Input: root = [], targetSum = 0
//! Output: false
//! Explanation: Since the tree is empty, there are no root-to-leaf paths.
//!  
//!
//! Constraints:
//!
//! The number of nodes in the tree is in the range [0, 5000].
//! -1000 <= Node.val <= 1000
//! -1000 <= targetSum <= 1000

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

use crate::Solution;
use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn has_path_sum(root: Option<Rc<RefCell<TreeNode>>>, mut target_sum: i32) -> bool {
        // we can use a dfs decreasing the target sum until it scroes zero exactly
        let Some(root) = root else {
            return false;
        };
        let root = root.borrow();
        let val = root.val;
        target_sum -= val;
        let maybe_left = root.left.clone();
        let maybe_right = root.right.clone();
        let is_leaf = maybe_left.is_none() && maybe_right.is_none();
        if is_leaf {
            return target_sum == 0;
        }

        let search_left = || Solution::has_path_sum(maybe_left, target_sum);
        let search_right = || Solution::has_path_sum(maybe_right, target_sum);

        search_left() || search_right()
    }
}
