//! What every test shares, as PHP Laravel's `phpunit.xml` and `TestCase` do.

use laravel::Application;
use laravel::config::Env;

/// The application, with an environment of its own: tests never read your
/// `.env` or your shell's variables, so they behave the same on every
/// machine, with or without a `.env`.
pub fn app() -> Application {
    app::configure()
        .with_env(Env::from_iter([
            ("APP_ENV", "testing"),
            // A key for tests only, which encrypts nothing of value. Never
            // use it outside them.
            ("APP_KEY", "base64:bGFyYXZlbC1vbWVnYS1za2VsZXRvbi10ZXN0cy1rZXk="),
            ("SESSION_DRIVER", "array"),
        ]))
        .create()
}
