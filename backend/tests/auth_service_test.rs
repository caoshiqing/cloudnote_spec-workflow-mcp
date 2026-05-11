use diesel::prelude::*;
use uuid::Uuid;

use backend::config::AppConfig;
use backend::services::auth::{AuthError, AuthService, LoginDto, RegisterDto};

fn get_conn() -> PgConnection {
    let config = AppConfig::load().unwrap();
    PgConnection::establish(&config.database.url()).expect("Failed to connect")
}

#[test]
fn test_register_success() {
    let mut conn = get_conn();
    let config = AppConfig::load().unwrap();
    let email = format!("auth_reg_{}@example.com", Uuid::new_v4());

    let dto = RegisterDto {
        nickname: "authuser".to_string(),
        email: email.clone(),
        password: "password123".to_string(),
        gender: 1,
    };

    let result = AuthService::register(&mut conn, dto, &config.jwt);
    assert!(result.is_ok());
    let user_info = result.unwrap();
    assert_eq!(user_info.nickname, "authuser");
    assert_eq!(user_info.email, email);

    // cleanup
    diesel::delete(backend::schema::users::table.filter(backend::schema::users::id.eq(user_info.id)))
        .execute(&mut conn)
        .unwrap();
}

#[test]
fn test_register_duplicate_email() {
    let mut conn = get_conn();
    let config = AppConfig::load().unwrap();
    let email = format!("auth_dup_{}@example.com", Uuid::new_v4());

    let dto1 = RegisterDto {
        nickname: "user1".to_string(),
        email: email.clone(),
        password: "password123".to_string(),
        gender: 0,
    };
    let user_info = AuthService::register(&mut conn, dto1, &config.jwt).unwrap();

    let dto2 = RegisterDto {
        nickname: "user2".to_string(),
        email: email.clone(),
        password: "password456".to_string(),
        gender: 0,
    };
    let result = AuthService::register(&mut conn, dto2, &config.jwt);
    assert!(matches!(result, Err(AuthError::Conflict(_))));

    // cleanup
    diesel::delete(backend::schema::users::table.filter(backend::schema::users::id.eq(user_info.id)))
        .execute(&mut conn)
        .unwrap();
}

#[test]
fn test_register_invalid_input() {
    let mut conn = get_conn();
    let config = AppConfig::load().unwrap();

    // short nickname
    let dto = RegisterDto {
        nickname: "a".to_string(),
        email: "test@example.com".to_string(),
        password: "password123".to_string(),
        gender: 0,
    };
    assert!(matches!(AuthService::register(&mut conn, dto, &config.jwt), Err(AuthError::InvalidInput(_))));

    // short password
    let dto = RegisterDto {
        nickname: "validname".to_string(),
        email: "test@example.com".to_string(),
        password: "short".to_string(),
        gender: 0,
    };
    assert!(matches!(AuthService::register(&mut conn, dto, &config.jwt), Err(AuthError::InvalidInput(_))));

    // invalid email
    let dto = RegisterDto {
        nickname: "validname".to_string(),
        email: "invalid-email".to_string(),
        password: "password123".to_string(),
        gender: 0,
    };
    assert!(matches!(AuthService::register(&mut conn, dto, &config.jwt), Err(AuthError::InvalidInput(_))));
}

#[test]
fn test_login_success() {
    let mut conn = get_conn();
    let config = AppConfig::load().unwrap();
    let email = format!("auth_login_{}@example.com", Uuid::new_v4());

    let reg_dto = RegisterDto {
        nickname: "loginuser".to_string(),
        email: email.clone(),
        password: "password123".to_string(),
        gender: 1,
    };
    let user_info = AuthService::register(&mut conn, reg_dto, &config.jwt).unwrap();

    let login_dto = LoginDto {
        email: email.clone(),
        password: "password123".to_string(),
        remember_me: false,
    };
    let result = AuthService::login(&mut conn, login_dto, &config.jwt);
    assert!(result.is_ok());
    let token_resp = result.unwrap();
    assert!(!token_resp.token.is_empty());
    assert_eq!(token_resp.user.email, email);

    // cleanup
    diesel::delete(backend::schema::users::table.filter(backend::schema::users::id.eq(user_info.id)))
        .execute(&mut conn)
        .unwrap();
}

#[test]
fn test_login_wrong_password() {
    let mut conn = get_conn();
    let config = AppConfig::load().unwrap();
    let email = format!("auth_wrongpw_{}@example.com", Uuid::new_v4());

    let reg_dto = RegisterDto {
        nickname: "wrongpw".to_string(),
        email: email.clone(),
        password: "password123".to_string(),
        gender: 0,
    };
    let user_info = AuthService::register(&mut conn, reg_dto, &config.jwt).unwrap();

    let login_dto = LoginDto {
        email: email.clone(),
        password: "wrongpassword".to_string(),
        remember_me: false,
    };
    let result = AuthService::login(&mut conn, login_dto, &config.jwt);
    assert!(matches!(result, Err(AuthError::Unauthorized(_))));

    // cleanup
    diesel::delete(backend::schema::users::table.filter(backend::schema::users::id.eq(user_info.id)))
        .execute(&mut conn)
        .unwrap();
}

#[test]
fn test_login_nonexistent_email() {
    let mut conn = get_conn();
    let config = AppConfig::load().unwrap();

    let login_dto = LoginDto {
        email: "nonexistent@example.com".to_string(),
        password: "password123".to_string(),
        remember_me: false,
    };
    let result = AuthService::login(&mut conn, login_dto, &config.jwt);
    assert!(matches!(result, Err(AuthError::Unauthorized(_))));
}

#[test]
fn test_login_remember_me_extends_token() {
    let mut conn = get_conn();
    let config = AppConfig::load().unwrap();
    let email = format!("auth_remember_{}@example.com", Uuid::new_v4());

    let reg_dto = RegisterDto {
        nickname: "remember".to_string(),
        email: email.clone(),
        password: "password123".to_string(),
        gender: 0,
    };
    let user_info = AuthService::register(&mut conn, reg_dto, &config.jwt).unwrap();

    // login without remember_me
    let login_dto1 = LoginDto {
        email: email.clone(),
        password: "password123".to_string(),
        remember_me: false,
    };
    let resp1 = AuthService::login(&mut conn, login_dto1, &config.jwt).unwrap();

    // login with remember_me
    let login_dto2 = LoginDto {
        email: email.clone(),
        password: "password123".to_string(),
        remember_me: true,
    };
    let resp2 = AuthService::login(&mut conn, login_dto2, &config.jwt).unwrap();

    // tokens should be different (different expiration)
    assert_ne!(resp1.token, resp2.token);

    // cleanup
    diesel::delete(backend::schema::users::table.filter(backend::schema::users::id.eq(user_info.id)))
        .execute(&mut conn)
        .unwrap();
}
