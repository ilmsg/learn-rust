use askama::Template;
use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};
use std::sync::{Arc, Mutex};

use crate::models::task::{CreateTaskForm, Task};

pub type AppState = Arc<Mutex<Vec<Task>>>;

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    page_title: String,
    tasks: Vec<Task>,
}

struct HtmlTemplate<T>(T);

impl<T> IntoResponse for HtmlTemplate<T>
where
    T: Template,
{
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template: {}", err),
            )
                .into_response(),
        }
    }
}

// [GET] /
pub async fn index(State(state): State<AppState>) -> impl IntoResponse {
    let tasks = state.lock().unwrap().clone();
    let template = IndexTemplate {
        page_title: "ระบบจัดการงาน (Rust + Axum MVC)".to_string(),
        tasks,
    };
    HtmlTemplate(template)
}

// [POST] /tasks
pub async fn create_task(
    State(state): State<AppState>,
    Form(payload): Form<CreateTaskForm>,
) -> impl IntoResponse {
    let mut tasks = state.lock().unwrap();
    let new_id = tasks.len() + 1;
    tasks.push(Task {
        id: new_id,
        title: payload.title,
        completed: false,
    });

    Redirect::to("/")
}
