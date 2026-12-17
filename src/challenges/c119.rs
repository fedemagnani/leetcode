//! Given an integer rowIndex, return the rowIndexth (0-indexed) row of the Pascal's triangle.
//!
//! In Pascal's triangle, each number is the sum of the two numbers directly above it as shown:
//!
//!
//!  
//!
//! Example 1:
//!
//! Input: rowIndex = 3
//! Output: [1,3,3,1]
//! Example 2:
//!
//! Input: rowIndex = 0
//! Output: [1]
//! Example 3:
//!
//! Input: rowIndex = 1
//! Output: [1,1]
//!  
//!
//! Constraints:
//!
//! 0 <= rowIndex <= 33

use std::iter;

use super::Solution;

impl Solution {
    pub fn get_row(row_index: i32) -> Vec<i32> {
        // notice that (x+1)! = x!*(x+1)
        // notice that (x-1)! = x!/x

        // this means that (k+1)! = k!*(k+1)
        // this means that (n-(k+1))! = (n-k-1)! = (n-k)!/(n-k)

        // call f(k) = n!/[k! * (n-k)!]
        // then f(k + 1) = n!/[(k+1)! * (n-(k+1))!] = n!/[k!*(k+1) * (n-k)!/(n-k)] = n!/[k! * (n-k)! * (k+1)/(n-k)] = f(k) * (n-k)/(k+1)
        // since f(0) = 1, then we can write it as a single pass

        type Inflated = u64;

        let n = row_index as Inflated;

        let dynamics = |prev: &mut Inflated, k: Inflated| {
            *prev *= n - k;
            *prev /= k + 1
        };

        let fin = (0..n).scan(1, |state, k| {
            dynamics(state, k);
            Some(*state as i32)
        });

        // chain from f(0)
        iter::once(1).chain(fin).collect()
    }

    pub fn get_row_naive(row_index: i32) -> Vec<i32> {
        // Each row of the pascal triangle defines a set of binomial coefficients (n,k) where the row index defines the total number of elements and k denotes the subset dimension
        // Recall that the binomial coefficient is `n!/[k!(n-k)!]`. Notice also that k>=0 and k<=n, so when computing n! we could store the intermediate factorials and access them later
        // To compute the factorial, is enough looking at the last factorial computed and multiply the new element
        let n = row_index;
        let mut out = Vec::with_capacity((n + 1) as usize); // just because row index can start from zero
        out.push(1);
        if n == 0 {
            return out;
        }
        if n == 1 {
            out.push(1);
            return out;
        }

        let fact = |tot| {
            if tot == 0 {
                return 1;
            }
            if tot <= 2 {
                return tot;
            }
            (2..=tot).product::<u128>()
        };

        let n_fact = fact(n as u128);

        for k in 1..=n {
            let k_fact = fact(k as u128);
            let n_minus_k_fact = fact((n - k) as u128);
            let val = n_fact / (k_fact * n_minus_k_fact);
            out.push(val as i32);
        }

        out
    }
}
#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test119() {
        let row_index = 3;
        let out = Solution::get_row(row_index);
        assert_eq!(out, [1, 3, 3, 1]);

        let row_index = 13;
        let out = Solution::get_row(row_index);
        assert_eq!(
            out,
            [
                1, 13, 78, 286, 715, 1287, 1716, 1716, 1287, 715, 286, 78, 13, 1
            ]
        );

        let row_index = 30;
        let out = Solution::get_row(row_index);
        assert_eq!(
            out,
            [
                1, 30, 435, 4060, 27405, 142506, 593775, 2035800, 5852925, 14307150, 30045015,
                54627300, 86493225, 119759850, 145422675, 155117520, 145422675, 119759850,
                86493225, 54627300, 30045015, 14307150, 5852925, 2035800, 593775, 142506, 27405,
                4060, 435, 30, 1
            ]
        )
    }
}
