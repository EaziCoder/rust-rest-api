use crate::models::Task;
use log::info;
use std::fs;
use std::path::Path;
use thiserror::Error;
const STORAGE_FILE: &str = "tasks.json";

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("Failed to read file: {0}")]
    ReadError(#[from] std::io::Error),

    #[error("Failed to parse JSON: {0}")]
    ParseError(#[from] serde_json::Error),
}

// Save tasks to file
pub fn save_tasks(tasks: &[Task]) -> Result<(), StorageError> {
    info!("Writing {} tasks to {}", tasks.len(), STORAGE_FILE);

    let json = serde_json::to_string_pretty(tasks)?;
    fs::write(STORAGE_FILE, json)?;

    info!("Successfully saved tasks to {}", STORAGE_FILE);
    Ok(())
}

// Load tasks from file
pub fn load_tasks() -> Result<Vec<Task>, StorageError> {
    // Check if file exists
    if !Path::new(STORAGE_FILE).exists() {
        info!("No storage file found, starting fresh");
        return Ok(Vec::new()); // Return empty vec if no file
    }

    info!("Loading tasks from {}", STORAGE_FILE);

    let json = fs::read_to_string(STORAGE_FILE)?;
    let tasks: Vec<Task> = serde_json::from_str(&json)?;

    info!("Sucessfully loaded {} tasks", tasks.len());
    Ok(tasks)
}
