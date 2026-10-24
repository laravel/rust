use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::{LimitBody, LimitUploads};
use laravel::{Application, inertia};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::{config, console, routes};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(config::configure)
        .with_schedule(console::schedule)
        .with_providers(|providers| {
            providers.add(laravel_omega_package::InspireServiceProvider);
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .api_prefix("/api")
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware
                .append(LimitBody::megabytes(2))
                .append(LimitUploads::megabytes(16));

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

/// The application, configured from `.env` and the process environment,
/// for serving it from code of your own. It panics if they're invalid,
/// which is why `main` uses `try_create`, to print the problems instead.
///
/// Not for tests: `#[laravel::test]` builds them with `testing::create()`,
/// which never reads your `.env` or your shell's variables.
pub fn create() -> Application {
    configure().create()
}
