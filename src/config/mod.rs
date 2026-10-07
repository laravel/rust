use laravel::config::{Config, Env};

mod cors;

pub fn configure(config: &mut Config, _env: &Env) {
    config.cors = cors::config();
}
