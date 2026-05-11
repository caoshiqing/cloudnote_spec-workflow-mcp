use actix_web::{web, HttpResponse};
use async_bb8_diesel::AsyncConnection;

use crate::errors::AppError;
use crate::services::auth::{AuthService, LoginDto, RegisterDto};
use crate::state::AppState;

pub async fn register(
    state: web::Data<AppState>,
    body: web::Json<RegisterDto>,
) -> Result<HttpResponse, AppError> {
    let dto = body.into_inner();
    let jwt = state.config.jwt.clone();

    let conn = state.pool.get().await.map_err(|e| AppError::InternalError(e.to_string()))?;
    let result = conn.run(move |conn| {
        AuthService::register(conn, dto, &jwt)
    }).await;

    match result {
        Ok(user_info) => Ok(HttpResponse::Created().json(user_info)),
        Err(e) => Err(AppError::from(e)),
    }
}

pub async fn login(
    state: web::Data<AppState>,
    body: web::Json<LoginDto>,
) -> Result<HttpResponse, AppError> {
    let dto = body.into_inner();
    let jwt = state.config.jwt.clone();

    let conn = state.pool.get().await.map_err(|e| AppError::InternalError(e.to_string()))?;
    let result = conn.run(move |conn| {
        AuthService::login(conn, dto, &jwt)
    }).await;

    match result {
        Ok(token_resp) => Ok(HttpResponse::Ok().json(token_resp)),
        Err(e) => Err(AppError::from(e)),
    }
}
