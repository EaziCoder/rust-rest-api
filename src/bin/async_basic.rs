use tokio::time;

// This simulates a slow operation (like a database query)
async fn fetch_data(id: u32) -> String {
    // Simulate delay (in real life, this would be a network call)
    time::sleep(time::Duration::from_secs(1)).await;
    format!("Data for ID: {}", id)
}

// Async functions return Futures
// .await "pauses" until the Future is ready
async fn do_work() {
    println!("Starting work...");

    // This waits 1 second, but doesn't block other tasks
    let result = fetch_data(42).await;

    println!("Got: {}", result);
}

// The main async function
#[tokio::main]
// This macro sets up the async runtime
async fn main() {
    println!("--- Example 1: Sequential ---");

    // These run one after another (2 seconds total)
    do_work().await;
    do_work().await;

    println!("\n--- Example 2: Concurrent ---");

    // These run at the same time (1 second total)
    let task1 = tokio::spawn(fetch_data(1));
    let task2 = tokio::spawn(fetch_data(2));

    let result1 = task1.await.unwrap();
    let result2 = task2.await.unwrap();

    println!("Results: {} and {}", result1, result2);
}
