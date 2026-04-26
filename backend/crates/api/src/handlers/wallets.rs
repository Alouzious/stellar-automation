use axum::{extract::{Path, State}, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;
use crate::{state::AppState, errors::ApiError};
use db::queries::wallets;

#[derive(Deserialize)]
pub struct CreateWalletRequest {
    pub workspace_id: Uuid,
    pub public_key: String,
    pub kind: Option<String>,
    pub network: Option<String>,
}

pub async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateWalletRequest>,
) -> Result<Json<Value>, ApiError> {
    let wallet = wallets::create(
        &state.db,
        body.workspace_id,
        &body.public_key,
        body.kind.as_deref().unwrap_or("primary"),
        body.network.as_deref().unwrap_or("testnet"),
    ).await.map_err(ApiError::Internal)?;

    Ok(Json(json!({
        "id": wallet.id,
        "workspace_id": wallet.workspace_id,
        "public_key": wallet.public_key,
        "kind": wallet.kind,
        "network": wallet.network,
        "status": wallet.status,
        "created_at": wallet.created_at,
    })))
}

pub async fn list(
    State(state): State<AppState>,
) -> Result<Json<Value>, ApiError> {
    // TODO: get workspace_id from JWT claims
    let workspace_id = Uuid::nil();
    let rows = wallets::find_by_workspace(&state.db, workspace_id)
        .await.map_err(ApiError::Internal)?;
    Ok(Json(json!({ "wallets": rows.len() })))
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let wallet = wallets::find_by_id(&state.db, id)
        .await.map_err(ApiError::Internal)?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(json!({
        "id": wallet.id,
        "public_key": wallet.public_key,
        "kind": wallet.kind,
        "network": wallet.network,
        "status": wallet.status,
    })))
}

pub async fn balance(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let balance = wallets::get_balance(&state.db, id)
        .await.map_err(ApiError::Internal)?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(json!({
        "wallet_id": balance.wallet_id,
        "available_xlm": balance.available_xlm.to_string(),
        "reserve_floor_xlm": balance.reserve_floor_xlm.to_string(),
        "target_reserve_xlm": balance.target_reserve_xlm.to_string(),
        "last_synced_at": balance.last_synced_at,
    })))
}
