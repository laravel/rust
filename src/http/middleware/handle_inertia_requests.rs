use laravel::Request;
use laravel::inertia::{self, Props, props};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn share(&self, _request: &Request) -> Props {
        props! {
            "name" => laravel::config().app.name.clone(),
        }
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
