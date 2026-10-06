use laravel::cache;
use laravel::http::Json;
use laravel::http::middleware::Throttle;
use laravel::routing::Router;
use laravel::time::ToSpan;
use serde_json::{Value, json};

pub fn routes(route: &mut Router) {
    route.get("/users", users).middleware(Throttle::per_minute(60));
}

async fn users() -> laravel::Result<Json<Value>> {
    let users = cache::remember("users", 10.minutes(), || async {
        Ok(json!([
            { "id": 1, "name": "Taylor Otwell", "email": "taylor@laravel.com" },
        ]))
    })
    .await?;

    Ok(Json(users))
}
