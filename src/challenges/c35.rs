//! Given a sorted array of distinct integers and a target value, return the index if the target is found. If not, return the index where it would be if it were inserted in order.
//!
//! You must write an algorithm with O(log n) runtime complexity.
//!
//! Example 1:
//!
//! Input:
//! let nums: Vec<i32> = vec![1, 3, 5, 6];
//! let target: i32 = 5;
//!
//! Output: 2
//! Example 2:
//!
//! Input:
//! let nums: Vec<i32> = vec![1, 3, 5, 6];
//! let target: i32 = 2;
//!
//! Output: 1
//! Example 3:
//!
//! Input:
//! let nums: Vec<i32> = vec![1, 3, 5, 6];
//! let target: i32 = 7;
//!
//! Output: 4
//!  
//!
//! Constraints:
//!
//! 1 <= nums.length <= 104
//! -104 <= nums[i] <= 104
//! nums contains distinct values sorted in ascending order.
//! -104 <= target <= 104

use super::Solution;

impl Solution {
    pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
        // the task is implicitly asking to re-implement binary search.

        let mut lo = 0;
        if nums.is_empty() || nums[lo] == target {
            return lo as i32;
        }

        let mut hi = nums.len();
        if let Some(last) = nums.last()
            && last == &target
        {
            return (hi - 1) as i32;
        }

        while lo < hi {
            let mid = (lo + hi) / 2;

            let x = nums[mid];
            if x == target {
                return mid as i32;
            }
            if x < target {
                lo = mid + 1;
                continue;
            }
            if x > target {
                hi = mid;
            }
        }
        lo as i32
    }
}

#[cfg(test)]
mod test {
    use super::Solution;

    #[test]
    fn test35() {
        let nums: Vec<i32> = vec![1, 3, 5, 6];
        let target: i32 = 5;
        let out = Solution::search_insert(nums, target);
        let exp = 2;
        assert_eq!(out, exp);

        let nums: Vec<i32> = vec![1, 3, 5, 6];
        let target: i32 = 2;
        let out = Solution::search_insert(nums, target);
        let exp = 1;
        assert_eq!(out, exp);

        let nums: Vec<i32> = vec![1, 3, 5, 6];
        let target: i32 = 7;
        let out = Solution::search_insert(nums, target);
        let exp = 4;
        assert_eq!(out, exp);
    }
}
