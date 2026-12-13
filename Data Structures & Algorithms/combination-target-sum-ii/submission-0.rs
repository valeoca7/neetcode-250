// Combination Sum II

// You are given an array of integers candidates, which may contain duplicates, and a target integer target. Your task is to return a list of all unique combinations of candidates where the chosen numbers sum to target.

// Each element from candidates may be chosen at most once within a combination. The solution set must not contain duplicate combinations.

// You may return the combinations in any order and the order of the numbers in each combination can be in any order.

// Example 1:
// Input: candidates = [9,2,2,4,6,1,5], target = 8
// Output: [
//   [1,2,5],
//   [2,2,4],
//   [2,6]
// ]

// Example 2:
// Input: candidates = [1,2,3,4,5], target = 7
// Output: [
//   [1,2,4],
//   [2,5],
//   [3,4]
// ]

// Constraints:
// 1 <= candidates.length <= 100
// 1 <= candidates[i] <= 50
// 1 <= target <= 30

// Recommended Time & Space Complexity
// You should aim for a solution with O(n * (2^n)) time and O(n) space, where n is the size of the input array.

///////////////////////////////////////////////////////////////////////////////////

impl Solution {
    pub fn combination_sum2(
        mut candidates: Vec<i32>,
        target: i32,
    ) -> Vec<Vec<i32>> {
        candidates.sort_unstable();

        let mut result = Vec::new();
        let mut path = Vec::new();

        Self::backtrack(
            &candidates,
            target,
            0,
            &mut path,
            &mut result,
        );

        result
    }

    fn backtrack(
        candidates: &[i32],
        remaining: i32,
        start: usize,
        path: &mut Vec<i32>,
        result: &mut Vec<Vec<i32>>,
    ) {
        if remaining == 0 {
            result.push(path.clone());
            return;
        }

        for i in start..candidates.len() {
            // Skip duplicate choices at the same depth.
            if i > start && candidates[i] == candidates[i - 1] {
                continue;
            }

            let value = candidates[i];

            if value > remaining {
                break;
            }

            path.push(value);
            Self::backtrack(
                candidates,
                remaining - value,
                i + 1,
                path,
                result,
            );
            path.pop();
        }
    }
}
