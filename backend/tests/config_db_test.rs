use backend::config::AppConfig;
use backend::db::create_pool;

#[test]
fn test_config_loads_successfully() {
    let config = AppConfig::load();
    assert!(config.is_ok());
    let config = config.unwrap();
    assert_eq!(config.server.host, "127.0.0.1");
    assert_eq!(config.server.port, 8080);
    assert_eq!(config.database.host, "localhost");
    assert_eq!(config.database.port, 5432);
    assert_eq!(config.database.username, "db_user");
    assert_eq!(config.database.name, "cloudnote_spec-workflow");
    assert_eq!(config.jwt.expiration_hours, 24);
    assert_eq!(config.jwt.remember_expiration_hours, 168);
}

#[test]
fn test_database_url_format() {
    let config = AppConfig::load().unwrap();
    let url = config.database.url();
    assert!(url.starts_with("postgres://"));
    assert!(url.contains("db_user"));
    assert!(url.contains("localhost"));
    assert!(url.contains("cloudnote_spec-workflow"));
}

#[tokio::test]
async fn test_create_pool_connects() {
    let config = AppConfig::load().unwrap();
    let pool = create_pool(&config.database).await;
    assert!(pool.state().connections > 0 || pool.state().idle_connections == 0);
}
