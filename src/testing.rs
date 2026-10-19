use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application with isolated configuration, in-memory sessions and cache, and fast password hashing...
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR"))
}
