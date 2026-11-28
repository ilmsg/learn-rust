mod controllers;
mod models;

use axum::{
    Router,
    routing::{get, post},
};
use controllers::task_controller::{AppState, SharedState, create_task, index};
use models::task::Task;
use std::sync::{Arc, Mutex};
use tera::Tera;

#[tokio::main]
async fn main() {
    let mut tera = Tera::default();
    if let Err(e) = tera.load_from_glob("templates/**/*.html") {
        println!("เกิดข้อผิดพลาดในการโหลด Template: {}", e);
        std::process::exit(1);
    };

    let shared_state: SharedState = Arc::new(AppState {
        tasks: Mutex::new(vec![
            Task {
                id: 1,
                title: "เรียนรู้โครงสร้าง Rust Axum + Tera".to_string(),
                completed: true,
            },
            Task {
                id: 2,
                title: "ทดสอบ Template Inheritance".to_string(),
                completed: true,
            },
        ]),
        tera,
    });

    let app = Router::new()
        .route("/", get(index))
        .route("/tasks", post(create_task))
        .with_state(shared_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Server กำลังทำงานที่ http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
