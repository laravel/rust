use laravel::config::Env;
use laravel::config::filesystems::Filesystems;

pub fn config(env: &Env) -> Filesystems {
    Filesystems::from_env(env)
}
