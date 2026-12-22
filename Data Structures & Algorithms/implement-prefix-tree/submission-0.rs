// Implement Trie (Prefix Tree)

// A prefix tree (also known as a trie) is a tree data structure used to efficiently store and retrieve keys in a set of strings. Some applications of this data structure include auto-complete and spell checker systems.

// Implement the PrefixTree class:

// PrefixTree() Initializes the prefix tree object.
// void insert(String word) Inserts the string word into the prefix tree.
// boolean search(String word) Returns true if the string word is in the prefix tree (i.e., was inserted before), and false otherwise.
// boolean startsWith(String prefix) Returns true if there is a previously inserted string word that has the prefix prefix, and false otherwise.

// Example 1:
// Input:
// ["Trie", "insert", "dog", "search", "dog", "search", "do", "startsWith", "do", "insert", "do", "search", "do"]
// Output:
// [null, null, true, false, true, null, true]
// Explanation:
// PrefixTree prefixTree = new PrefixTree();
// prefixTree.insert("dog");
// prefixTree.search("dog");    // return true
// prefixTree.search("do");     // return false
// prefixTree.startsWith("do"); // return true
// prefixTree.insert("do");
// prefixTree.search("do");     // return true

// Constraints:
// 1 <= word.length, prefix.length <= 1000
// word and prefix are made up of lowercase English letters.

// Recommended Time & Space Complexity
// You should aim for a solution with O(n) time for each function call and O(t) space, where n is the length of the given string and t is the total number of nodes created in the Trie.

//////////////////////////////////////////////////////////////////

#[derive(Default)]
struct TrieNode {
    children: [Option<Box<TrieNode>>; 26],
    is_word: bool,
}

struct PrefixTree {
    root: TrieNode,
}

impl PrefixTree {
    pub fn new() -> Self {
        Self {
            root: TrieNode::default(),
        }
    }

    pub fn insert(&mut self, word: String) {
        let mut node = &mut self.root;

        for byte in word.bytes() {
            let index = (byte - b'a') as usize;

            node = node.children[index]
                .get_or_insert_with(|| Box::new(TrieNode::default()));
        }

        node.is_word = true;
    }

    pub fn search(&self, word: String) -> bool {
        self.find(&word)
            .is_some_and(|node| node.is_word)
    }

    pub fn starts_with(&self, prefix: String) -> bool {
        self.find(&prefix).is_some()
    }

    fn find(&self, text: &str) -> Option<&TrieNode> {
        let mut node = &self.root;

        for byte in text.bytes() {
            let index = (byte - b'a') as usize;
            node = node.children[index].as_deref()?;
        }

        Some(node)
    }
}