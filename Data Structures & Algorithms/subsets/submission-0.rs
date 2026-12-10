// Subsets

// Given an array nums of unique integers, return all possible subsets of nums.

// The solution set must not contain duplicate subsets. You may return the solution in any order.

// Example 1:
// Input: nums = [1,2,3]
// Output: [[],[1],[2],[1,2],[3],[1,3],[2,3],[1,2,3]]

// Example 2:
// Input: nums = [7]
// Output: [[],[7]]

// Constraints:
// 1 <= nums.length <= 10
// -10 <= nums[i] <= 10

// Recommended Time & Space Complexity
// You should aim for a solution with O(n * (2^n)) time and O(n) space, where n is the size of the input array.

///////////////////////////////////////////////////////////////

impl Solution {
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut result = Vec::with_capacity(1 << nums.len());
        let mut path = Vec::with_capacity(nums.len());

        Self::backtrack(&nums, 0, &mut path, &mut result);

        result
    }

    fn backtrack(
        nums: &[i32],
        start: usize,
        path: &mut Vec<i32>,
        result: &mut Vec<Vec<i32>>,
    ) {
        // Every partial path is a valid subset.
        result.push(path.clone());

        for i in start..nums.len() {
            path.push(nums[i]);
            Self::backtrack(nums, i + 1, path, result);
            path.pop();
        }
    }
}
