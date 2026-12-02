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
        if x == 0 || x == 1 {
            return x;
        }

        // the goal is to find `r` such that f(r) = r^2 - x ==0.
        // this could be interpreted as the first order condition of the minimization of 1/3 * r^3 - rx
        // so we can apply a solver to minimize this function

        // we can pick the newton method, where the updater rule is r_{t+1} = r - f'/f''
        // where f' = r^2 -x and f'' = 2r
        // this means that the next iterate is r_{t+1} = r - (r^2 -x)/2r = [2r^2 - r^2 + x]/2r = (r^2 + x)/2r = r/2 + x/2r = (r+[x/r])/2

        let x = x as u64;
        let mut r = x;
        loop {
            // we peek the next iterate, to see if we are overshooting
            let next = (r + (x / r)) / 2;

            // in the path, the next iterate should always be decreasing from the starting point, so if it is non-decreasing it means that we reached the floor
            if next >= r {
                return r as i32;
            }
            r = next
        }
    }

    pub fn my_sqrt_binary_search(x: i32) -> i32 {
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
