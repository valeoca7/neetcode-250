// Kth Smallest Integer in BST

// Given the root of a binary search tree, and an integer k, return the kth smallest value (1-indexed) in the tree.

// A binary search tree satisfies the following constraints:

// The left subtree of every node contains only nodes with keys less than the node's key.
// The right subtree of every node contains only nodes with keys greater than the node's key.
// Both the left and right subtrees are also binary search trees.

// Example 1:
// Input: root = [2,1,3], k = 1
// Output: 1

// Example 2:
// Input: root = [4,3,5,2,null], k = 4
// Output: 5

// Constraints:
// 1 <= k <= The number of nodes in the tree <= 10,000.
// 0 <= Node.val <= 10,000

// Recommended Time & Space Complexity
// You should aim for a solution as good or better than O(n) time and O(n) space, where n is the number of nodes in the given tree.

////////////////////////////////////////////////////////////////////////////

// Definition for a binary tree node.
// #[derive(Debug, PartialEq, Eq)]
// pub struct TreeNode {
//     pub val: i32,
//     pub left: Option<Rc<RefCell<TreeNode>>>,
//     pub right: Option<Rc<RefCell<TreeNode>>>,
// }
//
// impl TreeNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         TreeNode {
//             val,
//             left: None,
//             right: None,
//         }
//     }
// }

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn kth_smallest(
        root: Option<Rc<RefCell<TreeNode>>>,
        k: i32,
    ) -> i32 {
        let mut stack = Vec::new();
        let mut current = root;
        let mut remaining = k;

        while current.is_some() || !stack.is_empty() {
            // Descend to the leftmost node.
            while let Some(node) = current {
                current = node.borrow().left.clone();
                stack.push(node);
            }

            // Visit the next node in ascending order.
            let node = stack.pop().expect("stack is non-empty");
            remaining -= 1;

            if remaining == 0 {
                return node.borrow().val;
            }

            // Continue with the right subtree.
            current = node.borrow().right.clone();
        }

        unreachable!("k is guaranteed to be within the tree size")
    }
}