use laravel::event::{Event, listener};

use crate::events::ExampleEvent;

#[listener]
async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}
