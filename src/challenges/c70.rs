//! You are climbing a staircase. It takes n steps to reach the top.
//!
//! Each time you can either climb 1 or 2 steps. In how many distinct ways can you climb to the top?
//!
//!  
//!
//! Example 1:
//!
//! Input:
//! let n: i32 = 2;
//!
//! Output: 2
//! Explanation: There are two ways to climb to the top.
//! 1. 1 step + 1 step
//! 2. 2 steps
//!
//! Example 2:
//!
//! Input:
//! let n: i32 = 3;
//!
//! Output: 3
//! Explanation: There are three ways to climb to the top.
//! 1. 1 step + 1 step + 1 step
//! 2. 1 step + 2 steps
//! 3. 2 steps + 1 step
//!  
//!
//! Constraints:
//!
//! 1 <= n <= 45

use super::Solution;

// we always have the trivial solution, that is at least one way (all ones)
// moreover, when you climb a portion, there is an equivalent problem with n decreased by the climbed part
// we have at most 45 steps, and since we can perform only two kind of steps it opens as a bianry tree, which eventually sinks to zero, and here we need to compute all the distincts path of this DAG

impl Solution {
    pub fn climb_stairs(n: i32) -> i32 {
        // in DFS we work only on the back (or only on the front)

        let mut lifo = vec![(n, false)];

        let mut paths_to_zero = vec![i32::MAX; (n + 1) as usize]; //include also zero for convenience
        paths_to_zero[0] = 1;
        paths_to_zero[1] = 1;

        while let Some((val, finished)) = lifo.pop() {
            if paths_to_zero[val as usize] != i32::MAX {
                continue;
            }

            if finished {
                let a = paths_to_zero[(val - 1) as usize];
                let b = if val >= 2 {
                    paths_to_zero[(val - 2) as usize]
                } else {
                    0
                };

                paths_to_zero[val as usize] = a + b;
                continue;
            }

            // will wait for the children to resolve
            lifo.push((val, true));

            lifo.push((val - 1, false));
            if val >= 2 {
                lifo.push((val - 2, false));
            }
        }

        paths_to_zero.pop().unwrap_or_default()
    }

    pub fn climb_stairs_noob(n: i32) -> i32 {
        fn explorer(n: i32, step: i32) -> i32 {
            if n == step {
                return 1;
            }

            if n < step {
                return 0;
            }

            let new_n = n - step;

            let a = explorer(new_n, 1);
            let b = explorer(new_n, 2);

            a + b
        }

        let a = explorer(n, 1); // this means that we are going to explore the path having a step of 1 first
        let b = explorer(n, 2);

        a + b
    }
}
#[cfg(test)]
mod test {
    use super::Solution;

    #[test]
    fn test70() {
        let n: i32 = 2;
        let out = Solution::climb_stairs(n);
        assert_eq!(out, 2);

        let n: i32 = 3;
        let out = Solution::climb_stairs(n);
        assert_eq!(out, 3);
    }
}
