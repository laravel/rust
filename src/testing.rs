//! Application setup for `#[laravel::test]`.

use laravel::Application;
use laravel::config::Env;
use laravel::crypt::{Cipher, Encrypter};
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application with isolated configuration and in-memory sessions and cache...
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    let key = Encrypter::generate_key(Cipher::Aes256Cbc);

    crate::configure().with_env(Env::from_iter([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("APP_KEY", key.as_str()),
        ("APP_BASE_PATH", env!("CARGO_MANIFEST_DIR")),
        ("SESSION_DRIVER", "array"),
        ("CACHE_STORE", "array"),
    ]))
}
