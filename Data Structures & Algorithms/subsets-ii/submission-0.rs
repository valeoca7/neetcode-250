// Subsets II

// You are given an array nums of integers, which may contain duplicates. Return all possible subsets.

// The solution must not contain duplicate subsets. You may return the solution in any order.

// Example 1:
// Input: nums = [1,2,1]
// Output: [[],[1],[1,2],[1,1],[1,2,1],[2]]

// Example 2:
// Input: nums = [7,7]
// Output: [[],[7], [7,7]]

// Constraints:
// 1 <= nums.length <= 11
// -20 <= nums[i] <= 20

// Recommended Time & Space Complexity
// You should aim for a solution as good or better than O(n * (2^n)) time and O(n) space, where n is the size of the input array.

/////////////////////////////////////////////////////////////////////////

impl Solution {
    pub fn subsets_with_dup(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        nums.sort_unstable();

        let mut result = Vec::new();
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
        result.push(path.clone());

        for i in start..nums.len() {
            // Skip duplicate choices at the current recursion depth.
            if i > start && nums[i] == nums[i - 1] {
                continue;
            }

            path.push(nums[i]);
            Self::backtrack(nums, i + 1, path, result);
            path.pop();
        }
    }
}
