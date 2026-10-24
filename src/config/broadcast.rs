use laravel::config::Env;
use laravel::config::broadcast::Broadcasting;

pub fn config(env: &Env) -> Broadcasting {
    Broadcasting::from_env(env)
}
