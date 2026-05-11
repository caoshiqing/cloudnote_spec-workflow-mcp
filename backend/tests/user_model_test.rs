use diesel::prelude::*;
use diesel::r2d2::{ConnectionManager, Pool};
use uuid::Uuid;

use backend::models::user::{NewUser, User};
use backend::schema::users;

fn get_pool() -> Pool<ConnectionManager<PgConnection>> {
    dotenv::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    Pool::builder().build(manager).expect("Failed to create pool")
}

#[test]
fn test_insert_and_query_user() {
    let pool = get_pool();
    let mut conn = pool.get().expect("Failed to get connection");

    let new_user = NewUser {
        nickname: "testuser".to_string(),
        email: format!("test_{}@example.com", Uuid::new_v4()),
        password_hash: "hashed_password".to_string(),
        gender: 1,
    };

    let inserted: User = diesel::insert_into(users::table)
        .values(&new_user)
        .get_result(&mut conn)
        .expect("Failed to insert user");

    assert_eq!(inserted.nickname, "testuser");
    assert_eq!(inserted.email, new_user.email);
    assert_eq!(inserted.gender, 1);
    assert!(!inserted.id.is_nil());

    // cleanup
    diesel::delete(users::table.filter(users::id.eq(inserted.id)))
        .execute(&mut conn)
        .expect("Failed to delete test user");
}

#[test]
fn test_email_unique_constraint() {
    let pool = get_pool();
    let mut conn = pool.get().expect("Failed to get connection");

    let email = format!("unique_{}@example.com", Uuid::new_v4());

    let new_user1 = NewUser {
        nickname: "user1".to_string(),
        email: email.clone(),
        password_hash: "hash1".to_string(),
        gender: 0,
    };

    let inserted: User = diesel::insert_into(users::table)
        .values(&new_user1)
        .get_result(&mut conn)
        .expect("Failed to insert first user");

    let new_user2 = NewUser {
        nickname: "user2".to_string(),
        email: email.clone(),
        password_hash: "hash2".to_string(),
        gender: 0,
    };

    let result = diesel::insert_into(users::table)
        .values(&new_user2)
        .get_result::<User>(&mut conn);

    assert!(result.is_err());

    // cleanup
    diesel::delete(users::table.filter(users::id.eq(inserted.id)))
        .execute(&mut conn)
        .expect("Failed to delete test user");
}
