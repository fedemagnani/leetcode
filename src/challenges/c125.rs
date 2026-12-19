//! A phrase is a palindrome if, after converting all uppercase letters into lowercase letters and removing all non-alphanumeric characters, it reads the same forward and backward. Alphanumeric characters include letters and numbers.
//!
//! Given a string s, return true if it is a palindrome, or false otherwise.
//!
//!  
//!
//! Example 1:
//!
//! Input: s = "A man, a plan, a canal: Panama"
//! Output: true
//! Explanation: "amanaplanacanalpanama" is a palindrome.
//! Example 2:
//!
//! Input: s = "race a car"
//! Output: false
//! Explanation: "raceacar" is not a palindrome.
//! Example 3:
//!
//! Input: s = " "
//! Output: true
//! Explanation: s is an empty string "" after removing non-alphanumeric characters.
//! Since an empty string reads the same forward and backward, it is a palindrome.
//!  
//!
//! Constraints:
//!
//! 1 <= s.length <= 2 * 105
//! s consists only of printable ASCII characters.

use super::*;

impl Solution {
    pub fn is_palindrome_(s: String) -> bool {
        let mut s = s
            .bytes()
            .filter(u8::is_ascii_alphanumeric)
            .map(|x| x.to_ascii_lowercase());
        while let (Some(front), Some(back)) = (s.next(), s.next_back()) {
            if front != back {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_125() {
        let s = "A man, a plan, a canal: Panama".to_string();
        let out = Solution::is_palindrome_(s);
        assert!(out);

        let s = "0P".to_string();
        let out = Solution::is_palindrome_(s);
        assert!(!out);

        let s = "aba".to_string();
        let out = Solution::is_palindrome_(s);
        assert!(out);

        let s = "a0ba".to_string();
        let out = Solution::is_palindrome_(s);
        assert!(!out);

        let s = "a.".to_string();
        let out = Solution::is_palindrome_(s);
        assert!(out);
    }
}
