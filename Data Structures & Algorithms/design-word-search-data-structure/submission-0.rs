// Design Add and Search Word Data Structure

// Design a data structure that supports adding new words and searching for existing words.

// Implement the WordDictionary class:
// void addWord(word) Adds word to the data structure.
// bool search(word) Returns true if there is any string in the data structure that matches word or false otherwise. word may contain dots '.' where dots can be matched with any letter.

// Example 1:
// Input:
// ["WordDictionary","addWord","addWord","addWord","search","search","search","search"]
// [[],["day"],["bay"],["may"],["say"],["day"],[".ay"],["b.."]]
// Output:
// [null, null, null, null, false, true, true, true]
// Explanation:
// WordDictionary wordDictionary = new WordDictionary();
// wordDictionary.addWord("day");
// wordDictionary.addWord("bay");
// wordDictionary.addWord("may");
// wordDictionary.search("say"); // return false
// wordDictionary.search("day"); // return true
// wordDictionary.search(".ay"); // return true
// wordDictionary.search("b.."); // return true

// Constraints:
// 1 <= word.length <= 25
// word in addWord consists of lowercase English letters.
// word in search consist of '.' or lowercase English letters.
// There will be at most 2 dots in word for search queries.
// At most 10,000 calls will be made to addWord and search.

// Recommended Time & Space Complexity
// You should aim for a solution with O(n) time for each function call and O(t + n) space, where n is the length of the string and t is the total number of nodes created in the Trie.

///////////////////////////////////////////////////////////////////////////

#[derive(Default)]
struct TrieNode {
    children: [Option<Box<TrieNode>>; 26],
    is_word: bool,
}

struct WordDictionary {
    root: TrieNode,
}

impl WordDictionary {
    pub fn new() -> Self {
        Self {
            root: TrieNode::default(),
        }
    }

    pub fn add_word(&mut self, word: String) {
        let mut node = &mut self.root;

        for byte in word.bytes() {
            let index = (byte - b'a') as usize;

            node = node.children[index]
                .get_or_insert_with(|| Box::new(TrieNode::default()));
        }

        node.is_word = true;
    }

    pub fn search(&self, word: String) -> bool {
        Self::matches(&self.root, word.as_bytes())
    }

    fn matches(node: &TrieNode, remaining: &[u8]) -> bool {
        let Some((&ch, rest)) = remaining.split_first() else {
            return node.is_word;
        };

        if ch == b'.' {
            return node.children.iter().any(|child| {
                child.as_deref()
                    .is_some_and(|next| Self::matches(next, rest))
            });
        }

        let index = (ch - b'a') as usize;

        node.children[index]
            .as_deref()
            .is_some_and(|next| Self::matches(next, rest))
    }
}