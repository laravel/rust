use laravel::config::{Config, Env};

mod cors;
mod database;

pub fn configure(config: &mut Config, env: &Env) {
    config.cors = cors::config();
    config.database = database::config(env);
}
