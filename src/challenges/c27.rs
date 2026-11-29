//! Given an integer array nums and an integer val, remove all occurrences of val in nums in-place. The order of the elements may be changed. Then return the number of elements in nums which are not equal to val.
//!
//! Consider the number of elements in nums which are not equal to val be k, to get accepted, you need to do the following things:
//!
//! Change the array nums such that the first k elements of nums contain the elements which are not equal to val. The remaining elements of nums are not important as well as the size of nums.
//! Return k.
//! Custom Judge:
//!
//! The judge will test your solution with the following code:
//!
//! int[] nums = [...]; // Input array
//! int val = ...; // Value to remove
//! int[] expectedNums = [...]; // The expected answer with correct length.
//!                             // It is sorted with no values equaling val.
//!
//! int k = removeElement(nums, val); // Calls your implementation
//!
//! assert k == expectedNums.length;
//! sort(nums, 0, k); // Sort the first k elements of nums
//! for (int i = 0; i < actualLength; i++) {
//!     assert nums[i] == expectedNums[i];
//! }
//! If all assertions pass, then your solution will be accepted.
//!
//! Constraints:
//!
//! 0 <= nums.length <= 100
//! 0 <= nums[i] <= 50
//! 0 <= val <= 100

use super::Solution;

impl Solution {
    pub fn remove_element(nums: &mut Vec<i32>, val: i32) -> i32 {
        let nums_len = nums.len();
        let mut count = 0;
        if nums.is_empty() {
            return count;
        }
        let mut free_slot = 0;
        for i in 0..nums_len {
            let it = nums[i];
            if it != val {
                count += 1;
                nums[free_slot] = it;
                free_slot += 1;
            }
        }

        count
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test27() {
        let mut nums: Vec<i32> = vec![3, 2, 2, 3];
        let val: i32 = 3;
        let exp_out = 2;
        let out = Solution::remove_element(&mut nums, val);
        assert_eq!(out, exp_out);
        let exp_slice = vec![2, 2];
        let slice: Vec<i32> = nums.into_iter().take(out as usize).collect();
        assert_eq!(slice, exp_slice);

        let mut nums: Vec<i32> = vec![0, 1, 2, 2, 3, 0, 4, 2];
        let val: i32 = 2;
        let exp_out = 5;
        let out = Solution::remove_element(&mut nums, val);
        assert_eq!(out, exp_out);
        let exp_slice = vec![0, 1, 3, 0, 4];
        let slice: Vec<i32> = nums.into_iter().take(out as usize).collect();
        assert_eq!(slice, exp_slice);
    }
}
