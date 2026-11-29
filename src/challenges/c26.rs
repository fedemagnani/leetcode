//! You are given an integer array nums sorted in non-decreasing order. Let k be the number of distinct elements in nums.
//!
//! Your task is to:
//!     - Modify nums in-place so that its first k elements contain each distinct value exactly once, in sorted order.
//!     - Return k.
//! Only the first k elements of nums are checked. The remaining elements can have any value, and you do not need to change the length of the array.
//!
//! Custom Judge:
//!
//! The judge will test your solution with the following code:
//!
//! int[] nums = [...]; // Input array
//! int[] expectedNums = [...]; // The expected answer with correct length
//! int k = removeDuplicates(nums); // Calls your implementation
//! assert k == expectedNums.length;
//! for (int i = 0; i < k; i++) {
//!     assert nums[i] == expectedNums[i];
//! }
//!
//! If all assertions pass, then your solution will be accepted.
//!
//! Constraints:

//! 1 <= nums.length <= 3 * 104
//! -100 <= nums[i] <= 100
//! nums is sorted in non-decreasing order.

use super::*;

impl Solution {
    pub fn remove_duplicates(nums: &mut [i32]) -> i32 {
        let mut write_idx = 1;
        for read_idx in 1..nums.len() {
            if nums[read_idx] == nums[write_idx - 1] {
                continue;
            }
            nums[write_idx] = nums[read_idx];
            write_idx += 1;
        }
        write_idx as i32
    }

    pub fn remove_duplicates_noob(nums: &mut Vec<i32>) -> i32 {
        let mut out = Vec::new();
        let mut last_seen = None;
        for n in nums.iter() {
            let n = *n;
            let Some(last) = last_seen else {
                last_seen = Some(n);
                out.push(n);
                continue;
            };
            if n == last {
                continue;
            }
            last_seen = Some(n);
            out.push(n);
        }
        let k = out.len();
        *nums = out;
        k as i32
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test26() {
        let mut nums = vec![1, 1, 2];
        let out = Solution::remove_duplicates(&mut nums); //[1,2,_]

        assert_eq!(out, 2);
        let subslice: Vec<i32> = nums.into_iter().take(out as usize).collect();
        let exp = vec![1, 2];
        assert_eq!(subslice, exp);

        let mut nums = vec![0, 0, 1, 1, 1, 2, 2, 3, 3, 4];
        let out = Solution::remove_duplicates(&mut nums); //[0,1,2,3,4,_,_,_,_,_]
        assert_eq!(out, 5);
        let subslice: Vec<i32> = nums.into_iter().take(out as usize).collect();
        let exp = vec![0, 1, 2, 3, 4];
        assert_eq!(subslice, exp);

        let mut nums = vec![1];
        let out = Solution::remove_duplicates(&mut nums); //[0,1,2,3,4,_,_,_,_,_]
        assert_eq!(out, 1);
        let subslice: Vec<i32> = nums.into_iter().take(out as usize).collect();
        let exp = vec![1];
        assert_eq!(subslice, exp);
    }
}
