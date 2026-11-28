mod controllers;
mod models;

use axum::{
    Router,
    routing::{get, post},
};
use controllers::task_controller::{AppState, create_task, index};
use models::task::Task;
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() {
    let shared_state: AppState = Arc::new(Mutex::new(vec![
        Task {
            id: 1,
            title: "เรียนรู้โครงสร้าง Rust Axum".to_string(),
            completed: true,
        },
        Task {
            id: 2,
            title: "เชื่อมต่อฐานข้อมูลจริง".to_string(),
            completed: true,
        },
    ]));

    let app = Router::new()
        .route("/", get(index))
        .route("/tasks", post(create_task))
        .with_state(shared_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server กำลังทำงานที่ http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
