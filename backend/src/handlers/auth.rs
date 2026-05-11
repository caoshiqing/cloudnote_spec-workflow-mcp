use actix_web::{web, HttpResponse};
use async_bb8_diesel::AsyncConnection;

use crate::db::DbPool;
use crate::config::JwtConfig;
use crate::errors::AppError;
use crate::services::auth::{AuthService, LoginDto, RegisterDto};

pub async fn register(
    pool: web::Data<DbPool>,
    jwt_config: web::Data<JwtConfig>,
    body: web::Json<RegisterDto>,
) -> Result<HttpResponse, AppError> {
    let dto = body.into_inner();
    let jwt = jwt_config.get_ref().clone();

    let conn = pool.get().await.map_err(|e| AppError::InternalError(e.to_string()))?;
    let result = conn.run(move |conn| {
        AuthService::register(conn, dto, &jwt)
    }).await;

    match result {
        Ok(user_info) => Ok(HttpResponse::Created().json(user_info)),
        Err(e) => Err(AppError::from(e)),
    }
}

pub async fn login(
    pool: web::Data<DbPool>,
    jwt_config: web::Data<JwtConfig>,
    body: web::Json<LoginDto>,
) -> Result<HttpResponse, AppError> {
    let dto = body.into_inner();
    let jwt = jwt_config.get_ref().clone();

    let conn = pool.get().await.map_err(|e| AppError::InternalError(e.to_string()))?;
    let result = conn.run(move |conn| {
        AuthService::login(conn, dto, &jwt)
    }).await;

    match result {
        Ok(token_resp) => Ok(HttpResponse::Ok().json(token_resp)),
        Err(e) => Err(AppError::from(e)),
    }
}
