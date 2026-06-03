5v5 Real-Time Competitive Matchmaker
Overview

This project implements a high-performance, thread-safe 5v5 matchmaking engine in Rust.

The system maintains an in-memory pool of waiting players and continuously forms balanced matches while optimizing for:

Low matchmaking latency
High match quality
Thread-safe concurrent processing
Team balance
Scalability under heavy load

The implementation addresses all engineering challenges specified in the assignment.


Architecture

   Producer Threads
        |
        v
Shared Player Pool
Arc<Mutex<Vec<Player>>>
        |
        v
+-------------------+
| Worker Threads    |
| W1 W2 W3 W4       |
+-------------------+
        |
        v
Matchmaking Engine
        |
        v
Team Balancing
(Bitmask Search)
        |
        v
Match Created
        |
        v
Metrics (AtomicU64)

Data Structures

struct Player {
    id: u64,
    rating: u32,
    join_time: Instant,
}

Stores:

Unique player ID
Skill rating
Queue join timestamp

Match

struct Match {
    team_a: Vec<Player>,
    team_b: Vec<Player>,
}

Represents a completed 5v5 match.

Metrics

struct Metrics {
    matches_created: AtomicU64,
}
Tracks system performance without introducing lock contention.

Thread-Safe State Management

The player pool is shared between multiple threads using:
Arc<Mutex<Vec<Player>>>

Why Arc?

Allows multiple worker threads to safely share ownership of the player pool.

Why Mutex?

Ensures only one worker can modify the queue at a time.

This prevents:

Duplicate matches
Race conditions
Double player assignment

Matchmaking Algorithm
Step 1: Skill-Based Grouping

Players are sorted by rating.
players.sort_by_key(|p| p.rating);

A sliding window of 10 players is scanned.

The system searches for the first valid group where:
max_rating - min_rating <= allowed_difference

This balances:

Match quality
Matchmaking speed

Time-Based Constraint Relaxation

A strict rating range can leave extreme-skill players waiting indefinitely.

To solve this, the acceptable rating difference expands as wait time increases.

| Wait Time | Allowed Difference |
| --------- | ------------------ |
| < 10 sec  | 100                |
| 10+ sec   | 200                |
| 20+ sec   | 300                |
| 30+ sec   | 400                |
This guarantees eventual matchmaking while maintaining quality whenever possible.

Atomic Eviction

Once a valid group is found:
players.drain(start..start + 10)
is used to atomically remove matched players from the queue.

This prevents multiple worker threads from selecting the same player.

Team Balance Optimization

Finding 10 compatible players is only half the problem.

The players must be split into two balanced teams.

Approach

A bitmask-based exhaustive search is used.

For 10 players:

10 choose 5 = 252

possible team splits exist.

The algorithm evaluates all valid 5-player combinations and selects the split with the minimum rating difference.

Objective

Minimize:

abs(sum(team_a) - sum(team_b))

This guarantees the most balanced team assignment.

Worker Threads

The system runs:

4 matchmaking worker threads

Each worker continuously:

Scans the player pool
Creates matches
Updates metrics

This simulates a production matchmaking service processing requests concurrently.

Metrics

Metrics are tracked using:

AtomicU64
matches_created.fetch_add(1, Ordering::Relaxed);
Benefits:

Lock-free updates
Minimal overhead
Real-time visibility

Tracked metric:

Total matches created

Time Complexity
Sorting
O(N log N)
where N is the number of waiting players.

Sliding Window Scan
O(N)

Team Balancing

For every match:

10 choose 5 = 252

possible team assignments are evaluated.
Complexity:
O(252)
which is effectively constant time.

Stress Test
Configuration
10 producer threads
100 players per producer
Total Players = 1000
4 matchmaking workers

Player ratings generated randomly:
800 - 2500

Results
Players Added
1000

Matches Created
100

Players Remaining
0

Execution Time
~10 seconds

Team Balance Quality

Most matches achieved:
Rating Difference = 0 or 1
demonstrating highly balanced team formation.

The complete stress test output is included in the repository.

Engineering Trade-offs
Latency vs Match Quality

Smaller rating windows produce better matches but increase wait times.

The implementation balances this trade-off using:

Rating-based grouping
Time-based constraint relaxation

Throughput vs Lock Contention

A shared mutex simplifies correctness while supporting concurrent workers.

For larger production systems, the player pool could be partitioned by skill buckets to reduce contention further.

Future Improvements
Lock-free matchmaking queues
Skill buckets for faster matching
Dynamic worker scaling
Persistent metrics dashboard
Distributed matchmaking across multiple servers

Build & Run
cargo run

Stress Test
cargo run
The stress test successfully matched all 1000 players, producing 100 balanced 5v5 matches with no players remaining in the queue.

The simulator automatically generates 1000 concurrent player requests and processes them using multiple worker threads.