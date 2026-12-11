// Combination Sum

// You are given an array of distinct integers nums and a target integer target. Your task is to return a list of all unique combinations of nums where the chosen numbers sum to target.

// The same number may be chosen from nums an unlimited number of times. Two combinations are the same if the frequency of each of the chosen numbers is the same, otherwise they are different.

// You may return the combinations in any order and the order of the numbers in each combination can be in any order.

// Example 1:
// Input:
// nums = [2,5,6,9]
// target = 9
// Output: [[2,2,5],[9]]
// Explanation:
// 2 + 2 + 5 = 9. We use 2 twice, and 5 once.
// 9 = 9. We use 9 once.

// Example 2:
// Input:
// nums = [3,4,5]
// target = 16
// Output: [[3,3,3,3,4],[3,3,5,5],[4,4,4,4],[3,4,4,5]]

// Example 3:
// Input:
// nums = [3]
// target = 5
// Output: []

// Constraints:
// All elements of nums are distinct.
// 1 <= nums.length <= 20
// 2 <= nums[i] <= 30
// 2 <= target <= 30

// Recommended Time & Space Complexity
// You should aim for a solution with O(2^(t/m)) time and O(t/m) space, where t is the given target and m is the minimum value in the given array.

/////////////////////////////////////////////////////////////////////////

impl Solution {
    pub fn combination_sum(
        mut nums: Vec<i32>,
        target: i32,
    ) -> Vec<Vec<i32>> {
        nums.sort_unstable();

        let mut result = Vec::new();
        let mut path = Vec::new();

        Self::backtrack(&nums, target, 0, &mut path, &mut result);

        result
    }

    fn backtrack(
        nums: &[i32],
        remaining: i32,
        start: usize,
        path: &mut Vec<i32>,
        result: &mut Vec<Vec<i32>>,
    ) {
        if remaining == 0 {
            result.push(path.clone());
            return;
        }

        for i in start..nums.len() {
            let value = nums[i];

            if value > remaining {
                break;
            }

            path.push(value);
            Self::backtrack(nums, remaining - value, i, path, result);
            path.pop();
        }
    }
}
