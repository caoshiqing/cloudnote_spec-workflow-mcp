mod config;
mod db;
mod errors;
mod handlers;
mod middleware;
mod models;
mod repositories;
mod schema;
mod services;

use actix_cors::Cors;
use actix_web::{web, App, HttpServer};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app_config = config::AppConfig::load().expect("Failed to load configuration");
    let pool = db::create_pool(&app_config.database).await;

    let server_host = app_config.server.host.clone();
    let server_port = app_config.server.port;
    let jwt_config = app_config.jwt.clone();

    println!("Starting server at {}:{}", server_host, server_port);

    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin("http://localhost:5173")
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE"])
            .allowed_headers(vec!["Content-Type", "Authorization"])
            .supports_credentials()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(jwt_config.clone()))
            .service(
                web::scope("/api/auth")
                    .route("/register", web::post().to(handlers::auth::register))
                    .route("/login", web::post().to(handlers::auth::login))
            )
    })
    .bind((server_host, server_port))?
    .run()
    .await
}
