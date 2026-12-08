// Design Twitter

// Implement a simplified version of Twitter which allows users to post tweets, follow/unfollow each other, and view the 10 most recent tweets within their own news feed.

// Users and tweets are uniquely identified by their IDs (integers).

// Implement the following methods:

// Twitter() Initializes the twitter object.
// void postTweet(int userId, int tweetId) Publish a new tweet with ID tweetId by the user userId. You may assume that each tweetId is unique.
// List<Integer> getNewsFeed(int userId) Fetches at most the 10 most recent tweet IDs in the user's news feed. Each item must be posted by users who the user is following or by the user themself. Tweets IDs should be ordered from most recent to least recent.
// void follow(int followerId, int followeeId) The user with ID followerId follows the user with ID followeeId.
// void unfollow(int followerId, int followeeId) The user with ID followerId unfollows the user with ID followeeId.
// Example 1:

// Input:
// ["Twitter", "postTweet", [1, 10], "postTweet", [2, 20], "getNewsFeed", [1], "getNewsFeed", [2], "follow", [1, 2], "getNewsFeed", [1], "getNewsFeed", [2], "unfollow", [1, 2], "getNewsFeed", [1]]

// Output:
// [null, null, null, [10], [20], null, [20, 10], [20], null, [10]]

// Explanation:
// Twitter twitter = new Twitter();
// twitter.postTweet(1, 10); // User 1 posts a new tweet with id = 10.
// twitter.postTweet(2, 20); // User 2 posts a new tweet with id = 20.
// twitter.getNewsFeed(1);   // User 1's news feed should only contain their own tweets -> [10].
// twitter.getNewsFeed(2);   // User 2's news feed should only contain their own tweets -> [20].
// twitter.follow(1, 2);     // User 1 follows user 2.
// twitter.getNewsFeed(1);   // User 1's news feed should contain both tweets from user 1 and user 2 -> [20, 10].
// twitter.getNewsFeed(2);   // User 2's news feed should still only contain their own tweets -> [20].
// twitter.unfollow(1, 2);   // User 1 unfollows user 2.
// twitter.getNewsFeed(1);   // User 1's news feed should only contain their own tweets -> [10].

// Constraints:
// 1 <= userId, followerId, followeeId <= 500
// 0 <= tweetId <= 10^4
// All the tweets have unique IDs.
// At most 3 * 10^4 calls will be made to postTweet, getNewsFeed, follow, and unfollow.
// A user cannot follow themself.

// Recommended Time & Space Complexity
// You should aim for a solution with O(nlogn) time for each getNewsFeed() function call, O(1) time for the remaining methods, and O((N * m) + (N * M) + n) space, where n is the number of followeeIds associated with the userId, m is the maximum number of tweets by any user, N is the total number of userIds, and M is the maximum number of followees for any user.

////////////////////////////////////////////////////////////////////

use std::collections::{BinaryHeap, HashMap, HashSet};

struct Tweet {
    id: i32,
    timestamp: u64,
}

struct Twitter {
    clock: u64,
    tweets: HashMap<i32, Vec<Tweet>>,
    following: HashMap<i32, HashSet<i32>>,
}

impl Twitter {
    pub fn new() -> Self {
        Self {
            clock: 0,
            tweets: HashMap::new(),
            following: HashMap::new(),
        }
    }

    pub fn post_tweet(&mut self, user_id: i32, tweet_id: i32) {
        self.clock += 1;

        self.tweets.entry(user_id).or_default().push(Tweet {
            id: tweet_id,
            timestamp: self.clock,
        });
    }

    pub fn get_news_feed(&mut self, user_id: i32) -> Vec<i32> {
        // (timestamp, author, index in author's tweet history)
        let mut heap = BinaryHeap::new();

        let authors = std::iter::once(&user_id).chain(
            self.following
                .get(&user_id)
                .into_iter()
                .flat_map(|users| users.iter()),
        );

        for &author in authors {
            if let Some(history) = self.tweets.get(&author) {
                if let Some(index) = history.len().checked_sub(1) {
                    heap.push((history[index].timestamp, author, index));
                }
            }
        }

        let mut feed = Vec::with_capacity(10);

        while feed.len() < 10 {
            let Some((_, author, index)) = heap.pop() else {
                break;
            };

            let history = &self.tweets[&author];
            feed.push(history[index].id);

            if index > 0 {
                let previous = index - 1;
                heap.push((
                    history[previous].timestamp,
                    author,
                    previous,
                ));
            }
        }

        feed
    }

    pub fn follow(&mut self, follower_id: i32, followee_id: i32) {
        if follower_id != followee_id {
            self.following
                .entry(follower_id)
                .or_default()
                .insert(followee_id);
        }
    }

    pub fn unfollow(&mut self, follower_id: i32, followee_id: i32) {
        if let Some(users) = self.following.get_mut(&follower_id) {
            users.remove(&followee_id);
        }
    }
}