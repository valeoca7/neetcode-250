// Construct Binary Tree from Preorder and Inorder Traversal

// You are given two integer arrays preorder and inorder.

// preorder is the preorder traversal of a binary tree
// inorder is the inorder traversal of the same tree
// Both arrays are of the same size and consist of unique values.
// Rebuild the binary tree from the preorder and inorder traversals and return its root.

// Example 1:
// Input: preorder = [1,2,3,4], inorder = [2,1,3,4]
// Output: [1,2,3,null,null,null,4]

// Example 2:
// Input: preorder = [1], inorder = [1]
// Output: [1]

// Constraints:
// 1 <= inorder.length <= 2001.
// inorder.length == preorder.length
// -1000 <= preorder[i], inorder[i] <= 1000

// Recommended Time & Space Complexity
// You should aim for a solution with O(n) time and O(n) space, where n is the number of nodes.

///////////////////////////////////////////////////////////////////////////////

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
use std::collections::HashMap;
use std::rc::Rc;

impl Solution {
    pub fn build_tree(
        preorder: Vec<i32>,
        inorder: Vec<i32>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        let positions: HashMap<i32, usize> = inorder
            .iter()
            .enumerate()
            .map(|(index, &value)| (value, index))
            .collect();

        let mut preorder_index = 0;

        Self::build(
            &preorder,
            &positions,
            &mut preorder_index,
            0,
            inorder.len(),
        )
    }

    fn build(
        preorder: &[i32],
        positions: &HashMap<i32, usize>,
        preorder_index: &mut usize,
        start: usize,
        end: usize,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        if start >= end {
            return None;
        }

        let value = preorder[*preorder_index];
        *preorder_index += 1;

        let mid = positions[&value];

        let left = Self::build(
            preorder,
            positions,
            preorder_index,
            start,
            mid,
        );

        let right = Self::build(
            preorder,
            positions,
            preorder_index,
            mid + 1,
            end,
        );

        Some(Rc::new(RefCell::new(TreeNode {
            val: value,
            left,
            right,
        })))
    }
}