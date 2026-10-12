use laravel::config::Env;
use laravel::config::cache::{Cache, StoreConfig};

pub fn config(env: &Env) -> Cache {
    let mut cache = Cache::from_env(env);

    cache.stores.insert("array".into(), StoreConfig::Array);

    cache.stores.insert(
        "database".into(),
        StoreConfig::Database {
            connection: env.get("DB_CACHE_CONNECTION"),
            table: env.get("DB_CACHE_TABLE").unwrap_or_else(|| "cache".into()),
        },
    );

    cache.stores.insert("null".into(), StoreConfig::Null);

    cache
}
