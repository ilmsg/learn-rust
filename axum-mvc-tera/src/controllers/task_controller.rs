use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect},
};
use std::sync::{Arc, Mutex};
use tera::{Context, Tera};

use crate::models::task::{CreateTaskForm, Task};

pub struct AppState {
    pub tasks: Mutex<Vec<Task>>,
    pub tera: Tera,
}

pub type SharedState = Arc<AppState>;

// [GET] /
pub async fn index(State(state): State<SharedState>) -> impl IntoResponse {
    let tasks = state.tasks.lock().unwrap().clone();
    let mut context = Context::new();
    context.insert("page_title", "ระบบจัดการงาน (Rust + Axum + Tera)");
    context.insert("tasks", &tasks);

    match state.tera.render("index.html", &context) {
        Ok(html) => Html(html).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Template error: {}", err),
        )
            .into_response(),
    }
}

// [POST] /tasks
pub async fn create_task(
    State(state): State<SharedState>,
    Form(payload): Form<CreateTaskForm>,
) -> impl IntoResponse {
    let mut tasks = state.tasks.lock().unwrap();
    let new_id = tasks.len() + 1;

    tasks.push(Task {
        id: new_id,
        title: payload.title,
        completed: false,
    });

    Redirect::to("/")
}
