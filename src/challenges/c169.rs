//! Given an array nums of size n, return the majority element.
//!
//! The majority element is the element that appears more than ⌊n / 2⌋ times. You may assume that the majority element always exists in the array.
//!
//!  
//!
//! Example 1:
//!
//! Input: nums = [3,2,3]
//! Output: 3
//! Example 2:
//!
//! Input: nums = [2,2,1,1,1,2,2]
//! Output: 2
//!  
//!
//! Constraints:
//!
//! n == nums.length
//! 1 <= n <= 5 * 104
//! -109 <= nums[i] <= 109
//! The input is generated such that a majority element will exist in the array.
//!  
//!
//! Follow-up: Could you solve the problem in linear time and in O(1) space?

use super::*;

use std::collections::HashMap;

impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        let mut out = 0;
        let mut count = 0;
        for v in nums {
            if count == 0 {
                out = v;
            }
            if out == v {
                count += 1;
            } else {
                count -= 1;
            }
        }
        out
    }

    pub fn majority_element_sort(mut nums: Vec<i32>) -> i32 {
        nums.sort();
        let n = nums.len();
        nums[n / 2]
    }

    pub fn majority_element_noob(nums: Vec<i32>) -> i32 {
        let mut out = i32::MAX;
        let mut out_count = i32::MIN;

        let mut maps: HashMap<i32, i32> = HashMap::with_capacity(nums.len());

        for val in nums {
            let entry = maps.get_mut(&val);
            let Some(entry) = entry else {
                maps.insert(val, 1);
                if 1 > out_count {
                    out = val;
                    out_count = 1;
                }

                continue;
            };
            *entry += 1;
            if *entry > out_count {
                out_count = *entry;
                out = val;
            }
        }
        out
    }
}
