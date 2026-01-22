#![allow(unused_imports)]
use crate::state::save_state;
use crate::{errors::ApiError, models::*, state::AppState};
use actix_web::{HttpResponse, Result, web};
use log::{error, info, warn};

#[allow(unused_variables)]
// Helper to save after modification
fn auto_save(state: &AppState) {
    // Don't save to file during tests
    #[cfg(not(test))]
    {
        if let Err(error) = save_state(state) {
            error!("⚠ Failed to save tasks: {}", error);
        }
    }
}

// GET /health - Health check endpoint
pub async fn health_check() -> Result<HttpResponse> {
    info!("Health check called");
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy"
    })))
}

// Get /tasks - Get all tasks
pub async fn get_tasks(state: web::Data<AppState>) -> Result<HttpResponse> {
    // Lock the mutex to access the tasks
    let tasks = state.lock().unwrap();
    let count = tasks.len();
    drop(tasks);

    info!("Fetched {} tasks", count);

    // Return all tasks as JSON
    let tasks = state.lock().unwrap();
    Ok(HttpResponse::Ok().json(&*tasks))
}

// GET /tasks/{id} - Get a specific task
pub async fn get_task(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    let task_id = path.into_inner();

    info!("Fetching task with ID: {}", task_id);

    // Validate task ID format
    crate::validation::validate_task_id(&task_id)?;

    let tasks = state.lock().unwrap();

    // Find the task with matching ID
    let task = tasks.iter().find(|t| t.id == task_id).ok_or_else(|| {
        warn!("Task not found: {}", task_id);
        ApiError::NotFound
    })?;

    info!("Successfully fetched task: {}", task_id);
    Ok(HttpResponse::Ok().json(task))
}

// POST /tasks - Create a new task
pub async fn create_task(
    state: web::Data<AppState>,
    body: web::Json<CreateTaskRequest>, // Automatically parses JSON
) -> Result<HttpResponse, ApiError> {
    info!("Creating new task: {}", body.description);

    let new_task = Task::new(body.description.clone())?;

    // Lock and add the task
    let mut tasks = state.lock().unwrap();
    tasks.push(new_task.clone());
    drop(tasks); // Release the lock before saving

    auto_save(&state); // save after creating

    // Return 201 Created with the new task
    Ok(HttpResponse::Created().json(new_task))
}

pub async fn update_task(
    state: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<UpdateTaskRequest>,
) -> Result<HttpResponse, ApiError> {
    let task_id = path.into_inner();

    info!("Updating task {} to status: {:?}", task_id, body.status);

    // Validate task ID format
    crate::validation::validate_task_id(&task_id)?;

    let updated_task = {
        let mut tasks = state.lock().unwrap();

        // Find and update the task
        let task = tasks.iter_mut().find(|t| t.id == task_id).ok_or_else(|| {
            warn!("Cannot update - task not found: {}", task_id);
            ApiError::NotFound
        })?;

        task.status = body.status.clone();
        task.clone()
    }; // Lock is released here

    auto_save(&state);

    info!("Task {} updated successfully", task_id);
    Ok(HttpResponse::Ok().json(updated_task))
}

// DELETE /tasks{id} - Delete a task
pub async fn delete_task(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    let task_id = path.into_inner();

    info!("Deleting task: {}", task_id);

    // Validate task ID format
    crate::validation::validate_task_id(&task_id)?;

    {
        let mut tasks = state.lock().unwrap();

        // Find the index of the task
        let index = tasks.iter().position(|t| t.id == task_id).ok_or_else(|| {
            warn!("Cannot delete - task not found: {}", task_id);
            ApiError::NotFound
        })?;

        tasks.remove(index);
    } // Lock is released here

    auto_save(&state); // Save after deleting

    // 204 No Content (successful deletion, no body)
    info!("Task {} deleted successfully", task_id);
    Ok(HttpResponse::NoContent().finish())
}
