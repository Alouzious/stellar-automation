use axum::{extract::{Path, State, Query}, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;
use crate::{state::AppState, errors::ApiError};
use db::queries::rules;

#[derive(Deserialize)]
pub struct CreateRuleRequest {
    pub workspace_id: Uuid,
    pub wallet_id: Uuid,
    pub name: String,
    pub trigger_type: String,
    pub condition: Value,
    pub action: Value,
    pub cooldown_secs: Option<i32>,
}

#[derive(Deserialize)]
pub struct ListQuery {
    pub workspace_id: Option<Uuid>,
}

pub async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateRuleRequest>,
) -> Result<Json<Value>, ApiError> {
    let rule = rules::create(
        &state.db,
        body.workspace_id,
        body.wallet_id,
        &body.name,
        &body.trigger_type,
        &body.condition,
        &body.action,
        body.cooldown_secs.unwrap_or(300),
    ).await.map_err(ApiError::Internal)?;

    Ok(Json(json!({
        "id": rule.id,
        "name": rule.name,
        "trigger_type": rule.trigger_type,
        "condition": rule.condition_jsonb,
        "action": rule.action_jsonb,
        "status": rule.status,
        "cooldown_secs": rule.cooldown_secs,
        "created_at": rule.created_at,
    })))
}

pub async fn list(
    State(state): State<AppState>,
    Query(params): Query<ListQuery>,
) -> Result<Json<Value>, ApiError> {
    let workspace_id = params.workspace_id.unwrap_or(Uuid::nil());
    if workspace_id == Uuid::nil() {
        return Ok(Json(json!({ "rules": [] })))
    }
    let rows = rules::find_by_workspace(&state.db, workspace_id)
        .await.map_err(ApiError::Internal)?;

    let rules_json: Vec<Value> = rows.iter().map(|r| json!({
        "id": r.id,
        "name": r.name,
        "trigger_type": r.trigger_type,
        "condition": r.condition_jsonb,
        "action": r.action_jsonb,
        "status": r.status,
        "cooldown_secs": r.cooldown_secs,
        "created_at": r.created_at,
    })).collect();

    Ok(Json(json!({ "rules": rules_json })))
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let rule = rules::find_by_id(&state.db, id)
        .await.map_err(ApiError::Internal)?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(json!({
        "id": rule.id,
        "name": rule.name,
        "trigger_type": rule.trigger_type,
        "condition": rule.condition_jsonb,
        "action": rule.action_jsonb,
        "status": rule.status,
        "cooldown_secs": rule.cooldown_secs,
    })))
}

pub async fn update(Path(_id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({ "message": "update coming soon" })))
}

pub async fn remove(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    rules::delete(&state.db, id)
        .await.map_err(ApiError::Internal)?;
    Ok(Json(json!({ "deleted": true })))
}

pub async fn pause(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    rules::update_status(&state.db, id, "paused")
        .await.map_err(ApiError::Internal)?;
    Ok(Json(json!({ "status": "paused" })))
}

pub async fn resume(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    rules::update_status(&state.db, id, "active")
        .await.map_err(ApiError::Internal)?;
    Ok(Json(json!({ "status": "active" })))
}

pub async fn test_rule(Path(_id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({ "message": "dry-run coming soon" })))
}
