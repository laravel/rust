use laravel::http::Json;
use laravel::routing::Router;
use serde::Serialize;

pub fn routes(route: &mut Router) {
    route.get("/users", users);
}

#[derive(Serialize)]
struct User {
    id: u64,
    name: String,
    email: String,
}

async fn users() -> Json<Vec<User>> {
    Json(vec![User {
        id: 1,
        name: "Taylor Otwell".to_owned(),
        email: "taylor@laravel.com".to_owned(),
    }])
}
