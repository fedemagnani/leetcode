//! Given an integer columnNumber, return its corresponding column title as it appears in an Excel sheet.
//!
//! For example:
//!
//! A -> 1
//! B -> 2
//! C -> 3
//! ...
//! Z -> 26
//! AA -> 27
//! AB -> 28
//! ...
//!  
//!
//! Example 1:
//!
//! Input: columnNumber = 1
//! Output: "A"
//! Example 2:
//!
//! Input: columnNumber = 28
//! Output: "AB"
//! Example 3:
//!
//! Input: columnNumber = 701
//! Output: "ZY"
//!  
//!
//! Constraints:
//!
//! 1 <= columnNumber <= 231 - 1
use super::*;
impl Solution {
    pub fn convert_to_title(column_number: i32) -> String {
        // the goal is to find the polynomial decomposition `column_number = a * 26^0 + b * 26^1 + c * 26^2 ...`
        // so that the positive coefficients (a,b,c,...)>0 defines the offsets from `b"A"[0]-1`, collecting the string in reverse order
        // notice that you can decompose the polynomial in multiple ways. For example, since the base is B=26, number 676 can be written with the following coefficients
        // (a,b,c) = (26,25,0), -> bijective format (coefficients allowed are [1,B])
        // (a,b,c) = (0,26,0),
        // (a,b,c) = (0,0,1)  -> standard format (coefficients allowed are [0,B-1])
        // however the only acceptable coefficients are the first row
        // For example 701 >= 26^2, but the solution is writing it as 701 = 26 * 26^1 + 25*26^0
        // since only the bijective format is accepted, when finding the highest polynomial we need to recall that coefficients can't be zero

        let mut column_number = column_number as u128;
        const BYTE_A: u128 = (b"A"[0] - 1) as u128;
        const N: u128 = 26;

        //computation: find the highest exponent
        let mut highest_exponent = 0;
        let mut cumulative = 0;

        loop {
            cumulative += 26u128.pow(highest_exponent);
            // in standard polynomial we would have compared 26^{highest_exp} with column number, not the cumulative
            if cumulative > column_number {
                break;
            }
            highest_exponent += 1;
        }

        let mut coeffs = Vec::with_capacity((highest_exponent) as usize);

        for exp in (1..highest_exponent).rev() {
            let pow = N.pow(exp);
            let min_rest = (pow - 1) / (N - 1);
            let coef = (column_number - min_rest) / pow;
            column_number -= coef * pow;
            let char = BYTE_A + coef;
            let char = char::from_u32(char as u32).unwrap();
            coeffs.push(char);
        }

        let char = BYTE_A + column_number;
        let char = char::from_u32(char as u32).unwrap();
        coeffs.push(char);

        coeffs.iter().collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test168() {
        let column_number: i32 = 1; // 1 * 26^0
        let out = Solution::convert_to_title(column_number);
        assert_eq!(out, "A");

        let column_number: i32 = 27; // 1*26^1 + 1 * 26^0
        let out = Solution::convert_to_title(column_number);
        assert_eq!(out, "AA");

        let column_number: i32 = 26; // 26 * 26^0
        let out = Solution::convert_to_title(column_number);
        assert_eq!(out, "Z");

        let column_number: i32 = 26 + 2; // 1*26^1 + 2 *26^0;
        let out = Solution::convert_to_title(column_number);
        assert_eq!(out, "AB");

        let column_number: i32 = 71708; //4*26^3 + 2*26^2 + 1*26^1 + 26 * 26^0
        let out = Solution::convert_to_title(column_number);
        assert_eq!(out, "DBAZ");

        let column_number: i32 = 701; // 26*26^1 + 25 * 26^0
        let out = Solution::convert_to_title(column_number);
        assert_eq!(out, "ZY");

        let column_number: i32 = 2147483647; // 26*26^1 + 25 * 26^0
        let out = Solution::convert_to_title(column_number);
        assert_eq!(out, "FXSHRXW");

        let column_number: i32 = 18278; // 26*26^2 + 26*26^1 + 26 * 26^0
        let out = Solution::convert_to_title(column_number);
        assert_eq!(out, "ZZZ");
    }

    #[test]
    fn is_scalar_always_mod() {
        let og_coeffs = [26, 25];
        let column_number = eval_poly(og_coeffs.to_vec());
        let remaider = column_number % 26;
        let last = *og_coeffs.last().unwrap();
        assert_eq!(remaider, last)
    }

    #[test]
    fn find_coefficients() {
        let val = 634;
        assert!(val > 26);
        assert!(val <= 26 + 26 * 26);
        let b = val / 26;
        let a = val % 26;
        assert_eq!(val, b * 26 + a);

        // evaluate polynomial;
        let og_coeffs = [11, 2, 5, 14, 26];
        let mut column_number = eval_poly(og_coeffs.to_vec());

        //computation: find the highest exponent -> this is correct for standard polynomial, but not for the bijective
        let mut highest_exponent = 0;

        loop {
            if 26i32.pow(highest_exponent) >= column_number {
                break;
            }
            highest_exponent += 1;
        }

        let mut coeffs = Vec::with_capacity((highest_exponent) as usize);

        for exp in (1..highest_exponent).rev() {
            let pow = 26i32.pow(exp);
            let coef = (column_number - 1) / pow;
            column_number -= coef * pow;
            coeffs.push(coef);
        }

        coeffs.push(column_number);

        assert_eq!(coeffs, og_coeffs);
    }

    fn eval_poly(coeffs: Vec<i32>) -> i32 {
        let len = coeffs.len();
        (0..len)
            .rev()
            .zip(coeffs)
            .map(|(i, coef)| coef * 26i32.pow(i as u32))
            .sum()
    }
}
