//! Given a non-negative integer x, return the square root of x rounded down to the nearest integer. The returned integer should be non-negative as well.
//!
//! You must not use any built-in exponent function or operator.
//!
//! For example, do not use pow(x, 0.5) in c++ or x ** 0.5 in python.
//!  
//!
//! Example 1:
//!
//! Input:
//! let x: i32 = 4;
//!
//! Output: 2
//! Explanation: The square root of 4 is 2, so we return 2.
//! Example 2:
//!
//! Input:
//! let x: i32 = 8;
//!
//! Output: 2
//! Explanation: The square root of 8 is 2.82842..., and since we round it down to the nearest integer, 2 is returned.

use super::Solution;

impl Solution {
    pub fn my_sqrt(x: i32) -> i32 {
        // we could binary search the value such that, squared, remains below the input

        if x == 0 || x == 1 {
            return x;
        }

        let mut lo = 0;
        let mut hi = x;
        while lo < hi {
            let candidate = (lo + hi) / 2;

            let other = x / candidate; //instead of c * c == x, we do c ==x/c because of overflow risk
            if candidate == other {
                return candidate;
            }
            if candidate > other {
                hi = candidate;
            }
            if candidate < other {
                lo = candidate + 1;
            }
        }

        lo - 1
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test69() {
        let x: i32 = 4;
        let out = Solution::my_sqrt(x);
        assert_eq!(out, 2);

        let x: i32 = 8;
        let out = Solution::my_sqrt(x);
        assert_eq!(out, 2);

        let x: i32 = 2147395599;
        let out = Solution::my_sqrt(x);
        assert_eq!(out, 46339);
    }
}
