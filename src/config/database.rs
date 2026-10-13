use laravel::config::Env;
use laravel::config::database::{ConnectionConfig, Database, Source};

pub fn config(env: &Env) -> Database {
    let mut database = Database::default();

    database.default = env.get("DB_CONNECTION").unwrap_or(database.default);

    database.add_connection(
        "sqlite",
        ConnectionConfig::new("sqlite://storage/app/database.sqlite?mode=rwc"),
    );

    database.add_connection("mysql", ConnectionConfig::new("mysql://root@127.0.0.1/laravel"));

    database.add_connection(
        "postgres",
        ConnectionConfig::new("postgres://postgres@127.0.0.1/laravel"),
    );

    if let Some(url) = env.get::<String>("DATABASE_URL") {
        let connection = database
            .connections
            .entry(database.default.clone())
            .or_insert_with(|| ConnectionConfig::new(url.clone()));

        connection.source = Source::Url(url);
    }

    database
}
