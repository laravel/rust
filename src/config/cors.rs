//! Cross-origin resource sharing.

use std::time::Duration;

use laravel::config::cors::{Allowed, Cors};

pub fn config() -> Cors {
    Cors {
        paths: vec!["api/*".to_owned(), "sanctum/csrf-cookie".to_owned()],
        methods: Allowed::Any,
        origins: Allowed::Any,
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: Vec::new(),
        max_age: Some(Duration::ZERO),
        credentials: false,
    }
}
