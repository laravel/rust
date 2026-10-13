use laravel::inertia::{self, Response, props};

pub async fn show() -> laravel::Result<Response> {
    inertia::render("Welcome", props! { "laravelVersion" => laravel::VERSION })
}
