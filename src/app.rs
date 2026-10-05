use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia};

use crate::http::middleware::HandleInertiaRequests;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(laravel_omega_package::InspireServiceProvider);
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .api_prefix("/api")
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

/// The application, configured from `.env` and the process environment,
/// for serving it from code of your own. It panics if they're invalid,
/// which is why `main` uses `try_create`, to print the problems instead.
///
/// Not for tests: they use `tests/common`'s `app()`, which never reads
/// your `.env` or your shell's variables.
pub fn create() -> Application {
    configure().create()
}
