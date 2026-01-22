use actix_web::{App, HttpServer, web};
use rust_rest_api::handlers::{
    create_task, delete_task, get_task, get_tasks, health_check, update_task,
};
use rust_rest_api::state::create_initial_state;
use std::io;

#[actix_web::main] // Sets up the async runtime (like #[tokio::main])
async fn main() -> io::Result<()> {
    // Initialize logger
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let app_state = create_initial_state();

    println!("Server starting on http://localhost:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(app_state.clone())) // Share state with all handlers
            .route("/health", web::get().to(health_check))
            .route("/tasks", web::get().to(get_tasks))
            .route("/tasks", web::post().to(create_task))
            .route("/tasks/{id}", web::get().to(get_task))
            .route("/tasks/{id}", web::put().to(update_task))
            .route("/tasks/{id}", web::delete().to(delete_task))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
