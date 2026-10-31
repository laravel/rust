use laravel::config::Env;
use laravel::config::broadcasting::Broadcasting;

pub fn config(env: &Env) -> Broadcasting {
    Broadcasting::from_env(env)
}
