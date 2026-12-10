//! Given an integer array nums where the elements are sorted in ascending order, convert it to a height-balanced binary search tree.
//!
//!  
//!
//! Example 1:
//!
//!
//! Input: nums = [-10,-3,0,5,9]
//! Output: [0,-3,9,-10,null,5]
//! Explanation: [0,-10,5,null,-3,null,9] is also accepted:
//!
//! Example 2:
//!
//!
//! Input: nums = [1,3]
//! Output: [3,1]
//! Explanation: [1,null,3] and [3,1] are both height-balanced BSTs.
//!  
//!
//! Constraints:
//!
//! 1 <= nums.length <= 104
//! -104 <= nums[i] <= 104
//! nums is sorted in a strictly increasing order.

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
    pub fn sorted_array_to_bst(mut nums: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        // a height-balanced binary tree is a binary tree in which the left and right child longest paths to a leaf node is at most 1
        // the values of the nodes are completely irrelevant to check if the tree is height-balanced
        // the fact that integers are sorted might hint at binary search as a potential strategy of construction for the height-balanced tree
        // when we check on the midpoint, we are effectively splitting the array in two: each slice could be considered as a stabdalone subtree, thus we could build the tree top-down

        let n = nums.len();
        if n == 0 {
            return None;
        }

        let mid = (n / 2) + 1;
        let b = nums.split_off(mid);
        let root = nums.pop()?;
        let mut root = TreeNode::new(root);
        root.left = Solution::sorted_array_to_bst(nums);
        root.right = Solution::sorted_array_to_bst(b);
        Some(Rc::new(RefCell::new(root)))
    }
}
