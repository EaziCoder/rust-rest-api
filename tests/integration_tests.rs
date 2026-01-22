#![allow(unused_imports)]
use actix_web::{App, test, web};
use rust_rest_api::{handlers, models::CreateTaskRequest, state};
use serde_json::json;
use std::sync::{Arc, Mutex};

// ✅ Helper to create fresh in-memory state
fn create_test_state() -> state::AppState {
    Arc::new(Mutex::new(Vec::new())) // Fresh in-memory state
}

// Test 1: Health Check
#[actix_web::test]
async fn test_health_check() {
    let app =
        test::init_service(App::new().route("/health", web::get().to(handlers::health_check)))
            .await;

    let req = test::TestRequest::get().uri("/health").to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["status"], "healthy");
}

// Test 2: Get Tasks (Empty List)
#[actix_web::test]
async fn test_get_tasks_empty() {
    let app_state = create_test_state(); // ✅ Fresh state, not from file

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(app_state))
            .route("/tasks", web::get().to(handlers::get_tasks)),
    )
    .await;

    let req = test::TestRequest::get().uri("/tasks").to_request();

    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());

    let body: Vec<serde_json::Value> = test::read_body_json(resp).await;
    assert_eq!(
        body.len(),
        0,
        "Expected empty task list, got {} tasks",
        body.len()
    );
}

// Test 3: Create Task
#[actix_web::test]
async fn test_create_task() {
    let app_state = create_test_state();

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(app_state))
            .route("/tasks", web::post().to(handlers::create_task)),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/tasks")
        .set_json(json!({
            "description": "Test task"
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 201);

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["description"], "Test task");
    assert_eq!(body["status"], "todo");
    assert!(body["id"].is_string());
}

// Test 4: Create Task with Empty Description
#[actix_web::test]
async fn test_create_task_empty_description() {
    let app_state = create_test_state();

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(app_state))
            .route("/tasks", web::post().to(handlers::create_task)),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/tasks")
        .set_json(json!({
            "description": ""
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 400);
}

// Test 5: Get Specific Task (Not Found)
#[actix_web::test]
async fn test_get_task_not_found() {
    let app_state = create_test_state();

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(app_state))
            .route("/tasks/{id}", web::get().to(handlers::get_task)),
    )
    .await;

    let fake_id = "550e8400-e29b-41d4-a716-446655440000";
    let req = test::TestRequest::get()
        .uri(&format!("/tasks/{}", fake_id))
        .to_request();

    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 404);
}

// Test 6: Full CRUD Flow
#[actix_web::test]
async fn test_full_crud_flow() {
    let app_state = create_test_state();

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(app_state))
            .route("/tasks", web::get().to(handlers::get_tasks))
            .route("/tasks", web::post().to(handlers::create_task))
            .route("/tasks/{id}", web::get().to(handlers::get_task))
            .route("/tasks/{id}", web::put().to(handlers::update_task))
            .route("/tasks/{id}", web::delete().to(handlers::delete_task)),
    )
    .await;

    // 1. Create a task
    let create_req = test::TestRequest::post()
        .uri("/tasks")
        .set_json(json!({
            "description": "Buy milk"
        }))
        .to_request();

    let create_resp = test::call_service(&app, create_req).await;
    assert_eq!(create_resp.status(), 201, "Failed to create task");

    let created_task: serde_json::Value = test::read_body_json(create_resp).await;
    let task_id = created_task["id"].as_str().unwrap();

    // 2. Get the task
    let get_req = test::TestRequest::get()
        .uri(&format!("/tasks/{}", task_id))
        .to_request();

    let get_resp = test::call_service(&app, get_req).await;
    assert!(get_resp.status().is_success(), "Failed to get task");

    let fetched_task: serde_json::Value = test::read_body_json(get_resp).await;
    assert_eq!(fetched_task["description"], "Buy milk");

    // 3. Update the task
    let update_req = test::TestRequest::put()
        .uri(&format!("/tasks/{}", task_id))
        .set_json(json!({
            "status": "inprogress"  // ✅ FIXED: Use lowercase without hyphen
        }))
        .to_request();

    let update_resp = test::call_service(&app, update_req).await;

    // Save the status BEFORE consuming update_resp
    let status = update_resp.status();

    if !status.is_success() {
        // Now we can move update_resp here
        let body: serde_json::Value = test::read_body_json(update_resp).await;
        panic!("Update failed with status {}: {:?}", status, body);
    }

    assert!(status.is_success(), "Failed to update task");

    let updated_task: serde_json::Value = test::read_body_json(update_resp).await;
    assert_eq!(updated_task["status"], "inprogress");

    // 4. Delete the task
    let delete_req = test::TestRequest::delete()
        .uri(&format!("/tasks/{}", task_id))
        .to_request();

    let delete_resp = test::call_service(&app, delete_req).await;
    assert_eq!(delete_resp.status(), 204, "Failed to delete task");

    // 5. Verify it's gone
    let verify_req = test::TestRequest::get()
        .uri(&format!("/tasks/{}", task_id))
        .to_request();

    let verify_resp = test::call_service(&app, verify_req).await;
    assert_eq!(verify_resp.status(), 404, "Task should be deleted");
}
