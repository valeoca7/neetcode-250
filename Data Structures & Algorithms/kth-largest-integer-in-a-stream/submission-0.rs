// Kth Largest Element in a Stream

// Design a class to find the kth largest integer in a stream of values, including duplicates. E.g. the 2nd largest from [1, 2, 3, 3] is 3. The stream is not necessarily sorted.

// Implement the following methods:
// constructor(int k, int[] nums) Initializes the object given an integer k and the stream of integers nums.
// int add(int val) Adds the integer val to the stream and returns the kth largest integer in the stream.

// Example 1:
// Input:
// ["KthLargest", [3, [1, 2, 3, 3]], "add", [3], "add", [5], "add", [6], "add", [7], "add", [8]]
// Output:
// [null, 3, 3, 3, 5, 6]
// Explanation:
// KthLargest kthLargest = new KthLargest(3, [1, 2, 3, 3]);
// kthLargest.add(3);   // return 3
// kthLargest.add(5);   // return 3
// kthLargest.add(6);   // return 3
// kthLargest.add(7);   // return 5
// kthLargest.add(8);   // return 6

// Constraints:
// 1 <= k <= 1000
// 0 <= nums.length <= 1000
// -1000 <= nums[i] <= 1000
// -1000 <= val <= 1000
// There will always be at least k integers in the stream when you search for the kth integer.     

// Recommended Time & Space Complexity
// You should aim for a solution with O(nlog(k + 1)) initialization time, O(log(k + 1)) time per add() call, and O(k) space. The total time is O((n + m)log(k + 1)), where n is the initial array length, m is the number of add() calls, and k is the rank of the largest number to track. These bounds assume the heap is trimmed during initialization as described in Hint 4.

//////////////////////////////////////////////////////////////////

use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct KthLargest {
    k: usize,
    heap: BinaryHeap<Reverse<i32>>,
}

impl KthLargest {
    pub fn new(k: i32, nums: Vec<i32>) -> Self {
        let mut result = Self {
            k: k as usize,
            heap: BinaryHeap::new(),
        };

        for value in nums {
            result.push(value);
        }

        result
    }

    pub fn add(&mut self, val: i32) -> i32 {
        self.push(val);

        self.heap
            .peek()
            .expect("stream contains at least k elements")
            .0
    }

    fn push(&mut self, val: i32) {
        self.heap.push(Reverse(val));

        if self.heap.len() > self.k {
            self.heap.pop();
        }
    }
}