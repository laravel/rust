use laravel::config::Env;
use laravel::config::redis::Redis;

pub fn config(env: &Env) -> Redis {
    Redis::from_env(env)
}
