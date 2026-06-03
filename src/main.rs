use std::sync::{Arc, Mutex};
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
use std::thread;
use std::time::{Duration, Instant};
use rand::Rng;

// Represents a player waiting in matchmaking
#[derive(Clone)]
struct Player {
    id: u64,
    rating: u32,
    join_time: Instant,
}

// Represents a completed 5v5 match
struct Match {
    team_a: Vec<Player>,
    team_b: Vec<Player>,
}

// Stores matchmaking statistics
struct Metrics {
    matches_created: AtomicU64,
}

// Shared player pool accessed by multiple threads
type PlayerPool = Arc<Mutex<Vec<Player>>>;


// Add a new player into the waiting pool
fn add_player(
    pool: &PlayerPool,
    id: u64,
    rating: u32,
) {
    let mut players = pool.lock().unwrap();

    players.push(Player {
        id,
        rating,
        join_time: Instant::now(),
    });
}

// Print all players currently waiting
fn print_players(pool: &PlayerPool) {
    let players = pool.lock().unwrap();

    println!("Players in pool: {}", players.len());

    for p in players.iter() {
        println!(
            "Player {} | Rating {}",
            p.id,
            p.rating
        );
    }
}
fn get_allowed_rating_diff(
    wait_seconds: u64,
) -> u32 {

    if wait_seconds >= 30 {
        400
    } else if wait_seconds >= 20 {
        300
    } else if wait_seconds >= 10 {
        200
    } else {
        100
    }
}

fn balance_teams(
    players: &[Player],
) -> Match {

    let mut best_diff = u32::MAX;

    let mut best_team_a = Vec::new();
    let mut best_team_b = Vec::new();

    for mask in 0u16..(1u16 << 10) {

        if mask.count_ones() != 5 {
            continue;
        }

        let mut team_a = Vec::new();
        let mut team_b = Vec::new();

        let mut sum_a = 0;
        let mut sum_b = 0;

        for i in 0..10 {

            if (mask & (1 << i)) != 0 {

                team_a.push(
                    players[i].clone()
                );

                sum_a +=
                    players[i].rating;

            } else {

                team_b.push(
                    players[i].clone()
                );

                sum_b +=
                    players[i].rating;
            }
        }

        let diff =
            sum_a.abs_diff(sum_b);

        if diff < best_diff {

            best_diff = diff;

            best_team_a = team_a;
            best_team_b = team_b;
        }
    }

    Match {
        team_a: best_team_a,
        team_b: best_team_b,
    }
}
fn team_rating_sum(team: &[Player]) -> u32 {
    team.iter().map(|p| p.rating).sum()
}
// Create a match if at least 10 players are available
fn create_match(
    pool: &PlayerPool,
    metrics: &Metrics,
) {

    let mut players = pool.lock().unwrap();

    if players.len() < 10 {
        return;
    }

    // Sort players by rating
    players.sort_by_key(|p| p.rating);

    let mut match_start = None;

    // Find first valid window of 10 players
    for i in 0..=(players.len() - 10) {

        let min_rating = players[i].rating;
        let max_rating = players[i + 9].rating;

       let oldest_wait = players[i]
    .join_time
    .elapsed()
    .as_secs();

let allowed_diff =
    get_allowed_rating_diff(
        oldest_wait
    );

if max_rating - min_rating
    <= allowed_diff
        {
            match_start = Some(i);
            break;
        }
    }

    let start = match match_start {
        Some(index) => index,
        None => {
            println!(
                "No balanced group of 10 players found."
            );
            return;
        }
    };

    let matched_players: Vec<Player> =
        players.drain(start..start + 10)
               .collect();
    let balanced_match =
    balance_teams(
        &matched_players
    );

    println!(
    "Team A Size: {}",
    balanced_match.team_a.len()
);

println!(
    "Team B Size: {}",
    balanced_match.team_b.len()
);

let team_a_sum =
    team_rating_sum(
        &balanced_match.team_a
    );

let team_b_sum =
    team_rating_sum(
        &balanced_match.team_b
    );

println!(
    "Team A Rating Sum: {}",
    team_a_sum
);

println!(
    "Team B Rating Sum: {}",
    team_b_sum
);

println!(
    "Rating Difference: {}",
    team_a_sum.abs_diff(team_b_sum)
);

    println!(
        "\nMatch created!"
    );

    println!(
        "Rating Range: {} - {}",
        matched_players.first().unwrap().rating,
        matched_players.last().unwrap().rating
    );

    println!(
        "Players remaining: {}",
        players.len()
    );
    metrics.matches_created.fetch_add(
    1,
    Ordering::Relaxed,
);
}

// Background matchmaking worker
fn matchmaking_worker(
    pool: PlayerPool,
    metrics: Arc<Metrics>,
) {
    loop {
      create_match(
    &pool,
    &metrics,
);

        thread::sleep(
           Duration::from_millis(50)
        );
    }
}

fn simulate_players(
    pool: PlayerPool,
) {

    let mut handles = Vec::new();

    for thread_id in 0..10 {

        let pool_clone =
            Arc::clone(&pool);

        let handle =
            thread::spawn(move || {

                let mut rng =
                    rand::thread_rng();

                for i in 0..100 {

                    let rating =
                        rng.gen_range(
                            800..2500
                        );

                    let player_id =
                        (thread_id * 100 + i)
                        as u64;

                    add_player(
                        &pool_clone,
                        player_id,
                        rating,
                    );
                }

            });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}

fn main() {
    // Shared matchmaking pool
    let pool: PlayerPool =
        Arc::new(Mutex::new(Vec::new()));
    let metrics =
    Arc::new(Metrics {
        matches_created:
            AtomicU64::new(0),
    });

let start =
    Instant::now();

simulate_players(
    Arc::clone(&pool)
);

println!(
    "1000 players added."
);

    println!("Players added successfully.\n");

    print_players(&pool);

    // Spawn matchmaking worker thread

for worker_id in 1..=4 {

    let worker_pool =
        Arc::clone(&pool);

    let worker_metrics =
        Arc::clone(&metrics);

    thread::spawn(move || {

        println!(
            "Worker {} started",
            worker_id
        );

        matchmaking_worker(
            worker_pool,
            worker_metrics,
        );

    });
}

    // Allow worker to run for a few seconds
  thread::sleep(
    Duration::from_secs(10)
);

    println!("\nAfter matchmaking:\n");
    println!(
    "\nMatches Created: {}",
    metrics.matches_created.load(
        Ordering::Relaxed
    )
);
   println!(
    "Execution Time: {:?}",
    start.elapsed()
);
    print_players(&pool);
}