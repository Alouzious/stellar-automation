use axum::{extract::State, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use crate::{state::AppState, errors::ApiError};
use db::queries::{users, workspaces, wallets};

#[derive(Deserialize)]
pub struct ChallengeRequest {
    pub stellar_address: String,
}

#[derive(Deserialize)]
pub struct VerifyRequest {
    pub stellar_address: String,
    pub signature: String,
    pub challenge: String,
}

pub async fn challenge(
    State(_state): State<AppState>,
    Json(body): Json<ChallengeRequest>,
) -> Result<Json<Value>, ApiError> {
    let challenge = format!(
        "stellar-automation:{}:{}",
        body.stellar_address,
        uuid::Uuid::new_v4()
    );
    Ok(Json(json!({ "challenge": challenge })))
}

pub async fn verify(
    State(state): State<AppState>,
    Json(body): Json<VerifyRequest>,
) -> Result<Json<Value>, ApiError> {
    let _ = &body.signature;
    let _ = &body.challenge;

    // 1. Create or find user
    let user = users::create(&state.db, &body.stellar_address, None)
        .await
        .map_err(ApiError::Internal)?;

    // 2. Auto-create default workspace if none exists
    let user_workspaces = workspaces::find_by_owner(&state.db, user.id)
        .await
        .map_err(ApiError::Internal)?;

    let workspace = if user_workspaces.is_empty() {
        workspaces::create(&state.db, user.id, "My Workspace")
            .await
            .map_err(ApiError::Internal)?
    } else {
        user_workspaces.into_iter().next().unwrap()
    };

    // 3. Auto-create default automation wallet if none exists
    let user_wallets = wallets::find_by_workspace(&state.db, workspace.id)
        .await
        .map_err(ApiError::Internal)?;

    let wallet = if user_wallets.is_empty() {
        wallets::create(
            &state.db,
            workspace.id,
            &body.stellar_address,
            "automation",
            "testnet",
        )
        .await
        .map_err(ApiError::Internal)?
    } else {
        user_wallets.into_iter().next().unwrap()
    };

    let token = format!("jwt_placeholder_{}", user.id);

    Ok(Json(json!({
        "token": token,
        "user": {
            "id": user.id,
            "stellar_address": user.stellar_address,
        },
        "workspace": {
            "id": workspace.id,
            "name": workspace.name,
            "plan": workspace.plan,
        },
        "wallet": {
            "id": wallet.id,
            "public_key": wallet.public_key,
            "kind": wallet.kind,
        }
    })))
}

pub async fn me(
    State(_state): State<AppState>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({ "message": "auth middleware coming soon" })))
}
