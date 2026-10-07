use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia};

use crate::http::middleware::HandleInertiaRequests;
use crate::{config, console, routes};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(config::configure)
        .with_commands(console::commands)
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
/// Not for tests: `#[laravel::test]` builds them with `testing::create()`,
/// which never reads your `.env` or your shell's variables.
pub fn create() -> Application {
    configure().create()
}

#[cfg(test)]
mod tests {
    use laravel::container::Inject;
    use laravel::event::{self, Event, listener};
    use std::sync::atomic::{AtomicU64, Ordering};

    struct OrderPlaced(u64);
    #[derive(Default)]
    struct Orders(AtomicU64);

    #[listener]
    async fn record_order(event: Event<OrderPlaced>, orders: Inject<Orders>) {
        orders.0.fetch_add(event.0, Ordering::SeqCst);
    }

    #[laravel::test]
    async fn tagged_application_listeners_are_automatically_discovered_once_per_application() {
        for _ in 0..2 {
            let app = crate::testing::configure()
                .with_services(|services| {
                    services.instance(Orders::default());
                })
                .create();
            app.scope(event::dispatch(OrderPlaced(42))).await.unwrap();
            assert_eq!(app.resolve::<Orders>().await.0.load(Ordering::SeqCst), 42);
        }
    }
}
