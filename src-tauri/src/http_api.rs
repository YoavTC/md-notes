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
use tauri::{AppHandle, Manager};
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

#[derive(Serialize)]
pub struct MonitorInfo {
    pub index: usize,
    pub name: String,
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
        .route("/api/monitors", axum::routing::get(get_monitors_handler))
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
    // Get the API display and color settings from app settings
    let (display_mode, note_color) = {
        let state = app.state::<crate::AppState>();
        let store = state.store.lock().unwrap();
        let settings = store.settings();
        (settings.api_note_display.clone(), settings.api_note_color.clone())
    };
    
    // Create note with custom display behavior and color
    let id = notes::new_note_with_display(app.as_ref(), &req.content, &display_mode, &note_color)
        .map_err(|e| CreateNoteError::InternalError(e))?;

    Ok((StatusCode::CREATED, Json(CreateNoteResponse { id })))
}

/// GET /api/monitors - List available monitors for API note placement.
async fn get_monitors_handler(
    State(app): State<Arc<AppHandle>>,
) -> Json<Vec<MonitorInfo>> {
    // Get monitors from the manager window, or create a temporary one to query
    let monitors = if let Some(manager) = app.get_webview_window("manager") {
        manager
            .available_monitors()
            .unwrap_or_default()
            .into_iter()
            .enumerate()
            .map(|(i, _)| MonitorInfo {
                index: i,
                name: format!("Monitor {}", i + 1),
            })
            .collect()
    } else {
        // If no window exists yet, return empty list
        vec![]
    };

    Json(monitors)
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
