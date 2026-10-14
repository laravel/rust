mod handle_inertia_requests;

use laravel::http::{Next, Request, Response, middleware};

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
