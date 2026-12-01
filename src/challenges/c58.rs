//! Given a string s consisting of words and spaces, return the length of the last word in the string.
//!
//! A word is a maximal substring consisting of non-space characters only.
//!
//!  
//!
//! Example 1:
//!
//! Input: s = "Hello World"
//! Output: 5
//! Explanation: The last word is "World" with length 5.
//! Example 2:
//!
//! Input: s = "   fly me   to   the moon  "
//! Output: 4
//! Explanation: The last word is "moon" with length 4.
//! Example 3:
//!
//! Input: s = "luffy is still joyboy"
//! Output: 6
//! Explanation: The last word is "joyboy" with length 6.
//!  
//!
//! Constraints:
//!
//! 1 <= s.length <= 104
//! s consists of only English letters and spaces ' '.
//! There will be at least one word in s.

use super::Solution;

impl Solution {
    pub fn length_of_last_word(s: String) -> i32 {
        let split = s.split_ascii_whitespace().collect::<Vec<_>>();
        let last = split.last();
        last.map_or_default(|x| x.len()) as i32
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test58() {
        let s = "Hello World".into();
        let out = Solution::length_of_last_word(s);
        assert_eq!(out, 5);

        let s = "   fly me   to   the moon  ".into();
        let out = Solution::length_of_last_word(s);
        assert_eq!(out, 4);

        let s = "luffy is still joyboy".into();
        let out = Solution::length_of_last_word(s);
        assert_eq!(out, 6);
    }
}
