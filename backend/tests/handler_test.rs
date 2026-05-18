use actix_web::{test, web, App};
use actix_web::http::StatusCode;
use uuid::Uuid;

use backend::config::AppConfig;
use backend::db::create_pool;
use backend::handlers::auth;
use backend::state::AppState;

macro_rules! setup_app {
    () => {{
        let config = AppConfig::load().unwrap();
        let pool = create_pool(&config.database).await;
        let state = AppState { pool, config };
        test::init_service(
            App::new()
                .app_data(web::Data::new(state))
                .service(
                    web::scope("/api/auth")
                        .route("/register", web::post().to(auth::register))
                        .route("/login", web::post().to(auth::login))
                )
        ).await
    }};
}

#[actix_web::test]
async fn test_register_endpoint_success() {
    let app = setup_app!();
    let email = format!("handler_reg_{}@example.com", Uuid::new_v4());

    let req = test::TestRequest::post()
        .uri("/api/auth/register")
        .set_json(serde_json::json!({
            "nickname": "testhandler",
            "email": email,
            "password": "password123",
            "gender": 1
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["nickname"], "testhandler");
    assert_eq!(body["email"], email);
}

#[actix_web::test]
async fn test_register_endpoint_duplicate_email() {
    let app = setup_app!();
    let email = format!("handler_dup_{}@example.com", Uuid::new_v4());

    let req1 = test::TestRequest::post()
        .uri("/api/auth/register")
        .set_json(serde_json::json!({
            "nickname": "user1",
            "email": email,
            "password": "password123",
            "gender": 0
        }))
        .to_request();
    let resp1 = test::call_service(&app, req1).await;
    assert_eq!(resp1.status(), StatusCode::CREATED);

    let req2 = test::TestRequest::post()
        .uri("/api/auth/register")
        .set_json(serde_json::json!({
            "nickname": "user2",
            "email": email,
            "password": "password456",
            "gender": 0
        }))
        .to_request();
    let resp2 = test::call_service(&app, req2).await;
    assert_eq!(resp2.status(), StatusCode::CONFLICT);
}

#[actix_web::test]
async fn test_register_endpoint_invalid_input() {
    let app = setup_app!();

    let req = test::TestRequest::post()
        .uri("/api/auth/register")
        .set_json(serde_json::json!({
            "nickname": "a",
            "email": "test@example.com",
            "password": "password123",
            "gender": 0
        }))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn test_login_endpoint_success() {
    let app = setup_app!();
    let email = format!("handler_login_{}@example.com", Uuid::new_v4());

    let reg_req = test::TestRequest::post()
        .uri("/api/auth/register")
        .set_json(serde_json::json!({
            "nickname": "logintest",
            "email": email,
            "password": "password123",
            "gender": 1
        }))
        .to_request();
    test::call_service(&app, reg_req).await;

    let login_req = test::TestRequest::post()
        .uri("/api/auth/login")
        .set_json(serde_json::json!({
            "email": email,
            "password": "password123",
            "remember_me": false
        }))
        .to_request();

    let resp = test::call_service(&app, login_req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["token"].is_string());
    assert_eq!(body["user"]["email"], email);
}

#[actix_web::test]
async fn test_login_endpoint_wrong_password() {
    let app = setup_app!();
    let email = format!("handler_wrongpw_{}@example.com", Uuid::new_v4());

    let reg_req = test::TestRequest::post()
        .uri("/api/auth/register")
        .set_json(serde_json::json!({
            "nickname": "wrongpw",
            "email": email,
            "password": "password123",
            "gender": 0
        }))
        .to_request();
    test::call_service(&app, reg_req).await;

    let login_req = test::TestRequest::post()
        .uri("/api/auth/login")
        .set_json(serde_json::json!({
            "email": email,
            "password": "wrongpassword",
            "remember_me": false
        }))
        .to_request();

    let resp = test::call_service(&app, login_req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["error"], "邮箱或密码错误");
}
