//! Named database connections.

use laravel::config::Env;
use laravel::config::database::{ConnectionConfig, Database};

pub fn config(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database.connections.entry("sqlite".into()).or_insert_with(|| {
        ConnectionConfig::new(
            env.get::<String>("SQLITE_DATABASE_URL")
                .unwrap_or_else(|| "sqlite://storage/app/database.sqlite?mode=rwc".into()),
        )
    });

    database.connections.entry("mysql".into()).or_insert_with(|| {
        ConnectionConfig::new(
            env.get::<String>("MYSQL_DATABASE_URL")
                .unwrap_or_else(|| "mysql://root@127.0.0.1/laravel".into()),
        )
    });

    database.connections.entry("postgres".into()).or_insert_with(|| {
        ConnectionConfig::new(
            env.get::<String>("POSTGRES_DATABASE_URL")
                .unwrap_or_else(|| "postgres://postgres@127.0.0.1/laravel".into()),
        )
    });

    database
}
