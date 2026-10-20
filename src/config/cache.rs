use laravel::config::Env;
use laravel::config::cache::{Cache, DatabaseStore, RedisStore, StoreConfig};

pub fn config(env: &Env) -> Cache {
    let mut cache = Cache::from_env(env);

    cache.add_store("memory", StoreConfig::Memory);
    cache.add_store("database", DatabaseStore::from_env(env));
    cache.add_store("redis", RedisStore::from_env(env));
    cache.add_store("null", StoreConfig::Null);
    cache.add_store("failover", StoreConfig::failover(["database", "memory"]));

    cache
}
