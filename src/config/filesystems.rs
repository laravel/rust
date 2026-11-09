use laravel::config::filesystems::Filesystems;
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    Filesystems::from_env(env)
}
