// Permutations

// Given an array nums of unique integers, return all the possible permutations. You may return the answer in any order.

// Example 1:
// Input: nums = [1,2,3]
// Output: [[1,2,3],[1,3,2],[2,1,3],[2,3,1],[3,1,2],[3,2,1]]

// Example 2:
// Input: nums = [7]
// Output: [[7]]

// Constraints:
// 1 <= nums.length <= 6
// -10 <= nums[i] <= 10

// Recommended Time & Space Complexity
// You should aim for a solution with O(n * n!) time and O(n) space, where n is the size of the input array.

////////////////////////////////////////////////////////////////////

impl Solution {
    pub fn permute(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut result = Vec::new();
        Self::backtrack(&mut nums, 0, &mut result);
        result
    }

    fn backtrack(
        nums: &mut [i32],
        pos: usize,
        result: &mut Vec<Vec<i32>>,
    ) {
        if pos == nums.len() {
            result.push(nums.to_vec());
            return;
        }

        for i in pos..nums.len() {
            nums.swap(pos, i);

            Self::backtrack(nums, pos + 1, result);

            nums.swap(pos, i);
        }
    }
}
