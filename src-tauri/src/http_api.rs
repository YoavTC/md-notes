//! HTTP API for remote note creation via REST.
//! Exposes a single endpoint: POST /api/notes to create new notes.
//! Designed for Tailscale private network access from automations/scripts.

use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::AppHandle;
use tower_http::cors::{Any, CorsLayer};

use crate::notes;

#[derive(Deserialize)]
pub struct CreateNoteRequest {
    /// Markdown content for the new note
    pub content: String,
}

#[derive(Serialize)]
pub struct CreateNoteResponse {
    /// UUID of the newly created note
    pub id: String,
}

/// Start the HTTP API server on the given port.
/// Runs indefinitely in a spawned tokio task.
pub async fn start_server(app: AppHandle, port: u16) {
    let app_state = Arc::new(app);

    let cors = CorsLayer::permissive()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app_router = Router::new()
        .route("/api/notes", post(create_note_handler))
        .layer(cors)
        .with_state(app_state);

    let listener = match tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to bind HTTP server to port {}: {}", port, e);
            return;
        }
    };

    eprintln!("HTTP API listening on 0.0.0.0:{}", port);

    if let Err(e) = axum::serve(listener, app_router).await {
        eprintln!("HTTP server error: {}", e);
    }
}

/// POST /api/notes - Create a new note with the given content.
async fn create_note_handler(
    State(app): State<Arc<AppHandle>>,
    Json(req): Json<CreateNoteRequest>,
) -> Result<(StatusCode, Json<CreateNoteResponse>), CreateNoteError> {
    // Call the existing new_note function from notes module
    let id = notes::new_note(app.as_ref(), &req.content)
        .map_err(|e| CreateNoteError::InternalError(e))?;

    Ok((StatusCode::CREATED, Json(CreateNoteResponse { id })))
}

/// Error response for note creation
#[derive(Debug)]
enum CreateNoteError {
    InternalError(String),
}

impl IntoResponse for CreateNoteError {
    fn into_response(self) -> axum::response::Response {
        match self {
            CreateNoteError::InternalError(msg) => {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": msg })),
                )
                    .into_response()
            }
        }
    }
}
