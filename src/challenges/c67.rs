//! Given two binary strings a and b, return their sum as a binary string.
//!
//!  
//!
//! Example 1:
//!
//! Input:
//! let a: String = "11".to_string();
//! let b: String = "1".to_string();
//!
//! Output: "100"
//! Example 2:
//!
//! Input:
//! let a: String = "1010".to_string();
//! let b: String = "1011".to_string();
//!
//! Output: "10101"
//!  
//!
//! Constraints:
//!
//! 1 <= a.length, b.length <= 104
//! a and b consist only of '0' or '1' characters.
//! Each string does not contain leading zeros except for the zero itself.

use super::Solution;

impl Solution {
    pub fn add_binary(a: String, b: String) -> String {
        let limbs = |s: String| -> Vec<u128> {
            let n = s.len();
            let mut limbs = vec![0u128; n.div_ceil(128)];
            let rev_chars = s.chars().rev();
            for (i, c) in rev_chars.enumerate() {
                if c == '1' {
                    limbs[i / 128] |= 1 << (i % 128)
                }
            }
            limbs
        };

        let a = limbs(a);
        let b = limbs(b);

        let n = a.len().max(b.len());

        let mut outs = Vec::with_capacity(n + 1);
        let mut carry = false;

        for i in 0..n {
            let a = a.get(i).copied().unwrap_or_default();
            let b = b.get(i).copied().unwrap_or_default();
            let (x1, c1) = a.overflowing_add(b);
            let (x2, c2) = x1.overflowing_add(carry as u128);
            outs.push(x2);
            carry = c1 || c2
        }
        if carry {
            outs.push(1);
        }

        let mut limbs = outs.iter().rev();
        let mut res = format!("{:b}", limbs.next().unwrap());
        for x in limbs {
            res.push_str(&format!("{x:0128b}"));
        }
        res
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test67() {
        let a: String = "11".to_string();
        let b: String = "1".to_string();
        let out = Solution::add_binary(a, b);
        assert_eq!(out, "100");

        let a: String = "1010".to_string();
        let b: String = "1011".to_string();
        let out = Solution::add_binary(a, b);
        assert_eq!(out, "10101");

        let a: String = "10100000100100110110010000010101111011011001101110111111111101000000101111001110001111100001101".to_string();
        let b: String = "110101001011101110001111100110001010100001101011101010000011011011001011101111001100000011011110011".to_string();
        let out = Solution::add_binary(a, b);
        assert_eq!(
            out,
            "110111101100010011000101110110100000011101000101011001000011011000001100011110011010010011000000000"
        );

        let a: String = "11111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111".to_string();
        let b: String = "1".to_string();
        let out = Solution::add_binary(a, b);
        assert_eq!(
            out,
            "100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"
        );
    }
}
