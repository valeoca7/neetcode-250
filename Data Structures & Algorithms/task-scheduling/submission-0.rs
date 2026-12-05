// Task Scheduler

// You are given an array of CPU tasks tasks, where tasks[i] is an uppercase english character from A to Z. You are also given an integer n.

// Each CPU cycle allows the completion of a single task, and tasks may be completed in any order.

// The only constraint is that identical tasks must be separated by at least n CPU cycles, to cooldown the CPU.

// Return the minimum number of CPU cycles required to complete all tasks.

// Example 1:
// Input: tasks = ["X","X","Y","Y"], n = 2
// Output: 5
// Explanation: A possible sequence is: X -> Y -> idle -> X -> Y.

// Example 2:
// Input: tasks = ["A","A","A","B","C"], n = 3
// Output: 9
// Explanation: A possible sequence is: A -> B -> C -> Idle -> A -> Idle -> Idle -> Idle -> A.

// Constraints:
// 1 <= tasks.length <= 10000
// 0 <= n <= 100

// Recommended Time & Space Complexity
// You should aim for a solution with O(m) time and O(1) space, where m is the size of the input array.

///////////////////////////////////////////////////////////////

impl Solution {
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        let mut frequencies = [0i32; 26];

        for task in &tasks {
            frequencies[(*task as u8 - b'A') as usize] += 1;
        }

        let max_freq = *frequencies.iter().max().unwrap();

        let max_count = frequencies
            .iter()
            .filter(|&&count| count == max_freq)
            .count() as i32;

        let min_cycles = (max_freq - 1) * (n + 1) + max_count;

        (tasks.len() as i32).max(min_cycles)
    }
}