//! Given the head of a sorted linked list, delete all duplicates such that each element appears only once. Return the linked list sorted as well.
//!
//!  
//!
//! Example 1:
//!
//!
//! Input: head = [1,1,2]
//! Output: [1,2]
//! Example 2:
//!
//!
//! Input: head = [1,1,2,3,3]
//! Output: [1,2,3]
//!  
//!
//! Constraints:
//!
//! The number of nodes in the list is in the range [0, 300].
//! -100 <= Node.val <= 100
//! The list is guaranteed to be sorted in ascending order.

use super::Solution;

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}
impl Solution {
    pub fn delete_duplicates(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        // we can traverse the linked list via mutable references;
        let mut visitor = head.as_mut();

        while let Some(h) = visitor {
            let Some(mut next) = h.next.take() else {
                // no next, we finished
                break;
            };
            let is_dup = h.val == next.val;
            if is_dup {
                h.next = next.next.take();
                visitor = Some(h); // remains at h and check successor
            } else {
                h.next = Some(next); // set back non-duplicate value
                visitor = h.next.as_mut(); // inspect the next value
            }
        }

        head
    }

    pub fn delete_duplicates_noob(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut first = head?;
        let val = first.val;

        let mut uniques = vec![val];

        while let Some(h) = first.next.take() {
            let val = h.val;
            let next = h.next;

            let last = uniques.last().unwrap();
            if &val != last {
                uniques.push(val);
            }

            first.next = next
        }

        into_node(uniques)
    }
}

fn into_node(head: Vec<i32>) -> Option<Box<ListNode>> {
    head.into_iter()
        .rev()
        .map(ListNode::new)
        .fold(None, |acc, mut x| {
            x.next = acc;
            Some(Box::new(x))
        })
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn test83() {
        let head = vec![1, 1, 2];
        let head = into_node(head);
        let out = Solution::delete_duplicates(head);
        let exp = vec![1, 2];
        let exp = into_node(exp);
        assert_eq!(exp, out);

        let head = vec![1, 1, 2, 3, 3];
        let head = into_node(head);
        let out = Solution::delete_duplicates(head);
        let exp = vec![1, 2, 3];
        let exp = into_node(exp);
        assert_eq!(exp, out);
    }
}
