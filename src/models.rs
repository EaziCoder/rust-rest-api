use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errors::ApiError;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")] // Serialize as "todo", "inprogress", "completed"
pub enum Status {
    Todo,
    InProgress,
    Completed,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: String,
    pub description: String,
    pub status: Status,
}

impl Task {
    pub fn new(description: String) -> Result<Self, ApiError> {
        // Validate before creating
        crate::validation::validate_description(&description)?;

        Ok(Task {
            id: Uuid::new_v4().to_string(), // Generate Unique ID
            description: description.trim().to_string(),
            status: Status::Todo,
        })
    }
}

// The data we receive when creating a task
#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub description: String,
}

// The data we receive when updating a task
#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub status: Status,
}
