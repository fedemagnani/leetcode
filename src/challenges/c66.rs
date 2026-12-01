//! You are given a large integer represented as an integer array digits, where each digits[i] is the ith digit of the integer. The digits are ordered from most significant to least significant in left-to-right order. The large integer does not contain any leading 0's.
//!
//! Increment the large integer by one and return the resulting array of digits.
//!
//!  
//!
//! Example 1:
//!
//! Input:
//! let digits: Vec<i32> = vec![1, 2, 3];
//!
//!
//! Output: [1,2,4]
//!
//! Explanation:
//!
//! The array represents the integer 123. Incrementing by one gives 123 + 1 = 124. The last digit is less than 9, so only it changes.
//!
//! Example 2:
//!
//! Input:
//! let digits: Vec<i32> = vec![4, 3, 2, 1];
//!
//!
//! Output: [4,3,2,2]
//!
//! Explanation:
//!
//! The array represents the integer 4321. Incrementing by one gives 4321 + 1 = 4322. The leading digits are untouched.
//!
//! Example 3:
//!
//! Input:
//! let digits: Vec<i32> = vec![9, 9, 9, 9];
//!
//!
//! Output: [1,0,0,0,0]
//!
//! Explanation:
//!
//! The array represents the integer 9999. Incrementing by one gives 9999 + 1 = 10000. Every 9 becomes 0 and carries one to the left, and the final carry adds a new leading 1, so the result is one digit longer.
//!
//! Example 4:
//!
//! Input:
//! let digits: Vec<i32> = vec![9];
//!
//!
//! Output: [1,0]
//!
//! Explanation:
//!
//! ​​​​​​​The array represents the integer 9. Incrementing by one gives 9 + 1 = 10. This is the smallest case where the result is longer than the input.
//!
//!  
//!
//! Constraints:
//!
//! 1 <= digits.length <= 100
//! 0 <= digits[i] <= 9
//! digits does not contain any leading 0's.

use super::*;

use std::collections::VecDeque;

impl Solution {
    pub fn plus_one(digits: Vec<i32>) -> Vec<i32> {
        // we can easily identify if the number is going to affect the neighbor if x % 10 == 0
        // however, we risk that we need to bring a new value in the list
        let mut out = VecDeque::with_capacity(digits.len());
        let mut should_add = 1;
        for mut d in digits.into_iter().rev() {
            d += should_add;
            let non_zero = d > 0;
            d %= 10;
            if d == 0 && non_zero {
                should_add = 1
            } else {
                should_add = 0
            }
            out.push_front(d);
        }
        if should_add == 1 {
            out.push_front(1);
        }
        out.into()
    }
}

#[cfg(test)]
mod test {

    use super::*;
    #[test]
    fn test66() {
        let digits: Vec<i32> = vec![1, 2, 3];
        let out = Solution::plus_one(digits);
        assert_eq!(out, vec![1, 2, 4]);

        let digits: Vec<i32> = vec![4, 3, 2, 1];
        let out = Solution::plus_one(digits);
        assert_eq!(out, vec![4, 3, 2, 2]);

        let digits: Vec<i32> = vec![9, 9, 9, 9];
        let out = Solution::plus_one(digits);
        assert_eq!(out, vec![1, 0, 0, 0, 0]);

        let digits: Vec<i32> = vec![9];
        let out = Solution::plus_one(digits);
        assert_eq!(out, vec![1, 0]);

        let digits: Vec<i32> = vec![1, 0, 0, 0, 0];
        let out = Solution::plus_one(digits);
        assert_eq!(out, vec![1, 0, 0, 0, 1]);
    }
}
