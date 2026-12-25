// Word Search II

// Hints
// Given a 2-D grid of characters board and a list of strings words, return all words that are present in the grid.

// For a word to be present it must be possible to form the word with a path in the board with horizontally or vertically neighboring cells. The same cell may not be used more than once in a word.

// Example 1:
// Input:
// board = [
//   ["a","b","c","d"],
//   ["s","a","a","t"],
//   ["a","c","k","e"],
//   ["a","c","d","n"]
// ],
// words = ["bat","cat","back","backend","stack"]
// Output: ["cat","back","backend"]

// Example 2:
// Input:
// board = [
//   ["x","o"],
//   ["x","o"]
// ],
// words = ["xoxo"]
// Output: []

// Constraints:
// 1 <= board.length, board[i].length <= 12
// board[i] consists only of lowercase English letter.
// 1 <= words.length <= 30,000
// 1 <= words[i].length <= 10
// words[i] consists only of lowercase English letters.
// All strings within words are distinct.

// Recommended Time & Space Complexity
// You should aim for a solution with O(m * n * 4 * (3^(t-1)) + s) time and O(s) space, where m is the number of rows, n is the number of columns, t is the maximum length of any word and s is the sum of the lengths of all the words.

//////////////////////////////////////////////////////////////////////

struct TrieNode {
    children: [Option<usize>; 26],
    word_index: Option<usize>,
}

impl TrieNode {
    fn new() -> Self {
        Self {
            children: [None; 26],
            word_index: None,
        }
    }
}

impl Solution {
    pub fn find_words(
        mut board: Vec<Vec<char>>,
        words: Vec<String>,
    ) -> Vec<String> {
        let mut trie = vec![TrieNode::new()];

        // Build the Trie.
        for (word_index, word) in words.iter().enumerate() {
            let mut node = 0;

            for ch in word.bytes() {
                let index = (ch - b'a') as usize;

                let next = match trie[node].children[index] {
                    Some(next) => next,
                    None => {
                        let next = trie.len();
                        trie.push(TrieNode::new());
                        trie[node].children[index] = Some(next);
                        next
                    }
                };

                node = next;
            }

            trie[node].word_index = Some(word_index);
        }

        let mut result = Vec::new();

        for row in 0..board.len() {
            for col in 0..board[0].len() {
                Self::dfs(
                    &mut board,
                    row,
                    col,
                    0,
                    &mut trie,
                    &words,
                    &mut result,
                );
            }
        }

        result
    }

    fn dfs(
        board: &mut [Vec<char>],
        row: usize,
        col: usize,
        node: usize,
        trie: &mut [TrieNode],
        words: &[String],
        result: &mut Vec<String>,
    ) {
        let ch = board[row][col];

        if ch == '#' {
            return;
        }

        let index = (ch as u8 - b'a') as usize;

        let Some(next) = trie[node].children[index] else {
            return;
        };

        // Report each word only once.
        if let Some(word_index) = trie[next].word_index.take() {
            result.push(words[word_index].clone());
        }

        board[row][col] = '#';

        if row > 0 {
            Self::dfs(board, row - 1, col, next, trie, words, result);
        }
        if row + 1 < board.len() {
            Self::dfs(board, row + 1, col, next, trie, words, result);
        }
        if col > 0 {
            Self::dfs(board, row, col - 1, next, trie, words, result);
        }
        if col + 1 < board[0].len() {
            Self::dfs(board, row, col + 1, next, trie, words, result);
        }

        // Restore the board for other search paths.
        board[row][col] = ch;
    }
}
