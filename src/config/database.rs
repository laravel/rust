//! Named database connections.

use laravel::config::Env;
use laravel::config::database::{ConnectionConfig, Database};

// use std::time::Duration;
// use laravel::config::database::{Endpoint, NativeOptions};
// use laravel::db::sqlx::SqlSafeStr;
// use laravel::db::sqlx::{mysql::MySqlConnectOptions, postgres::PgConnectOptions, sqlite::SqliteConnectOptions};

pub fn config(env: &Env) -> Database {
    let mut database = Database::default();
    database.default = env.get("DB_CONNECTION").unwrap_or(database.default);

    database.connections.insert(
        "sqlite".into(),
        ConnectionConfig {
            // max_connections: 5,
            // acquire_timeout: Duration::from_secs(30),
            // idle_timeout: Some(Duration::from_secs(600)),
            // max_lifetime: Some(Duration::from_secs(1800)),
            // read: Some(Endpoint::new("sqlite://storage/app/database.sqlite?mode=ro")),
            // write: Some(Endpoint::new("sqlite://storage/app/database.sqlite?mode=rwc")),
            // sticky: false,
            // init_sql: vec!["PRAGMA foreign_keys = ON".into_sql_str()],
            // Native options replace the URL rather than supplementing it...
            // native_options: Some(NativeOptions::Sqlite(
            //     SqliteConnectOptions::new().filename("storage/app/database.sqlite").create_if_missing(true),
            // )),
            ..ConnectionConfig::new("sqlite://storage/app/database.sqlite?mode=rwc")
        },
    );

    database.connections.insert(
        "mysql".into(),
        ConnectionConfig {
            // max_connections: 5,
            // acquire_timeout: Duration::from_secs(30),
            // idle_timeout: Some(Duration::from_secs(600)),
            // max_lifetime: Some(Duration::from_secs(1800)),
            // read: Some(Endpoint::hosts(["replica-1", "replica-2"])),
            // write: Some(Endpoint::hosts(["primary", "standby"])),
            // sticky: false,
            // init_sql: vec!["SET time_zone = '+00:00'".into_sql_str()],
            // Native options replace the URL rather than supplementing it...
            // native_options: Some(NativeOptions::MySql(
            //     MySqlConnectOptions::new().host("127.0.0.1").username("root").database("laravel").charset("utf8mb4"),
            // )),
            ..ConnectionConfig::new("mysql://root@127.0.0.1/laravel")
        },
    );

    database.connections.insert(
        "postgres".into(),
        ConnectionConfig {
            // max_connections: 5,
            // acquire_timeout: Duration::from_secs(30),
            // idle_timeout: Some(Duration::from_secs(600)),
            // max_lifetime: Some(Duration::from_secs(1800)),
            // read: Some(Endpoint::hosts(["replica-1", "replica-2"])),
            // write: Some(Endpoint::hosts(["primary", "standby"])),
            // sticky: false,
            // init_sql: vec!["SET TIME ZONE 'UTC'".into_sql_str()],
            // Native options replace the URL rather than supplementing it...
            // native_options: Some(NativeOptions::Postgres(
            //     PgConnectOptions::new().host("127.0.0.1").username("postgres").database("laravel"),
            // )),
            ..ConnectionConfig::new("postgres://postgres@127.0.0.1/laravel")
        },
    );

    if let Some(url) = env.get::<String>("DATABASE_URL") {
        let connection = database
            .connections
            .entry(database.default.clone())
            .or_insert_with(|| ConnectionConfig::new(url.clone()));

        connection.url = url;
    }

    database
}
