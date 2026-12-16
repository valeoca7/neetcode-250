// Generate Parentheses

// You are given an integer n. Return all well-formed parentheses strings that you can generate with n pairs of parentheses.

// Example 1:
// Input: n = 1
// Output: ["()"]

// Example 2:
// Input: n = 3
// Output: ["((()))","(()())","(())()","()(())","()()()"]
// You may return the answer in any order.

// Constraints:
// 1 <= n <= 7

// Recommended Time & Space Complexity
// You should aim for a solution as good or better than O(4^n / sqrt(n)) time and O(n) space, where n is the number of parenthesis pairs in the string.

///////////////////////////////////////////////////////////////////

impl Solution {
    pub fn generate_parenthesis(n: i32) -> Vec<String> {
        let mut result = Vec::new();
        let mut path = String::with_capacity(2 * n as usize);

        Self::backtrack(n, 0, 0, &mut path, &mut result);

        result
    }

    fn backtrack(
        n: i32,
        open: i32,
        close: i32,
        path: &mut String,
        result: &mut Vec<String>,
    ) {
        if open == n && close == n {
            result.push(path.clone());
            return;
        }

        if open < n {
            path.push('(');
            Self::backtrack(n, open + 1, close, path, result);
            path.pop();
        }

        if close < open {
            path.push(')');
            Self::backtrack(n, open, close + 1, path, result);
            path.pop();
        }
    }
}
