use async_bb8_diesel::ConnectionManager;
use bb8::Pool;
use diesel::PgConnection;

use crate::config::DatabaseConfig;

pub type DbPool = Pool<ConnectionManager<PgConnection>>;

pub async fn create_pool(config: &DatabaseConfig) -> DbPool {
    let manager = ConnectionManager::<PgConnection>::new(config.url());
    Pool::builder()
        .max_size(config.pool_size)
        .build(manager)
        .await
        .expect("Failed to create database connection pool")
}
