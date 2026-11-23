// Valid Binary Search Tree

// Given the root of a binary tree, return true if it is a valid binary search tree, otherwise return false.

// A valid binary search tree satisfies the following constraints:

// The left subtree of every node contains only nodes with keys less than the node's key.
// The right subtree of every node contains only nodes with keys greater than the node's key.
// Both the left and right subtrees are also binary search trees.

// Example 1:
// Input: root = [2,1,3]
// Output: true

// Example 2:
// Input: root = [1,2,3]
// Output: false
// Explanation: The root node's value is 1 but its left child's value is 2 which is greater than 1.

// Constraints:
// 1 <= The number of nodes in the tree <= 10000.
// -1000000000 <= Node.val <= 1000000000

// Recommended Time & Space Complexity
// You should aim for a solution with O(n) time and O(n) space, where n is the number of nodes in the given tree.

///////////////////////////////////////////////////////////////////////////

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
    pub fn is_valid_bst(
        root: Option<Rc<RefCell<TreeNode>>>,
    ) -> bool {
        Self::validate(root, None, None)
    }

    fn validate(
        root: Option<Rc<RefCell<TreeNode>>>,
        lower: Option<i32>,
        upper: Option<i32>,
    ) -> bool {
        let Some(node) = root else {
            return true;
        };

        let (value, left, right) = {
            let node = node.borrow();
            (node.val, node.left.clone(), node.right.clone())
        };

        if lower.is_some_and(|min| value <= min)
            || upper.is_some_and(|max| value >= max)
        {
            return false;
        }

        Self::validate(left, lower, Some(value))
            && Self::validate(right, Some(value), upper)
    }
}