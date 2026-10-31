use laravel::config::{Config, Env};

mod broadcasting;
mod cache;
mod cors;
mod database;
mod filesystems;
mod mail;
mod queue;
mod redis;
pub mod services;

pub fn configure(config: &mut Config, env: &Env) {
    config.broadcasting = broadcasting::config(env);
    config.cache = cache::config(env);
    config.cors = cors::config();
    config.database = database::config(env);
    config.filesystems = filesystems::config(env);
    config.mail = mail::config(env);
    config.queue = queue::config(env);
    config.redis = redis::config(env);
}
