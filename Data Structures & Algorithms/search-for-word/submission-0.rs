// Word Search

// Given a 2-D grid of characters board and a string word, return true if the word is present in the grid, otherwise return false.

// For the word to be present it must be possible to form it with a path in the board with horizontally or vertically neighboring cells. The same cell may not be used more than once in a word.

// Example 1:
// Input: 
// board = [
//   ["A","B","C","D"],
//   ["S","A","A","T"],
//   ["A","C","A","E"]
// ],
// word = "CAT"
// Output: true

// Example 2:
// Input: 
// board = [
//   ["A","B","C","D"],
//   ["S","A","A","T"],
//   ["A","C","A","E"]
// ],
// word = "BAT"
// Output: false

// Constraints:
// 1 <= board.length, board[i].length <= 5
// 1 <= word.length <= 10
// board and word consists of only lowercase and uppercase English letters.

// Recommended Time & Space Complexity
// You should aim for a solution with O(m * (4^n)) time and O(n) space, where m is the number of cells in the given board and n is the size of the given word.

//////////////////////////////////////////////////////////////////

impl Solution {
    pub fn exist(mut board: Vec<Vec<char>>, word: String) -> bool {
        let word = word.as_bytes();
        let rows = board.len();
        let cols = board[0].len();

        if word.len() > rows * cols {
            return false;
        }

        for row in 0..rows {
            for col in 0..cols {
                if Self::dfs(&mut board, word, row, col, 0) {
                    return true;
                }
            }
        }

        false
    }

    fn dfs(
        board: &mut [Vec<char>],
        word: &[u8],
        row: usize,
        col: usize,
        index: usize,
    ) -> bool {
        if board[row][col] as u8 != word[index] {
            return false;
        }

        if index + 1 == word.len() {
            return true;
        }

        let original = board[row][col];
        board[row][col] = '#'; // Mark as visited.

        let rows = board.len();
        let cols = board[0].len();

        let found =
            (row > 0
                && Self::dfs(board, word, row - 1, col, index + 1))
            || (row + 1 < rows
                && Self::dfs(board, word, row + 1, col, index + 1))
            || (col > 0
                && Self::dfs(board, word, row, col - 1, index + 1))
            || (col + 1 < cols
                && Self::dfs(board, word, row, col + 1, index + 1));

        board[row][col] = original; // Restore for other paths.

        found
    }
}