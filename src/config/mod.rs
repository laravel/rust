use laravel::config::{Config, Env};

mod cache;
mod cors;
mod database;
mod filesystems;
mod redis;
pub mod services;

pub fn configure(config: &mut Config, env: &Env) {
    config.cache = cache::config(env);
    config.cors = cors::config();
    config.database = database::config(env);
    config.filesystems = filesystems::config(env);
    config.redis = redis::config(env);
}
