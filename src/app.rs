use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::{LimitBody, LimitUploads};
use laravel::{Application, inertia};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::Users;
use crate::{config, console, routes};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(config::configure)
        .with_schedule(console::schedule)
        .with_providers(|providers| {
            providers.add(laravel_omega_package::InspireServiceProvider);
        })
        .with_auth(|guards, _| {
            // Once you have a login page, add `.redirect_guests_to(login)` so the `Authenticate`
            // middleware sends guests there instead of answering 401 Unauthorized.
            guards.session::<Users>("web");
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

pub fn create() -> Application {
    configure().create()
}
