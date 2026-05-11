use diesel::prelude::*;
use diesel::r2d2::{ConnectionManager, Pool};
use uuid::Uuid;

use backend::models::user::NewUser;
use backend::repositories::user::UserRepository;

fn get_conn() -> PgConnection {
    dotenv::dotenv().ok();
    let config = backend::config::AppConfig::load().unwrap();
    PgConnection::establish(&config.database.url()).expect("Failed to connect")
}

#[test]
fn test_repository_create_user() {
    let mut conn = get_conn();
    let email = format!("repo_test_{}@example.com", Uuid::new_v4());

    let new_user = NewUser {
        nickname: "repouser".to_string(),
        email: email.clone(),
        password_hash: "hashed".to_string(),
        gender: 2,
    };

    let user = UserRepository::create(&mut conn, new_user).unwrap();
    assert_eq!(user.nickname, "repouser");
    assert_eq!(user.email, email);
    assert_eq!(user.gender, 2);

    // cleanup
    diesel::delete(backend::schema::users::table.filter(backend::schema::users::id.eq(user.id)))
        .execute(&mut conn)
        .unwrap();
}

#[test]
fn test_repository_find_by_email() {
    let mut conn = get_conn();
    let email = format!("find_test_{}@example.com", Uuid::new_v4());

    let new_user = NewUser {
        nickname: "finduser".to_string(),
        email: email.clone(),
        password_hash: "hashed".to_string(),
        gender: 0,
    };

    let created = UserRepository::create(&mut conn, new_user).unwrap();

    let found = UserRepository::find_by_email(&mut conn, &email).unwrap();
    assert!(found.is_some());
    assert_eq!(found.unwrap().id, created.id);

    let not_found = UserRepository::find_by_email(&mut conn, "nonexistent@example.com").unwrap();
    assert!(not_found.is_none());

    // cleanup
    diesel::delete(backend::schema::users::table.filter(backend::schema::users::id.eq(created.id)))
        .execute(&mut conn)
        .unwrap();
}

#[test]
fn test_repository_duplicate_email_error() {
    let mut conn = get_conn();
    let email = format!("dup_repo_{}@example.com", Uuid::new_v4());

    let new_user1 = NewUser {
        nickname: "user1".to_string(),
        email: email.clone(),
        password_hash: "hash1".to_string(),
        gender: 1,
    };

    let created = UserRepository::create(&mut conn, new_user1).unwrap();

    let new_user2 = NewUser {
        nickname: "user2".to_string(),
        email: email.clone(),
        password_hash: "hash2".to_string(),
        gender: 1,
    };

    let result = UserRepository::create(&mut conn, new_user2);
    assert!(result.is_err());

    // cleanup
    diesel::delete(backend::schema::users::table.filter(backend::schema::users::id.eq(created.id)))
        .execute(&mut conn)
        .unwrap();
}
