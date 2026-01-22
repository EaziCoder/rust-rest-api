use crate::models::Task;
use crate::storage;
use log::{info, warn};
use std::sync::{Arc, Mutex};

// Type alias to make it easier to read
pub type AppState = Arc<Mutex<Vec<Task>>>;

pub fn create_initial_state() -> AppState {
    // Arc = Atomic Reference Counted (safe to share between threads)
    // Mutex = Mutual Exclusion (lock for safe access)

    // Try to load existing tasks
    let tasks = storage::load_tasks().unwrap_or_else(|error| {
        warn!(
            "⚠ Could not load tasks: {}. Starting with empty list.",
            error
        );
        Vec::new()
    });

    info!("Loaded {} task(s) from storage", tasks.len());

    Arc::new(Mutex::new(tasks))
}

// Save current state to file
pub fn save_state(state: &AppState) -> Result<(), storage::StorageError> {
    let tasks = state.lock().unwrap();
    info!("Saving {} task(s) to storage", tasks.len());
    storage::save_tasks(&tasks)
}
