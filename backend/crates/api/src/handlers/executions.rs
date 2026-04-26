use axum::{extract::{Path, State}, Json};
use serde_json::{json, Value};
use uuid::Uuid;
use crate::{state::AppState, errors::ApiError};
use db::queries::executions;

pub async fn list(
    State(state): State<AppState>,
) -> Result<Json<Value>, ApiError> {
    // TODO: get workspace_id from JWT
    let workspace_id = Uuid::nil();
    let rows = executions::find_by_workspace(&state.db, workspace_id, 50)
        .await.map_err(ApiError::Internal)?;
    Ok(Json(json!({ "executions": rows.len() })))
}

pub async fn get(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({ "id": id, "message": "detail coming soon" })))
}
