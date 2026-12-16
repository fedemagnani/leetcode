//! You are given an integer numRows.
//!
//! Return the first numRows of Pascal's triangle.
//!
//! In Pascal's triangle, each number is the sum of the two numbers directly above it and the first and last number on each row must be equal to 1, as shown below:
//!
//!
//!  
//!
//! Example 1:
//!
//! Input: numRows = 5
//! Output: [[1],[1,1],[1,2,1],[1,3,3,1],[1,4,6,4,1]]
//! Example 2:
//!
//! Input: numRows = 1
//! Output: [[1]]
//!  
//!
//! Constraints:
//!
//! 1 <= numRows <= 30

use super::Solution;

impl Solution {
    pub fn generate(num_rows: i32) -> Vec<Vec<i32>> {
        let num_rows = num_rows as usize;
        let mut out = Vec::with_capacity(num_rows);
        out.push(vec![1]);
        if num_rows == 1 {
            return out;
        }
        out.push(vec![1, 1]);
        if num_rows == 2 {
            return out;
        }
        for i in 2..num_rows {
            let last = &out[i - 1];
            let mut new_row = Vec::with_capacity(i + 1);
            new_row.push(1);
            for sub in last.windows(2) {
                let new_val = sub.iter().sum();
                new_row.push(new_val);
            }
            new_row.push(1);
            out.push(new_row);
        }

        out
    }
}
