// Kth Largest Element in an Array

// Given an unsorted array of integers nums and an integer k, return the kth largest element in the array.

// By kth largest element, we mean the kth largest element in the sorted order, not the kth distinct element.

// Follow-up: Can you solve it without sorting?

// Example 1:
// Input: nums = [2,3,1,5,4], k = 2
// Output: 4

// Example 2:
// Input: nums = [2,3,1,1,5,5,4], k = 3
// Output: 4

// Constraints:
// 1 <= k <= nums.length <= 10000
// -1000 <= nums[i] <= 1000

// Recommended Time & Space Complexity
// You should aim for a solution as good or better than O(nlogk) time and O(k) space, where n is the size of the input array, and k represents the rank of the largest number to be returned (i.e., the k-th largest element).

/////////////////////////////////////////////////////////////

use std::cmp::Reverse;
use std::collections::BinaryHeap;

impl Solution {
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
        let k = k as usize;
        let mut heap = BinaryHeap::with_capacity(k + 1);

        for num in nums {
            heap.push(Reverse(num));

            if heap.len() > k {
                heap.pop();
            }
        }

        heap.peek()
            .expect("k is within the array length")
            .0
    }
}
