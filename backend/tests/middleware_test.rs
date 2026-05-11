use actix_web::{test, web, App, HttpResponse, HttpMessage};
use actix_web::http::StatusCode;
use jsonwebtoken::{encode, EncodingKey, Header};
use chrono::Utc;

use backend::config::AppConfig;
use backend::errors::AppError;
use backend::middleware::auth::{Claims, extract_and_validate};

#[actix_web::test]
async fn test_app_error_unauthorized_response() {
    let app = test::init_service(
        App::new().route("/test", web::get().to(|| async {
            Err::<HttpResponse, _>(AppError::Unauthorized("未授权".into()))
        }))
    ).await;

    let req = test::TestRequest::get().uri("/test").to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["error"], "未授权");
}

#[actix_web::test]
async fn test_app_error_bad_request_response() {
    let app = test::init_service(
        App::new().route("/test", web::get().to(|| async {
            Err::<HttpResponse, _>(AppError::BadRequest("参数错误".into()))
        }))
    ).await;

    let req = test::TestRequest::get().uri("/test").to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["error"], "参数错误");
}

#[actix_web::test]
async fn test_app_error_conflict_response() {
    let app = test::init_service(
        App::new().route("/test", web::get().to(|| async {
            Err::<HttpResponse, _>(AppError::Conflict("冲突".into()))
        }))
    ).await;

    let req = test::TestRequest::get().uri("/test").to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CONFLICT);
}

#[actix_web::test]
async fn test_validate_token_missing_header() {
    let config = AppConfig::load().unwrap();

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(config.jwt.clone()))
            .route("/protected", web::get().to(|req: actix_web::HttpRequest| async move {
                let jwt_config = req.app_data::<web::Data<backend::config::JwtConfig>>().unwrap();
                let srv_req = test::TestRequest::get().to_srv_request();
                match extract_and_validate(&srv_req, jwt_config) {
                    Ok(_) => HttpResponse::Ok().finish(),
                    Err(_) => HttpResponse::Unauthorized().finish(),
                }
            }))
    ).await;

    let req = test::TestRequest::get().uri("/protected").to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn test_validate_token_valid() {
    let config = AppConfig::load().unwrap();

    let claims = Claims {
        sub: "test-user-id".to_string(),
        exp: Utc::now().timestamp() + 3600,
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt.secret.as_bytes()),
    ).unwrap();

    let srv_req = test::TestRequest::get()
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_srv_request();

    let result = extract_and_validate(&srv_req, &config.jwt);
    assert!(result.is_ok());

    let stored_claims = srv_req.extensions().get::<Claims>().cloned();
    assert!(stored_claims.is_some());
    assert_eq!(stored_claims.unwrap().sub, "test-user-id");
}

#[actix_web::test]
async fn test_validate_token_expired() {
    let config = AppConfig::load().unwrap();

    let claims = Claims {
        sub: "test-user-id".to_string(),
        exp: Utc::now().timestamp() - 3600,
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt.secret.as_bytes()),
    ).unwrap();

    let srv_req = test::TestRequest::get()
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_srv_request();

    let result = extract_and_validate(&srv_req, &config.jwt);
    assert!(result.is_err());
}

#[actix_web::test]
async fn test_validate_token_invalid_secret() {
    let config = AppConfig::load().unwrap();

    let claims = Claims {
        sub: "test-user-id".to_string(),
        exp: Utc::now().timestamp() + 3600,
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(b"wrong-secret"),
    ).unwrap();

    let srv_req = test::TestRequest::get()
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_srv_request();

    let result = extract_and_validate(&srv_req, &config.jwt);
    assert!(result.is_err());
}
