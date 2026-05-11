mod config;
mod db;
mod errors;
mod middleware;
mod models;
mod repositories;
mod schema;
mod services;

#[tokio::main]
async fn main() {
    let config = config::AppConfig::load().expect("Failed to load configuration");
    let _pool = db::create_pool(&config.database).await;
    println!("Server configured at {}:{}", config.server.host, config.server.port);
}
