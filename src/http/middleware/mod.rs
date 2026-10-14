mod handle_inertia_requests;

use std::time::Instant;

use laravel::http::{HeaderValue, Next, Request, Response, middleware};

pub use handle_inertia_requests::HandleInertiaRequests;

/// Add how long the application took to a `Server-Timing` header, which browsers show in their
/// developer tools. Attach it to a route with `.middleware(add_server_timing)`.
#[middleware]
pub async fn add_server_timing(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let mut response = next.run(request).await;

    let timing = format!("app;dur={}", started.elapsed().as_millis());
    if let Ok(timing) = HeaderValue::from_str(&timing) {
        response.headers_mut().insert("server-timing", timing);
    }

    response
}
