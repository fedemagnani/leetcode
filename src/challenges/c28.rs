//! Given two strings needle and haystack, return the index of the first occurrence of needle in haystack, or -1 if needle is not part of haystack.
//!
//! Example 1:
//!
//! Input:
//! let haystack: String = "sadbutsad".to_string();
//! let needle: String = "sad".to_string();
//!
//! Output: 0
//! Explanation: "sad" occurs at index 0 and 6.
//! The first occurrence is at index 0, so we return 0.
//! Example 2:
//!
//! Input:
//! let haystack: String = "leetcode".to_string();
//! let needle: String = "leeto".to_string();
//!
//! Output: -1
//! Explanation: "leeto" did not occur in "leetcode", so we return -1.
//!  
//!
//! Constraints:
//!
//! 1 <= haystack.length, needle.length <= 104
//! haystack and needle consist of only lowercase English characters.

use super::*;

impl Solution {
    pub fn str_str(haystack: String, needle: String) -> i32 {
        haystack.find(&needle).map_or(-1, |i| i as i32)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test28() {
        let haystack: String = "sadbutsad".to_string();
        let needle: String = "sad".to_string();
        let out = Solution::str_str(haystack, needle);
        assert_eq!(out, 0);

        let haystack: String = "leetcode".to_string();
        let needle: String = "leeto".to_string();
        let out = Solution::str_str(haystack, needle);
        assert_eq!(out, -1);

        let haystack: String = "aaa".to_string();
        let needle: String = "aaaa".to_string();
        let out = Solution::str_str(haystack, needle);
        assert_eq!(out, -1);

        let haystack: String = "mississippi".to_string();
        let needle: String = "issipi".to_string();
        let out = Solution::str_str(haystack, needle);
        assert_eq!(out, -1);
    }
}
